//! Exportación CSV con procedencia y cotejo completo. Cada esquema declara sus
//! columnas; el verificador reproduce el archivo y compara byte a byte.
use std::fs::File;
use std::io::{self, BufReader, Read, Seek, Write};
use std::path::Path;
use std::sync::Arc;

use crate::bundle::{BundleReport, write_bundle};
use crate::format::{card_identity, hex_bytes, offset, physical_location};
use crate::model::{CurveLocation, OpenLog, ReadResult, Sample, read_range};
use crate::petrophysics::{DensityPorosityParameters, FORMULA, VSH_FORMULA, VshParameters};
use crate::session::CaseStudy;

const PREFIX_LIMIT: u64 = 64 * 1024;
const BATCH_ROWS: usize = 1024;
const IDENTITY: &[&str] = &[
    "esquema",
    "sha256_dlis",
    "grupo",
    "archivo_logico",
    "curva",
    "representacion",
];
const PROVENANCE: &[&str] = &[
    "eje",
    "unidad_eje",
    "source_declarado",
    "offset_source",
    "rp66_presentes",
    "rp66_discrepancias",
];
const COORDINATES: &[&str] = &["fila", "frameno", "valor_eje"];
const VSH_COLUMNS: &[&str] = &[
    "gr",
    "vsh_lineal_v_v",
    "vsh_resultado_v_v",
    "estado_vsh",
    "posible_hueco",
];
const DENSITY_COLUMNS: &[&str] = &["rhob", "phi_d_v_v", "estado_phi_d"];
const READING_COLUMNS: &[&str] = &["lectura", "estado_lectura", "posible_hueco"];
const ROW_EVIDENCE: &[&str] = &[
    "registro_visible",
    "segmento",
    "intervalos_eje",
    "bytes_eje",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum CsvSchema {
    Vsh1,
    Density1,
    Reading1,
}

impl CsvSchema {
    fn id(self) -> &'static str {
        match self {
            Self::Vsh1 => "visor-dlis-vsh-1",
            Self::Density1 => "visor-dlis-phi-d-1",
            Self::Reading1 => "visor-dlis-lectura-1",
        }
    }

    fn columns(self) -> impl Iterator<Item = &'static str> {
        let (unit, parameters, results, reading): (_, &[_], &[_], &[_]) = match self {
            Self::Vsh1 => (
                "unidad_gr",
                &["formula", "grmin", "grmax", "recorte_0_1"],
                VSH_COLUMNS,
                &["intervalos_gr", "bytes_gr"],
            ),
            Self::Density1 => (
                "unidad_rhob",
                &["formula", "rho_matriz_g_cm3", "rho_fluido_g_cm3"],
                DENSITY_COLUMNS,
                &["intervalos_rhob", "bytes_rhob"],
            ),
            Self::Reading1 => (
                "unidad_curva",
                &["canal_eje"],
                READING_COLUMNS,
                &["intervalos_lectura", "bytes_lectura"],
            ),
        };
        IDENTITY
            .iter()
            .copied()
            .chain([unit])
            .chain(PROVENANCE.iter().copied())
            .chain(parameters.iter().copied())
            .chain(COORDINATES.iter().copied())
            .chain(results.iter().copied())
            .chain(ROW_EVIDENCE.iter().copied())
            .chain(reading.iter().copied())
    }
}

#[derive(Clone, Copy)]
enum ExportKind {
    Vsh(VshParameters),
    Density(DensityPorosityParameters),
    Reading,
}

impl ExportKind {
    fn schema(self) -> CsvSchema {
        match self {
            Self::Vsh(_) => CsvSchema::Vsh1,
            Self::Density(_) => CsvSchema::Density1,
            Self::Reading => CsvSchema::Reading1,
        }
    }
}

/// Instantánea del grupo, su canal de entrada y los parámetros, cuando hay cálculo.
#[derive(Clone)]
pub struct CurveExport {
    log: Arc<dyn OpenLog>,
    location: CurveLocation,
    kind: ExportKind,
    possible_gap_value: Option<f64>,
}

