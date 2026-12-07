use std::fs::OpenOptions;
use std::io::Write;
use std::ops::Range;
use std::sync::Arc;

use visor_dlis::bundle::{verify_bundle, write_bundle};
use visor_dlis::export::{verify_curve_csv, verify_vsh_csv};
use visor_dlis::las::csv_to_las;
use visor_dlis::model::{
    AxisKind, Catalog, ChannelInfo, Checksums, Evidence, FrameInfo, OpenLog, ReadResult, Sample,
};
use visor_dlis::petrophysics::VshParameters;
use visor_dlis::session::Session;

struct FakeLog {
    catalog: Catalog,
    nan_row_3: bool,
}

impl OpenLog for FakeLog {
    fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    fn read_samples(
        &self,
        frame: usize,
        channel: usize,
        rows: Range<usize>,
    ) -> ReadResult<Vec<Sample>> {
        if frame != 0 || channel > 1 || rows.end > 3 {
            return Err("fuera del catálogo sintético".into());
        }
        Ok(rows
            .map(|index| sample(index + 1, self.nan_row_3 && index == 2))
            .collect())
    }
}

fn sample(row: usize, is_nan: bool) -> Sample {
    let value = if is_nan {
        f64::NAN
    } else if row == 2 {
        -999.25
    } else {
        30.0
    };
    Sample {
        row,
        frame_number: row as u32,
        depth: 1000.0 + row as f64,
        value,
        evidence: Evidence {
            visible_record_offset: 0,
            segment_offset: 4,
            frame_number_offset: 8,
            depth_offset: 9,
            depth_bytes: vec![0; 8],
            depth_parts: vec![],
            value_offset: 17,
            value_bytes: (value as f32).to_be_bytes().to_vec(),
            value_parts: vec![],
        },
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
        position_in_row: 8,
        dimension: vec![1],
        scalar: true,
    }
}

fn catalog() -> Catalog {
    Catalog {
        name: "sintetico.dlis".into(),
        sha256: "f".repeat(64),
        bytes: 100,
        logical_files: 1,
        channel_count: 2,
        checksums: Checksums::default(),
        skipped_frames: vec![],
        skipped_private_records: 0,
        frames: vec![FrameInfo {
            logical_file: 1,
            name: "[0,1,SINTETICO/BOREHOLE-DEPTH/1/.1/M]".into(),
            label: "SINTETICO".into(),
            origin: 0,
            copy: 1,
            axis: AxisKind::MeasuredDepth,
            depth: channel("DEPTH", "m"),
            min_depth: 1001.0,
            max_depth: 1003.0,
            row_count: 3,
            channels: vec![channel("GR", "gAPI"), channel("MTHA", "ppm")],
            vector_channels: vec![],
            unplotted_channels: 0,
        }],
    }
}

#[test]
fn una_huella_distinta_no_hereda_la_interpretacion_del_caso() {
    let mut session = Session::new(Box::new(FakeLog {
        catalog: catalog(),
        nan_row_3: false,
    }))
    .unwrap();
    assert_eq!(session.selected().row, 1);
    assert_eq!(session.channel().name, "GR");

    session.show(0, 0, 2).unwrap();
    assert_eq!(session.selected().value, -999.25);
    assert!(!session.possible_gap(session.selected()));
    let card = session.evidence_card(false);
    assert!(card.contains("Regla de vista: sin marca de hueco"));
    assert!(card.contains("Inspección REA: no registrada para esta huella"));
}

#[test]
fn vsh_maneja_limites_sinteticos_sin_panicos_y_rechaza_manipulaciones() {
    let session = Session::new(Box::new(FakeLog {
        catalog: catalog(),
        nan_row_3: true,
    }))
    .unwrap();
    let params = VshParameters::new(20.0, 120.0, false).unwrap();

    // Fila 3 no finita (NaN): falla como Err y se cuenta en el resumen.
    assert!(session.vsh_card_at(0, 3, params).is_err());
    // Curva incompatible (ppm): rechazada.
    assert!(session.vsh_card_at(1, 1, params).is_err());

    let summary = session.vsh_summary(0, params).unwrap();
    assert_eq!(summary.total_rows, 3);
    assert_eq!(summary.non_finite, 1);
    assert_eq!(summary.below_zero, 1);
    assert_eq!(summary.above_one, 0);

    let passport = session.vsh_card_at(0, 1, params).unwrap();
    assert!((session.verify_vsh(&passport).unwrap().result - 0.1).abs() < 1e-15);
    assert!(
        session
            .verify_vsh(&passport.replace("en 0x11", "en 0x12"))
            .is_err()
    );
    assert!(
        session
            .verify_vsh(&passport.replace("41 F0 00 00", "41 F0 00 01"))
            .is_err()
    );
    assert!(
        session
            .verify_vsh(&passport.replace(
                "Vsh lineal depende de GRmin y GRmax elegidos; no identifica tipo de arcilla ni litología.",
                "esto prueba arcilla pura"
            ))
            .is_err()
    );
}

