//! Integración de la cadena de evidencia: sesión → CSV → paquete → LAS,
//! con rechazo de manipulaciones y sin sobrescribir archivos existentes.
//! Usa un lector sintético propio; no depende del corpus ni de otros tests.

use std::fs;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use visor_dlis::bundle::{BUNDLE_SCHEMA, MANIFEST_FILE, README_FILE, verify_bundle, write_bundle};
use visor_dlis::export::verify_curve_csv;
use visor_dlis::las::csv_to_las;
use visor_dlis::model::{
    AxisKind, Catalog, ChannelInfo, Checksums, Evidence, FrameInfo, OpenLog, ReadResult, Sample,
};
use visor_dlis::petrophysics::{VSH_FORMULA, VshParameters};
use visor_dlis::qc::QcKind;
use visor_dlis::session::Session;

const ROWS: usize = 4;

fn expect_error<T>(result: ReadResult<T>, message: &str) -> String {
    match result {
        Err(error) => error,
        Ok(_) => panic!("{message}"),
    }
}

const GR: [f64; ROWS] = [30.0, -5.0, 90.0, f64::NAN];
const RHOB: [f64; ROWS] = [2.4, 2.55, 2.6, f64::NAN];
const NPHI: [f64; ROWS] = [0.2, 0.25, 0.3, f64::NAN];

struct FakeLog {
    catalog: Catalog,
    values: [[f64; ROWS]; 3],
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
        if frame != 0 || channel >= self.values.len() || rows.end > ROWS {
            return Err("fuera del catálogo sintético".into());
        }
        Ok(rows
            .map(|index| sample(index, self.values[channel][index]))
            .collect())
    }
}

fn sample(index: usize, value: f64) -> Sample {
    let depth = 1000.0 + index as f64;
    let base = index * 32;
    Sample {
        row: index + 1,
        frame_number: (index + 1) as u32,
        depth,
        value,
        evidence: Evidence {
            visible_record_offset: base,
            segment_offset: base + 4,
            frame_number_offset: base + 8,
            depth_offset: base + 9,
            depth_bytes: (depth as f32).to_be_bytes().to_vec(),
            depth_parts: vec![],
            value_offset: base + 13,
            value_bytes: (value as f32).to_be_bytes().to_vec(),
            value_parts: vec![],
        },
    }
}

fn channel(name: &str, unit: &str, position_in_row: usize) -> ChannelInfo {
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
        position_in_row,
        dimension: vec![1],
        scalar: true,
    }
}

fn catalog() -> Catalog {
    Catalog {
        name: "integracion.dlis".into(),
        sha256: "d".repeat(64),
        bytes: 4096,
        logical_files: 1,
        channel_count: 3,
        checksums: Checksums::default(),
        skipped_frames: vec![],
        skipped_private_records: 0,
        frames: vec![FrameInfo {
            logical_file: 1,
            name: "SINTETICO-INTEGRACION".into(),
            label: "SINTETICO-INTEGRACION".into(),
            origin: 0,
            copy: 1,
            axis: AxisKind::MeasuredDepth,
            depth: channel("DEPTH", "m", 0),
            min_depth: 1000.0,
            max_depth: 1003.0,
            row_count: ROWS,
            channels: vec![
                channel("GR", "gAPI", 8),
                channel("RHOB", "g/cm3", 12),
                channel("NPHI", "v/v", 16),
            ],
            vector_channels: vec![],
            unplotted_channels: 0,
        }],
    }
}

fn fake_log() -> FakeLog {
    FakeLog {
        catalog: catalog(),
        values: [GR, RHOB, NPHI],
    }
}

fn new_session() -> Session {
    Session::new(Box::new(fake_log())).unwrap()
}

fn vsh_parameters() -> VshParameters {
    VshParameters::new(20.0, 120.0, false).unwrap()
}

fn exportar_vsh_csv(directory: &Path) -> PathBuf {
    let path = directory.join("vsh.csv");
    assert_eq!(
        new_session()
            .vsh_export(vsh_parameters())
            .unwrap()
            .save(&path)
            .unwrap(),
        ROWS
    );
    path
}

