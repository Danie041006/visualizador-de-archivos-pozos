//! QC explícito de una curva: conteos, referencias y filas marcadas.
//! No corrige ni recorta el dato; solo señala lo que el usuario debe revisar.

use crate::model::{ChannelInfo, OpenLog, ReadResult};

pub const MAX_FLAGS: usize = 100;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum QcKind {
    NonFinite,
    Zero,
    Negative,
    OutsideReference,
}

impl QcKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::NonFinite => "valor no finito",
            Self::Zero => "cero",
            Self::Negative => "negativo",
            Self::OutsideReference => "fuera de la referencia",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct QcFlag {
    pub row: usize,
    pub value: f64,
    pub kind: QcKind,
}

#[derive(Debug)]
pub struct CurveQc {
    pub rows: usize,
    pub finite: usize,
    pub non_finite: usize,
    pub zeros: usize,
    pub negatives: usize,
    pub outside_reference: usize,
    pub flagged: usize,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub reference: Option<&'static str>,
    pub unit_missing: bool,
    pub flags: Vec<QcFlag>,
    last_flagged_row: Option<usize>,
}

struct Reference {
    minimum: f64,
    maximum: f64,
    scale: f64,
    label: &'static str,
}

pub fn inspect(log: &dyn OpenLog, frame_id: usize, channel: usize) -> ReadResult<CurveQc> {
    let frame = log
        .catalog()
        .frames
        .get(frame_id)
        .ok_or("El grupo del QC no existe.")?;
    let curve = frame
        .channels
        .get(channel)
        .ok_or("La curva del QC no existe.")?;
    let reference = reference_for(curve);
    let mut qc = CurveQc {
        rows: frame.row_count,
        finite: 0,
        non_finite: 0,
        zeros: 0,
        negatives: 0,
        outside_reference: 0,
        flagged: 0,
        minimum: None,
        maximum: None,
        reference: reference.as_ref().map(|reference| reference.label),
        unit_missing: curve
            .unit
            .as_deref()
            .is_none_or(|unit| unit.trim().is_empty()),
        flags: Vec::new(),
        last_flagged_row: None,
    };
    log.visit_values(
        frame_id,
        channel,
        0..frame.row_count,
        &mut |row, _, value| {
            qc.visit(row, value, reference.as_ref());
        },
    )?;
    Ok(qc)
}

impl CurveQc {
    fn visit(&mut self, row: usize, value: f64, reference: Option<&Reference>) {
        if !value.is_finite() {
            self.non_finite += 1;
            self.flag(row, value, QcKind::NonFinite);
            return;
        }
        self.finite += 1;
        self.minimum = Some(self.minimum.map_or(value, |minimum| minimum.min(value)));
        self.maximum = Some(self.maximum.map_or(value, |maximum| maximum.max(value)));
        if value == 0.0 {
            self.zeros += 1;
            self.flag(row, value, QcKind::Zero);
        }
        if value < 0.0 {
            self.negatives += 1;
            self.flag(row, value, QcKind::Negative);
        }
        if let Some(reference) = reference {
            let scaled = value * reference.scale;
            if !(reference.minimum..=reference.maximum).contains(&scaled) {
                self.outside_reference += 1;
                self.flag(row, value, QcKind::OutsideReference);
            }
        }
    }

    fn flag(&mut self, row: usize, value: f64, kind: QcKind) {
        if self.last_flagged_row == Some(row) {
            return;
        }
        self.last_flagged_row = Some(row);
        self.flagged += 1;
        if self.flags.len() < MAX_FLAGS {
            self.flags.push(QcFlag { row, value, kind });
        }
    }
}