pub type VshExport = CurveExport;

impl CurveExport {
    pub(crate) fn vsh(
        log: Arc<dyn OpenLog>,
        location: CurveLocation,
        parameters: VshParameters,
    ) -> ReadResult<Self> {
        if !log.catalog().frames[location.frame].is_gamma_ray_for_vsh(location.channel) {
            return Err("La exportación requiere una curva GR compatible en gAPI o API.".into());
        }
        let parameters = VshParameters::new(
            parameters.gr_min,
            parameters.gr_max,
            parameters.clip_to_unit,
        )?;
        let possible_gap_value = CaseStudy::gap_value_for(log.catalog(), location);
        Ok(Self {
            log,
            location,
            kind: ExportKind::Vsh(parameters),
            possible_gap_value,
        })
    }

    pub(crate) fn density(
        log: Arc<dyn OpenLog>,
        frame: usize,
        parameters: DensityPorosityParameters,
    ) -> ReadResult<Self> {
        let pair = log.catalog().frames[frame]
            .density_neutron_pair()
            .ok_or("La exportación φD requiere un grupo compatible con densidad–neutrón.")?;
        let parameters = DensityPorosityParameters::new(parameters.matrix, parameters.fluid)?;
        Ok(Self {
            log,
            location: CurveLocation {
                frame,
                channel: pair.density,
            },
            kind: ExportKind::Density(parameters),
            possible_gap_value: None,
        })
    }

    pub(crate) fn reading(log: Arc<dyn OpenLog>, location: CurveLocation) -> Self {
        let possible_gap_value = CaseStudy::gap_value_for(log.catalog(), location);
        Self {
            log,
            location,
            kind: ExportKind::Reading,
            possible_gap_value,
        }
    }