#[test]
fn el_qc_y_la_ficha_de_unidad_conservan_la_evidencia() {
    let session = Session::new(Box::new(FakeLog {
        catalog: catalog(),
        nan_row_3: true,
    }))
    .unwrap();
    let qc = session.curve_qc().unwrap();
    assert_eq!(qc.rows, 3);
    assert_eq!(qc.finite, 2);
    assert_eq!(qc.non_finite, 1);
    assert_eq!(qc.negatives, 1);
    assert_eq!(qc.outside_reference, 1);
    assert_eq!(qc.flags.len(), 2);
    assert_eq!(qc.flags[0].kind, visor_dlis::qc::QcKind::Negative);
    assert!(qc.reference.unwrap().contains("gamma"));
    let card = session.unit_card(0, session.selected());
    assert!(card.contains("Sin conversión aplicada"));
    assert!(card.contains("41 F0 00 00"));
    assert!(card.contains("no sustituye el pasaporte"));
}

#[test]
fn csv_vsh_conserva_nan_extremos_y_metadatos_como_texto() {
    let test_log = || {
        let mut catalog = catalog();
        catalog.frames[0].name = "=nombre,\"entre comillas\"".into();
        Box::new(FakeLog {
            catalog,
            nan_row_3: true,
        })
    };
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("prueba.csv");
    let session = Session::new(test_log()).unwrap();
    let parameters = VshParameters::new(20.0, 120.0, true).unwrap();
    assert_eq!(
        session.vsh_export(parameters).unwrap().save(&path).unwrap(),
        3
    );
    assert_eq!(verify_vsh_csv(test_log(), &path).unwrap(), 3);

    let mut csv = csv::Reader::from_path(&path).unwrap();
    let columns = csv.headers().unwrap().clone();
    let col = |name| columns.iter().position(|col| col == name).unwrap();
    let rows = csv.records().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(&rows[0][col("grupo")], "'=nombre,\"entre comillas\"");
    assert_eq!(&rows[1][col("gr")], "-999.25");
    assert_eq!(&rows[1][col("vsh_lineal_v_v")], "-10.1925");
    assert_eq!(&rows[1][col("vsh_resultado_v_v")], "0");
    assert_eq!(&rows[1][col("posible_hueco")], "false");
    assert_eq!(&rows[2][col("estado_vsh")], "gr_no_finito");
    assert_eq!(&rows[2][col("gr")], "");
    assert_eq!(&rows[2][col("vsh_resultado_v_v")], "");
    assert_eq!(&rows[2][col("bytes_gr")], "7F C0 00 00");
}

#[test]
fn convierte_el_csv_en_las_con_procedencia_y_null() {
    let test_log = || FakeLog {
        catalog: catalog(),
        nan_row_3: true,
    };
    let dir = tempfile::tempdir().unwrap();
    let csv = dir.path().join("vsh.csv");
    let session = Session::new(Box::new(test_log())).unwrap();
    session
        .vsh_export(VshParameters::new(20.0, 120.0, true).unwrap())
        .unwrap()
        .save(&csv)
        .unwrap();
    let las = dir.path().join("vsh.las");
    let report = csv_to_las(&csv, &las).unwrap();
    assert_eq!(report.rows, 3);
    assert_eq!(report.nulls, 1);
    let text = std::fs::read_to_string(&las).unwrap();
    assert!(text.contains("VERS. 2.0"));
    assert!(text.contains("WRAP. NO"));
    assert!(text.contains("NULL. -1.0E30"));
    assert!(text.contains("VSH.v/v"));
    assert!(
        text.contains("SHA256. - ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff")
    );
    assert!(text.contains("1001.000000 0.1000000000"));
    assert!(text.contains("1003.000000 -1.0E30"));
    assert!(csv_to_las(&csv, &las).is_err());
}