fn reference_for(curve: &ChannelInfo) -> Option<Reference> {
    let name = curve.name.to_ascii_uppercase();
    let unit = normalized_unit(curve.unit.as_deref().unwrap_or_default());
    let reference = |minimum, maximum, scale, label| Reference {
        minimum,
        maximum,
        scale,
        label,
    };
    match name.as_str() {
        "GR" | "HSGR" | "HCGR" | "SGR" | "CGR" | "MSGR" | "MCGR" | "PSGR" | "PCGR"
            if unit == "gapi" || unit == "api" =>
        {
            Some(reference(
                0.0,
                300.0,
                1.0,
                "gamma 0–300 API (referencia de QC, no regla universal)",
            ))
        }
        "RHOB" | "RHOZ" | "DEN" if unit == "g/cm3" || unit == "g/cc" => Some(reference(
            1.8,
            3.05,
            1.0,
            "densidad 1,80–3,05 g/cm³ (referencia de QC, no regla universal)",
        )),
        "NPHI" | "TNPH" if unit.contains('%') || unit.contains("ls") => Some(reference(
            -5.0,
            60.0,
            1.0,
            "neutrón −5–60 % (referencia de QC, no regla universal)",
        )),
        "NPHI" | "TNPH" if unit == "v/v" || unit == "m3/m3" => Some(reference(
            -5.0,
            60.0,
            100.0,
            "neutrón −5–60 % tras convertir la fracción",
        )),
        "HFK" if unit == "%" => Some(reference(
            0.0,
            100.0,
            1.0,
            "potasio 0–100 % (referencia de QC)",
        )),
        "HFK" if unit == "m3/m3" || unit == "v/v" => Some(reference(
            0.0,
            100.0,
            100.0,
            "potasio 0–100 % tras convertir la fracción",
        )),
        "DT" | "DTC" | "DTCO" | "AC" | "SONIC" if unit == "us/ft" => Some(reference(
            40.0,
            140.0,
            1.0,
            "DT 40–140 µs/ft (referencia de QC, no regla universal)",
        )),
        "DT" | "DTC" | "DTCO" | "AC" | "SONIC" if unit == "us/m" => Some(reference(
            131.2,
            459.3,
            1.0,
            "DT 131–459 µs/m (referencia de QC, no regla universal)",
        )),
        "RES" | "RDEP" | "RMED" | "RSHA" | "RT" | "LLD" | "LLS" | "ILD" | "MSFL" | "RXO"
            if unit == "ohmm" || unit == "ohm.m" || unit == "ohm-m" =>
        {
            Some(reference(
                f64::MIN_POSITIVE,
                f64::INFINITY,
                1.0,
                "resistividad > 0 (señal física; no hay rango universal)",
            ))
        }
        "PEF" | "PE" | "PEFZ" if unit.contains("b/e") || unit.contains("barn") => Some(reference(
            f64::MIN_POSITIVE,
            f64::INFINITY,
            1.0,
            "PEF > 0 (señal física; no hay rango universal)",
        )),
        "CALI" | "CAL" | "CALIPER" | "HCAL" | "DCAL"
            if unit == "m" || unit == "in" || unit == "ft" || unit == "mm" =>
        {
            Some(reference(
                f64::MIN_POSITIVE,
                f64::INFINITY,
                1.0,
                "caliper > 0 (señal física; no hay rango universal)",
            ))
        }
        _ => None,
    }
}