    pub fn name(&self) -> &'static str {
        match self.kind {
            ExportKind::Vsh(_) => "Vsh",
            ExportKind::Density(_) => "φD",
            ExportKind::Reading => "curva original",
        }
    }

    pub fn default_filename(&self) -> &'static str {
        match self.kind {
            ExportKind::Vsh(_) => "vsh.csv",
            ExportKind::Density(_) => "phi-d.csv",
            ExportKind::Reading => "curva.csv",
        }
    }

    /// Publica un CSV completo con un nombre nuevo en el directorio elegido.
    pub fn save(&self, path: &Path) -> ReadResult<usize> {
        save_new_csv(path, |file| self.write_csv(file))
    }

    /// Crea el paquete de evidencia a partir de un CSV ya guardado.
    pub fn bundle(&self, csv: &Path, directory: &Path) -> ReadResult<BundleReport> {
        write_bundle(Arc::clone(&self.log), csv, directory)
    }

    fn write_csv(&self, destination: impl Write) -> ReadResult<usize> {
        let mut csv = csv::WriterBuilder::new()
            .terminator(csv::Terminator::CRLF)
            .from_writer(destination);
        csv.write_record(self.kind.schema().columns())
            .map_err(csv_error)?;
        let metadata = self.metadata();
        let CurveLocation { frame, channel } = self.location;
        let count = self.log.catalog().frames[frame].row_count;
        for first in (0..count).step_by(BATCH_ROWS) {
            let end = (first + BATCH_ROWS).min(count);
            for sample in read_range(self.log.as_ref(), frame, channel, first..end)? {
                self.write_sample(&mut csv, &metadata, &sample)?;
            }
        }
        csv.flush().map_err(csv_error)?;
        Ok(count)
    }

    fn metadata(&self) -> Vec<String> {
        let catalog = self.log.catalog();
        let frame = &catalog.frames[self.location.frame];
        let curve = &frame.channels[self.location.channel];
        let (declared_source, source_offset) = curve.source.as_ref().map_or_else(
            || (String::new(), String::new()),
            |source| {
                (
                    format!(
                        "{} {}",
                        source.kind,
                        card_identity(&source.name, source.origin, source.copy)
                    ),
                    offset(source.offset),
                )
            },
        );
        let mut metadata = vec![
            self.kind.schema().id().into(),
            catalog.sha256.clone(),
            csv_text(&frame.name),
            card_identity(frame.logical_file, frame.origin, frame.copy),
            csv_text(&card_identity(&curve.name, curve.origin, curve.copy)),
            format!(
                "{} ({:02X}), +{} bytes",
                curve.representation, curve.representation_code, curve.position_in_row
            ),
            csv_text(curve.unit.as_deref().unwrap_or_default()),
            frame.axis.label().into(),
            csv_text(frame.depth.unit.as_deref().unwrap_or_default()),
            csv_text(&declared_source),
            source_offset,
            catalog.checksums.present.to_string(),
            catalog.checksums.mismatched.to_string(),
        ];
        match self.kind {
            ExportKind::Vsh(parameters) => metadata.extend([
                VSH_FORMULA.into(),
                parameters.gr_min.to_string(),
                parameters.gr_max.to_string(),
                parameters.clip_to_unit.to_string(),
            ]),
            ExportKind::Density(parameters) => metadata.extend([
                FORMULA.into(),
                parameters.matrix.to_string(),
                parameters.fluid.to_string(),
            ]),
            ExportKind::Reading => metadata.push(csv_text(&card_identity(
                &frame.depth.name,
                frame.depth.origin,
                frame.depth.copy,
            ))),
        }
        metadata
    }

    fn write_sample(
        &self,
        csv: &mut csv::Writer<impl Write>,
        metadata: &[String],
        sample: &Sample,
    ) -> ReadResult<()> {
        let coordinates = [
            sample.row.to_string(),
            sample.frame_number.to_string(),
            finite_text(sample.depth),
        ];
        let evidence = sample_evidence(sample);
        let row = metadata.iter().chain(&coordinates);
        match self.kind {
            ExportKind::Vsh(parameters) => csv.write_record(
                row.chain(&self.vsh_fields(sample.value, parameters))
                    .chain(&evidence),
            ),
            ExportKind::Density(parameters) => csv.write_record(
                row.chain(&density_fields(sample.value, parameters))
                    .chain(&evidence),
            ),
            ExportKind::Reading => {
                let status = if sample.value.is_finite() {
                    "finita"
                } else {
                    "no_finita"
                };
                let reading = [
                    finite_text(sample.value),
                    status.into(),
                    (self.possible_gap_value == Some(sample.value)).to_string(),
                ];
                csv.write_record(row.chain(&reading).chain(&evidence))
            }
        }
        .map_err(csv_error)
    }

    fn vsh_fields(&self, gr: f64, parameters: VshParameters) -> [String; VSH_COLUMNS.len()] {
        let evaluation = parameters.evaluate(gr);
        let status = if !gr.is_finite() {
            "gr_no_finito"
        } else {
            fraction_status(evaluation.raw)
        };
        [
            finite_text(gr),
            finite_text(evaluation.raw),
            finite_text(evaluation.value),
            status.into(),
            (self.possible_gap_value == Some(gr)).to_string(),
        ]
    }
}

pub(crate) fn save_new_csv<T>(
    path: &Path,
    write: impl FnOnce(&mut File) -> ReadResult<T>,
) -> ReadResult<T> {
    if !path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
    {
        return Err("El nombre del archivo debe terminar en .csv.".into());
    }
    let parent = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| format!("No se pudo crear el archivo temporal: {error}"))?;
    let written = write(temporary.as_file_mut())?;
    temporary.as_file().sync_all().map_err(csv_error)?;
    temporary.persist_noclobber(path).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            "El destino ya existe. Elige otro nombre para conservarlo.".into()
        } else {
            format!("No se pudo guardar {}: {}", path.display(), error.error)
        }
    })?;
    Ok(written)
}