#[test]
fn csv_paquete_y_manifiesto_forman_una_cadena_verificable() {
    let dir = tempfile::tempdir().unwrap();
    let csv = exportar_vsh_csv(dir.path());
    assert_eq!(verify_curve_csv(Arc::new(fake_log()), &csv).unwrap(), ROWS);

    let bundle_dir = dir.path().join("paquete");
    let report = write_bundle(Arc::new(fake_log()), &csv, &bundle_dir).unwrap();
    assert_eq!(report.rows, ROWS);
    assert_eq!(report.csv, bundle_dir.join("vsh.csv"));
    assert_eq!(report.manifest, bundle_dir.join(MANIFEST_FILE));
    assert_eq!(report.readme, bundle_dir.join(README_FILE));
    assert!(report.csv.is_file());
    assert!(report.manifest.is_file());
    assert!(report.readme.is_file());
    assert_eq!(report.sha256_csv.len(), 64);
    assert!(
        report
            .sha256_csv
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );

    let manifest = fs::read_to_string(&report.manifest).unwrap();
    assert!(manifest.starts_with(
        "esquema,sha256_dlis,sha256_csv,archivo_csv,filas,esquema_csv,grupo,\
         archivo_logico,curva,formula,parametros,version_visor"
    ));
    let mut reader = csv::Reader::from_path(&report.manifest).unwrap();
    let headers = reader.headers().unwrap().clone();
    let record = reader.records().next().unwrap().unwrap();
    let field = |name: &str| {
        let index = headers.iter().position(|column| column == name).unwrap();
        record.get(index).unwrap()
    };
    let dlis_sha = "d".repeat(64);
    assert_eq!(field("esquema"), BUNDLE_SCHEMA);
    assert_eq!(field("sha256_dlis"), dlis_sha.as_str());
    assert_eq!(field("sha256_csv"), report.sha256_csv.as_str());
    assert_eq!(field("archivo_csv"), "vsh.csv");
    assert_eq!(field("filas").parse::<usize>().unwrap(), ROWS);
    assert_eq!(field("esquema_csv"), "visor-dlis-vsh-1");
    assert_eq!(field("grupo"), "SINTETICO-INTEGRACION");
    assert_eq!(field("archivo_logico"), "1 · origen 0 · copia 1");
    assert_eq!(field("curva"), "GR · origen 0 · copia 1");
    assert_eq!(field("formula"), VSH_FORMULA);
    assert_eq!(field("parametros"), "grmin=20;grmax=120;recorte_0_1=false");
    assert_eq!(field("version_visor"), env!("CARGO_PKG_VERSION"));

    let readme = fs::read_to_string(&report.readme).unwrap();
    assert!(readme.starts_with("Paquete de evidencia · Visor DLIS\n"));
    assert!(readme.contains("Archivo original: integracion.dlis\n"));
    assert!(readme.contains(&format!("SHA-256 original: {dlis_sha}\n")));
    assert!(readme.contains("CSV: vsh.csv\n"));
    assert!(readme.contains(&format!("SHA-256 del CSV: {}\n", report.sha256_csv)));
    assert!(readme.contains(&format!("Filas: {ROWS}\n")));
    assert!(readme.contains("Esquema del CSV: visor-dlis-vsh-1\n"));
    assert!(readme.contains("Cómo verificar:"));
    assert!(readme.contains("Qué no prueba:"));

    let verified = verify_bundle(Arc::new(fake_log()), &bundle_dir).unwrap();
    assert_eq!(verified.rows, ROWS);
    assert_eq!(verified.sha256_csv, report.sha256_csv);
}

#[test]
fn el_csv_del_paquete_se_convierte_en_las_con_cabecera_y_null() {
    let dir = tempfile::tempdir().unwrap();
    let csv = exportar_vsh_csv(dir.path());
    assert_eq!(verify_curve_csv(Arc::new(fake_log()), &csv).unwrap(), ROWS);
    let bundle_dir = dir.path().join("paquete");
    let report = write_bundle(Arc::new(fake_log()), &csv, &bundle_dir).unwrap();

    let las = dir.path().join("vsh.las");
    let las_report = csv_to_las(&report.csv, &las).unwrap();
    assert_eq!(las_report.rows, ROWS);
    assert_eq!(las_report.nulls, 1);

    let text = fs::read_to_string(&las).unwrap();
    let dlis_sha = "d".repeat(64);
    for expected in [
        "~VERSION INFORMATION",
        " VERS. 2.0 : CWLS LOG ASCII STANDARD - VERSION 2.0",
        " WRAP. NO  : ONE LINE PER DEPTH STEP",
        " STRT.m 1000.000000 : FIRST DEPTH",
        " STOP.m 1003.000000 : LAST DEPTH",
        " STEP.m 1.000000 : NOMINAL STEP",
        " NULL. -1.0E30 : NULL VALUE",
        " DIRECTION. ASCENDING : RECORD ORDER",
        " IRREGULAR. NO : STEP CHECK",
        " DEPT.m : EJE",
        " VSH.v/v : VSH",
        " SCHEMA. - visor-dlis-vsh-1 : CSV SCHEMA",
        " GROUP. - SINTETICO-INTEGRACION : DLIS GROUP",
        " PARAMETERS. - grmin=20;grmax=120;recorte_0_1=false : USER PARAMETERS",
        " CSVSCHEMA. - visor-dlis-vsh-1 : SOURCE CSV SCHEMA",
        "~ASCII",
        "1000.000000 0.1000000000",
        "1001.000000 -0.2500000000",
        "1002.000000 0.7000000000",
        "1003.000000 -1.0E30",
    ] {
        assert!(
            text.contains(expected),
            "falta {expected:?} en el LAS:\n{text}"
        );
    }
    assert!(text.contains(&format!(" SHA256. - {dlis_sha} : DLIS SHA-256")));

    let ascii = text.split_once("~ASCII\n").unwrap().1;
    assert_eq!(ascii.lines().count(), ROWS);
}