fn normalized_unit(unit: &str) -> String {
    unit.trim()
        .to_lowercase()
        .replace('³', "3")
        .replace(' ', "")
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use crate::model::{AxisKind, Catalog, Checksums, Evidence, FrameInfo, Sample};

    use super::*;

    struct TestLog {
        catalog: Catalog,
        values: [f64; 5],
    }

    impl OpenLog for TestLog {
        fn catalog(&self) -> &Catalog {
            &self.catalog
        }

        fn read_samples(
            &self,
            frame: usize,
            channel: usize,
            rows: Range<usize>,
        ) -> ReadResult<Vec<Sample>> {
            if frame != 0 || channel != 0 {
                return Err("fuera del catálogo de prueba".into());
            }
            Ok(rows
                .map(|index| {
                    let value = self.values[index];
                    let base = 10 * index;
                    Sample {
                        row: index + 1,
                        frame_number: index as u32,
                        depth: 1000.0 + index as f64,
                        value,
                        evidence: Evidence {
                            visible_record_offset: base,
                            segment_offset: base + 2,
                            frame_number_offset: base + 4,
                            depth_offset: base + 6,
                            depth_bytes: (1000.0 + index as f32).to_be_bytes().to_vec(),
                            depth_parts: vec![],
                            value_offset: base + 10,
                            value_bytes: (value as f32).to_be_bytes().to_vec(),
                            value_parts: vec![],
                        },
                    }
                })
                .collect())
        }
    }

    fn channel(name: &str, unit: &str) -> ChannelInfo {
        ChannelInfo {
            name: name.into(),
            description: None,
            unit: Some(unit.into()),
            origin: 0,
            copy: 1,
            representation: "FSINGL",
            representation_code: 2,
            code_offset: 0,
            unit_offset: None,
            source: None,
            position_in_row: 0,
            dimension: vec![1],
            scalar: true,
        }
    }

    fn log(name: &str, unit: &str, values: [f64; 5]) -> TestLog {
        TestLog {
            values,
            catalog: Catalog {
                name: "qc.dlis".into(),
                sha256: "a".repeat(64),
                bytes: 100,
                logical_files: 1,
                channel_count: 1,
                checksums: Checksums::default(),
                skipped_frames: vec![],
                skipped_private_records: 0,
                frames: vec![FrameInfo {
                    logical_file: 1,
                    name: "QC".into(),
                    label: "QC".into(),
                    origin: 0,
                    copy: 1,
                    axis: AxisKind::MeasuredDepth,
                    depth: channel("DEPTH", "m"),
                    min_depth: 1000.0,
                    max_depth: 1004.0,
                    row_count: 5,
                    channels: vec![channel(name, unit)],
                    vector_channels: vec![],
                    unplotted_channels: 0,
                }],
            },
        }
    }

    #[test]
    fn cuenta_senales_y_conserva_una_marca_por_fila() {
        let log = log("GR", "gAPI", [30.0, -5.0, 0.0, f64::NAN, 350.0]);
        let qc = inspect(&log, 0, 0).unwrap();
        assert_eq!(qc.rows, 5);
        assert_eq!(qc.finite, 4);
        assert_eq!(qc.non_finite, 1);
        assert_eq!(qc.zeros, 1);
        assert_eq!(qc.negatives, 1);
        assert_eq!(qc.outside_reference, 2);
        assert_eq!(qc.flagged, 4);
        assert_eq!(qc.flags.len(), 4);
        assert_eq!(qc.flags[0].kind, QcKind::Negative);
        assert_eq!(qc.flags[1].kind, QcKind::Zero);
        assert_eq!(qc.flags[2].kind, QcKind::NonFinite);
        assert_eq!(qc.flags[3].kind, QcKind::OutsideReference);
        assert!(qc.reference.unwrap().contains("gamma"));
    }

    #[test]
    fn cubre_sonico_y_resistividad_con_referencias_explicitas() {
        let sonic = log("DT", "us/ft", [100.0, -1.0, 0.0, 200.0, 50.0]);
        let qc = inspect(&sonic, 0, 0).unwrap();
        assert_eq!(
            qc.reference,
            Some("DT 40–140 µs/ft (referencia de QC, no regla universal)")
        );
        assert_eq!(qc.outside_reference, 3);
        assert_eq!(qc.negatives, 1);
        assert_eq!(qc.zeros, 1);
        assert_eq!(qc.flagged, 3);

        let resistivity = log("RDEP", "ohm.m", [1.0, -1.0, 0.0, 100.0, 1000.0]);
        let qc = inspect(&resistivity, 0, 0).unwrap();
        assert!(qc.reference.unwrap().contains("resistividad > 0"));
        assert_eq!(qc.outside_reference, 2);
        assert_eq!(qc.negatives, 1);
        assert_eq!(qc.zeros, 1);
        assert_eq!(qc.flagged, 2);
    }

    #[test]
    fn convierte_fracciones_para_comparar_y_marca_unidad_ausente() {
        let fraction = log("HFK", "m3/m3", [0.5, 1.5, -0.1, f64::NAN, 0.0]);
        let qc = inspect(&fraction, 0, 0).unwrap();
        assert_eq!(
            qc.reference,
            Some("potasio 0–100 % tras convertir la fracción")
        );
        assert_eq!(qc.outside_reference, 2);
        assert_eq!(qc.negatives, 1);
        assert_eq!(qc.zeros, 1);

        let missing = log("HFK", "", [0.5, 1.5, -0.1, f64::NAN, 0.0]);
        let qc = inspect(&missing, 0, 0).unwrap();
        assert!(qc.unit_missing);
        assert!(qc.reference.is_none());
    }
    #[test]
    fn cubre_pef_y_caliper_sin_inventar_rangos_universales() {
        let pef = log("PEF", "b/e", [2.0, -1.0, 0.0, 5.0, 20.0]);
        let qc = inspect(&pef, 0, 0).unwrap();
        assert_eq!(
            qc.reference,
            Some("PEF > 0 (señal física; no hay rango universal)")
        );
        assert_eq!(qc.outside_reference, 2);
        assert_eq!(qc.negatives, 1);
        assert_eq!(qc.zeros, 1);

        let caliper = log("CALI", "in", [8.5, -1.0, 0.0, 12.0, 8.0]);
        let qc = inspect(&caliper, 0, 0).unwrap();
        assert!(qc.reference.unwrap().contains("caliper > 0"));
        assert_eq!(qc.outside_reference, 2);
        assert_eq!(qc.flagged, 2);
    }
}