fn density_fields(
    rhob: f64,
    parameters: DensityPorosityParameters,
) -> [String; DENSITY_COLUMNS.len()] {
    let (porosity, status) = if !rhob.is_finite() {
        (String::new(), "rhob_no_finita")
    } else if rhob <= 0.0 {
        (String::new(), "rhob_no_positiva")
    } else {
        let fraction = parameters.density_porosity(rhob);
        (finite_text(fraction), fraction_status(fraction))
    };
    [finite_text(rhob), porosity, status.into()]
}

fn sample_evidence(sample: &Sample) -> [String; ROW_EVIDENCE.len() + 2] {
    let evidence = &sample.evidence;
    [
        offset(evidence.visible_record_offset),
        offset(evidence.segment_offset),
        intervals(
            evidence.depth_offset,
            &evidence.depth_parts,
            evidence.depth_bytes.len(),
        ),
        hex_bytes(&evidence.depth_bytes),
        intervals(
            evidence.value_offset,
            &evidence.value_parts,
            evidence.value_bytes.len(),
        ),
        hex_bytes(&evidence.value_bytes),
    ]
}

fn fraction_status(fraction: f64) -> &'static str {
    if !fraction.is_finite() {
        "calculo_no_finito"
    } else if fraction < 0.0 {
        "menor_que_0"
    } else if fraction > 1.0 {
        "mayor_que_1"
    } else {
        "entre_0_y_1"
    }
}

fn finite_text(number: f64) -> String {
    if number.is_finite() {
        number.to_string()
    } else {
        String::new()
    }
}

fn intervals(first: usize, parts: &[std::ops::Range<usize>], length: usize) -> String {
    if parts.is_empty() {
        return format!("[{}, {})", offset(first), offset(first + length));
    }
    physical_location(first, parts)
}

pub(crate) fn csv_text(text: &str) -> String {
    // Las comillas de CSV no inhiben las fórmulas de una hoja de cálculo.
    if text.starts_with(['\'', '\t', '\r', '\n'])
        || text
            .trim_start()
            .starts_with(['=', '+', '-', '@', '＝', '＋', '－', '＠'])
    {
        format!("'{text}")
    } else {
        text.into()
    }
}

fn csv_error(error: impl std::fmt::Display) -> String {
    format!("CSV: {error}")
}

/// Lee los parámetros del CSV y coteja todas las filas en el orden exportado.
pub fn verify_vsh_csv(log: Box<dyn OpenLog>, path: &Path) -> ReadResult<usize> {
    verify_csv(Arc::from(log), path, Some(CsvSchema::Vsh1))
}

/// Acepta los esquemas de curva original, Vsh y φD y coteja todo el CSV contra el DLIS.
pub fn verify_curve_csv(log: Arc<dyn OpenLog>, path: &Path) -> ReadResult<usize> {
    verify_csv(log, path, None)
}

fn verify_csv(
    log: Arc<dyn OpenLog>,
    path: &Path,
    expected: Option<CsvSchema>,
) -> ReadResult<usize> {
    if !path.metadata().map_err(csv_error)?.is_file() {
        return Err("Selecciona un archivo CSV regular.".into());
    }
    let mut input = File::open(path).map_err(csv_error)?;
    let claim = CsvClaim::read((&mut input).take(PREFIX_LIMIT))?;
    if expected.is_some_and(|schema| schema != claim.schema) {
        return Err("El archivo no es un CSV de Vsh.".into());
    }
    let export = claim.export(log)?;
    input.rewind().map_err(csv_error)?;
    let mut comparison = CsvComparison {
        input: BufReader::new(input),
        compared_bytes: 0,
    };
    let count = export.write_csv(&mut comparison)?;
    if comparison.input.read(&mut [0]).map_err(csv_error)? != 0 {
        return Err("El CSV contiene datos adicionales después de la última fila.".into());
    }
    Ok(count)
}

struct CsvClaim {
    schema: CsvSchema,
    first: csv::StringRecord,
}