#[test]
fn la_auditoria_registra_abrir_vista_y_verificacion() {
    let mut session = Session::new(Box::new(FakeLog {
        catalog: catalog(),
        nan_row_3: false,
    }))
    .unwrap();
    session.show(0, 0, 2).unwrap();
    let card = session.evidence_card(false);
    session.verify_card(&card).unwrap();
    let csv = session.audit_csv();
    assert!(csv.starts_with("hora_unix,archivo,sha256,accion,detalle"));
    assert!(csv.contains(",abrir,"));
    assert!(csv.contains(",vista,"));
    assert!(csv.contains(",verificar ficha,"));
    assert!(csv.contains("aceptada"));
    assert!(session.audit_entries().len() >= 3);

    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("auditoria.csv");
    assert_eq!(
        session.save_audit(&path).unwrap(),
        session.audit_entries().len()
    );
    assert!(path.is_file());
    assert!(session.save_audit(&path).is_err());
}

#[test]
fn el_paquete_de_evidencia_coteja_hash_csv_y_manifiesto() {
    let test_log = || FakeLog {
        catalog: catalog(),
        nan_row_3: true,
    };
    let dir = tempfile::tempdir().unwrap();
    let csv = dir.path().join("vsh.csv");
    let session = Session::new(Box::new(test_log())).unwrap();
    let parameters = VshParameters::new(20.0, 120.0, true).unwrap();
    session.vsh_export(parameters).unwrap().save(&csv).unwrap();

    let bundle = dir.path().join("paquete");
    let report = write_bundle(Arc::new(test_log()), &csv, &bundle).unwrap();
    assert_eq!(report.rows, 3);
    assert!(report.manifest.is_file());
    assert!(report.readme.is_file());
    assert_eq!(report.csv, bundle.join("vsh.csv"));
    let verified = verify_bundle(Arc::new(test_log()), &bundle).unwrap();
    assert_eq!(verified.rows, 3);
    assert_eq!(verified.sha256_csv, report.sha256_csv);

    assert!(write_bundle(Arc::new(test_log()), &csv, &bundle).is_err());

    let mut altered = OpenOptions::new()
        .append(true)
        .open(bundle.join("vsh.csv"))
        .unwrap();
    writeln!(altered).unwrap();
    drop(altered);
    let error = verify_bundle(Arc::new(test_log()), &bundle)
        .err()
        .expect("el CSV alterado debe fallar");
    assert!(error.contains("SHA-256 del CSV"), "{error}");

    let empty = dir.path().join("paquete-vacio");
    std::fs::create_dir(&empty).unwrap();
    let direct = session.vsh_export(parameters).unwrap();
    let report = direct.bundle(&csv, &empty).unwrap();
    assert_eq!(report.rows, 3);
    assert_eq!(verify_bundle(Arc::new(test_log()), &empty).unwrap().rows, 3);

    let second = dir.path().join("paquete-2");
    let report = write_bundle(Arc::new(test_log()), &csv, &second).unwrap();
    let manifest = std::fs::read_to_string(&report.manifest).unwrap();
    std::fs::write(
        &report.manifest,
        manifest.replace(&report.sha256_csv, &"0".repeat(64)),
    )
    .unwrap();
    let error = verify_bundle(Arc::new(test_log()), &second)
        .err()
        .expect("el manifiesto alterado debe fallar");
    assert!(error.contains("SHA-256 del CSV"), "{error}");
}

#[test]
fn csv_original_coteja_una_curva_sin_calculo_y_conserva_sus_bytes() {
    let test_log = || FakeLog {
        catalog: catalog(),
        nan_row_3: true,
    };
    let mut session = Session::new(Box::new(test_log())).unwrap();
    session.show(0, 1, 2).unwrap();
    let export = session.reading_export();
    session.show(0, 0, 1).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("lectura.csv");
    assert_eq!(export.save(&path).unwrap(), 3);
    assert_eq!(verify_curve_csv(Arc::new(test_log()), &path).unwrap(), 3);
    assert!(verify_vsh_csv(Box::new(test_log()), &path).is_err());

    let mut csv = csv::Reader::from_path(&path).unwrap();
    let columns = csv.headers().unwrap().clone();
    let col = |name| columns.iter().position(|col| col == name).unwrap();
    let rows = csv.records().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(&rows[0][col("esquema")], "visor-dlis-lectura-1");
    assert_eq!(&rows[0][col("curva")], "MTHA · origen 0 · copia 1");
    assert_eq!(&rows[0][col("canal_eje")], "DEPTH · origen 0 · copia 1");
    assert_eq!(&rows[1][col("lectura")], "-999.25");
    assert_eq!(&rows[1][col("posible_hueco")], "false");
    assert_eq!(&rows[2][col("estado_lectura")], "no_finita");
    assert_eq!(&rows[2][col("lectura")], "");
    assert_eq!(&rows[2][col("bytes_lectura")], "7F C0 00 00");
    assert_eq!(&rows[2][col("intervalos_lectura")], "[0x11, 0x15)");
}