#[test]
fn el_paquete_rechaza_un_byte_alterado_y_un_manifiesto_alterado() {
    let dir = tempfile::tempdir().unwrap();
    let csv = exportar_vsh_csv(dir.path());
    let bundle_dir = dir.path().join("paquete");
    let report = write_bundle(Arc::new(fake_log()), &csv, &bundle_dir).unwrap();
    assert_eq!(
        verify_bundle(Arc::new(fake_log()), &bundle_dir)
            .unwrap()
            .rows,
        ROWS
    );

    let mut bytes = fs::read(&report.csv).unwrap();
    let marker = b"visor-dlis-vsh-1";
    let position = bytes
        .windows(marker.len())
        .position(|window| window == marker)
        .expect("el CSV del paquete debe declarar su esquema");
    assert_eq!(bytes[position], b'v');
    bytes[position] = b'w';
    fs::write(&report.csv, &bytes).unwrap();
    let error = expect_error(
        verify_bundle(Arc::new(fake_log()), &bundle_dir),
        "un CSV alterado debe ser rechazado",
    );
    assert!(error.contains("SHA-256 del CSV"), "{error}");

    let second = dir.path().join("paquete-2");
    let report = write_bundle(Arc::new(fake_log()), &csv, &second).unwrap();
    let manifest = fs::read_to_string(&report.manifest).unwrap();
    let altered = manifest.replace(&report.sha256_csv, &"0".repeat(64));
    assert_ne!(altered, manifest);
    fs::write(&report.manifest, altered).unwrap();
    let error = expect_error(
        verify_bundle(Arc::new(fake_log()), &second),
        "un manifiesto alterado debe ser rechazado",
    );
    assert!(error.contains("SHA-256 del CSV"), "{error}");
}

#[test]
fn no_se_sobrescriben_directorios_csv_ni_las_existentes() {
    let dir = tempfile::tempdir().unwrap();
    let csv = exportar_vsh_csv(dir.path());

    let occupied = dir.path().join("paquete-ocupado");
    fs::create_dir(&occupied).unwrap();
    let sentinel = occupied.join("nota.txt");
    fs::write(&sentinel, "no tocar\n").unwrap();
    let error = expect_error(
        write_bundle(Arc::new(fake_log()), &csv, &occupied),
        "un directorio no vacío debe rechazarse",
    );
    assert!(error.contains("no está vacío"), "{error}");
    assert_eq!(fs::read_to_string(&sentinel).unwrap(), "no tocar\n");
    assert!(!occupied.join("vsh.csv").exists());
    assert!(!occupied.join(MANIFEST_FILE).exists());
    assert!(!occupied.join(README_FILE).exists());

    let original_csv = fs::read(&csv).unwrap();
    let error = expect_error(
        new_session()
            .vsh_export(vsh_parameters())
            .unwrap()
            .save(&csv),
        "un CSV existente debe conservarse",
    );
    assert!(error.contains("El destino ya existe"), "{error}");
    assert_eq!(fs::read(&csv).unwrap(), original_csv);

    let las = dir.path().join("vsh.las");
    assert_eq!(csv_to_las(&csv, &las).unwrap().rows, ROWS);
    let original_las = fs::read(&las).unwrap();
    let error = expect_error(csv_to_las(&csv, &las), "un LAS existente debe conservarse");
    assert!(error.contains("El destino ya existe"), "{error}");
    assert_eq!(fs::read(&las).unwrap(), original_las);
}

#[test]
fn la_sesion_registra_auditoria_y_qc_sin_ocultar_senales() {
    let mut session = new_session();
    let pair = session.frame().density_neutron_pair().unwrap();
    assert_eq!(pair.density, 1);
    assert_eq!(pair.neutron, 2);

    session.show(0, 0, 2).unwrap();
    let card = session.evidence_card(false);
    let verified = session.verify_card(&card).unwrap();
    assert_eq!(verified.sample.row, 2);
    assert_eq!(verified.sample.value, -5.0);

    let audit = session.audit_csv();
    assert!(audit.starts_with("hora_unix,archivo,sha256,accion,detalle"));
    assert!(audit.contains(",abrir,"));
    assert!(audit.contains(",vista,"));
    assert!(audit.contains(",verificar ficha,aceptada"));
    assert!(audit.contains("integracion.dlis"));
    let entries = session.audit_entries();
    assert_eq!(entries[0].action, "abrir");
    assert!(entries.iter().any(|entry| entry.action == "vista"));
    assert!(
        entries
            .iter()
            .any(|entry| entry.action == "verificar ficha" && entry.detail.starts_with("aceptada"))
    );

    let qc = session.curve_qc().unwrap();
    assert_eq!(qc.rows, ROWS);
    assert_eq!(qc.finite, 3);
    assert_eq!(qc.non_finite, 1);
    assert_eq!(qc.negatives, 1);
    assert_eq!(qc.outside_reference, 1);
    assert_eq!(
        qc.flags
            .iter()
            .filter(|flag| flag.kind == QcKind::NonFinite)
            .count(),
        1
    );
    assert_eq!(
        qc.flags
            .iter()
            .filter(|flag| flag.kind == QcKind::Negative)
            .count(),
        1
    );
    assert!(qc.reference.unwrap().contains("gamma"));
}