impl CsvClaim {
    fn read(input: impl Read) -> ReadResult<Self> {
        let mut csv = csv::Reader::from_reader(input);
        let headers = csv.headers().map_err(csv_error)?.clone();
        let first = csv
            .records()
            .next()
            .ok_or("El CSV no contiene muestras.")?
            .map_err(csv_error)?;
        let schema = [CsvSchema::Vsh1, CsvSchema::Density1, CsvSchema::Reading1]
            .into_iter()
            .find(|schema| Some(schema.id()) == first.get(0))
            .ok_or("El esquema del CSV no es compatible con esta versión del visor.")?;
        if !headers.iter().eq(schema.columns()) {
            return Err("Las columnas no corresponden al esquema declarado en el CSV.".into());
        }
        Ok(Self { schema, first })
    }

    fn field(&self, name: &str) -> ReadResult<&str> {
        self.schema
            .columns()
            .position(|column| column == name)
            .and_then(|index| self.first.get(index))
            .ok_or_else(|| format!("Falta la columna {name}."))
    }

    fn location(&self, log: &dyn OpenLog) -> ReadResult<CurveLocation> {
        if self.field("sha256_dlis")? != log.catalog().sha256 {
            return Err("El SHA-256 del CSV no coincide con el DLIS abierto.".into());
        }
        let group = self.field("grupo")?;
        let logical = self.field("archivo_logico")?;
        let channel = self.field("curva")?;
        let (frame_id, frame) = log
            .catalog()
            .frames
            .iter()
            .enumerate()
            .find(|(_, frame)| {
                csv_text(&frame.name) == group
                    && card_identity(frame.logical_file, frame.origin, frame.copy) == logical
            })
            .ok_or("El grupo del CSV no coincide con el DLIS.")?;
        let channel_id = frame
            .channels
            .iter()
            .position(|curve| {
                csv_text(&card_identity(&curve.name, curve.origin, curve.copy)) == channel
            })
            .ok_or("La curva del CSV no coincide con el grupo.")?;
        Ok(CurveLocation {
            frame: frame_id,
            channel: channel_id,
        })
    }

    fn number(&self, field: &str) -> ReadResult<f64> {
        self.field(field)?
            .parse()
            .map_err(|_| format!("El campo {field} no es un número válido."))
    }

    fn export(&self, log: Arc<dyn OpenLog>) -> ReadResult<CurveExport> {
        let location = self.location(log.as_ref())?;
        match self.schema {
            CsvSchema::Reading1 => Ok(CurveExport::reading(log, location)),
            CsvSchema::Vsh1 => {
                let clip = self.field("recorte_0_1")?.parse().map_err(csv_error)?;
                let parameters =
                    VshParameters::new(self.number("grmin")?, self.number("grmax")?, clip)?;
                CurveExport::vsh(log, location, parameters)
            }
            CsvSchema::Density1 => {
                let parameters = DensityPorosityParameters::new(
                    self.number("rho_matriz_g_cm3")?,
                    self.number("rho_fluido_g_cm3")?,
                )?;
                let export = CurveExport::density(log, location.frame, parameters)?;
                if export.location.channel != location.channel {
                    return Err("La curva declarada no corresponde al RHOB del grupo.".into());
                }
                Ok(export)
            }
        }
    }
}

struct CsvComparison {
    input: BufReader<File>,
    compared_bytes: u64,
}

impl Write for CsvComparison {
    fn write(&mut self, mut expected: &[u8]) -> io::Result<usize> {
        let length = expected.len();
        let mut bytes = [0; 8192];
        while !expected.is_empty() {
            let size = expected.len().min(bytes.len());
            let current = &mut bytes[..size];
            self.input.read_exact(current).map_err(|error| {
                if error.kind() == io::ErrorKind::UnexpectedEof {
                    io::Error::new(error.kind(), "El CSV está incompleto.")
                } else {
                    error
                }
            })?;
            if let Some(difference) = current
                .iter()
                .zip(expected.iter())
                .position(|(left, right)| left != right)
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!(
                        "El CSV difiere del cálculo y la evidencia del DLIS en el byte {}.",
                        self.compared_bytes + difference as u64
                    ),
                ));
            }
            self.compared_bytes += size as u64;
            expected = &expected[size..];
        }
        Ok(length)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
