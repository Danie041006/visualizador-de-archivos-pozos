use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use visor_dlis::batch::verify_batch;
use visor_dlis::export::verify_curve_csv;
use visor_dlis::model::{
    AxisKind, Catalog, ChannelInfo, Checksums, Evidence, FrameInfo, OpenLog, ReadResult, Sample,
};
use visor_dlis::petrophysics::VshParameters;
use visor_dlis::session::Session;
use visor_dlis::verification::{VerifiedRecord, verify_record};

// Copia mínima del lector sintético de tests/sesion_sintetica.rs: una sola
// huella, un canal GR válido para Vsh y otro canal no compatible.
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

fn fake_log() -> FakeLog {
    FakeLog {
        catalog: catalog(),
        nan_row_3: false,
    }
}

fn arc_log() -> Arc<dyn OpenLog> {
    Arc::new(fake_log())
}

fn valid_card() -> String {
    let session = Session::new(Box::new(fake_log())).unwrap();
    session.evidence_card_at(0, 1).unwrap()
}

fn valid_vsh_passport() -> String {
    let session = Session::new(Box::new(fake_log())).unwrap();
    let parameters = VshParameters::new(20.0, 120.0, false).unwrap();
    session.vsh_card_at(0, 1, parameters).unwrap()
}

/// `VerifiedRecord` no implementa `Debug`; `unwrap_err` no está disponible.
fn record_error(result: ReadResult<VerifiedRecord>) -> String {
    result.err().expect("se esperaba un registro rechazado")
}

/// Exporta un CSV Vsh válido con el lector sintético y devuelve su ruta y texto.
fn write_valid_csv(dir: &Path) -> (PathBuf, String) {
    let session = Session::new(Box::new(fake_log())).unwrap();
    let parameters = VshParameters::new(20.0, 120.0, false).unwrap();
    let path = dir.join("vsh-valido.csv");
    assert_eq!(
        session.vsh_export(parameters).unwrap().save(&path).unwrap(),
        3
    );
    let content = std::fs::read_to_string(&path).unwrap();
    (path, content)
}

// ---------------------------------------------------------------------------
// verify_record: texto no confiable
// ---------------------------------------------------------------------------

#[test]
fn verify_record_rechaza_titulo_incorrecto_y_texto_vacio() {
    let log = fake_log();
    let card = valid_card();
    assert!(is_card(&verify_record(&log, &card).unwrap()));

    for text in [
        String::new(),
        "   \n\t\n".to_string(),
        card.replacen(
            "Ficha de evidencia · Visor DLIS",
            "Ficha de evidencia · Otro visor",
            1,
        ),
        card.replacen("Ficha de evidencia · Visor DLIS", "", 1),
    ] {
        let error = record_error(verify_record(&log, &text));
        assert!(
            error.contains("El texto debe empezar con el título"),
            "{error}"
        );
    }
}

#[test]
fn verify_record_rechaza_cada_campo_faltante() {
    let log = fake_log();
    let card = valid_card();
    for label in [
        "SHA-256",
        "Grupo",
        "Archivo lógico",
        "Curva",
        "Representación",
        "Fila",
        "Valor",
        "Regla de vista",
        "Registro visible",
        "Sumas de control RP66",
        "Inspección REA",
        "Observación local",
    ] {
        let prefix = format!("{label}:");
        let broken = card
            .lines()
            .filter(|line| !line.starts_with(&prefix))
            .collect::<Vec<_>>()
            .join("\n");
        let error = record_error(verify_record(&log, &broken));
        assert!(
            error.contains(&format!("«{label}»")),
            "campo {label}: {error}"
        );
    }

    let without_axis = card
        .lines()
        .filter(|line| !line.starts_with("Profundidad:") && !line.starts_with("Tiempo:"))
        .collect::<Vec<_>>()
        .join("\n");
    let error = record_error(verify_record(&log, &without_axis));
    assert!(error.contains("«Profundidad»"), "{error}");
}

#[test]
fn verify_record_rechaza_versiones_desconocidas() {
    let log = fake_log();
    let card = valid_card().replacen("Versión: 1", "Versión: 999", 1);
    let error = record_error(verify_record(&log, &card));
    assert_eq!(error, "La versión 999 del registro no está soportada.");

    let passport = valid_vsh_passport().replacen("Versión: 1", "Versión: 2", 1);
    let error = record_error(verify_record(&log, &passport));
    assert_eq!(error, "La versión 2 del registro no está soportada.");
}

#[test]
fn verify_record_rechaza_texto_extra_y_mapas_incompletos() {
    let log = fake_log();
    let card = valid_card();
    for extra in [
        "\ntexto extra",
        "\n\nMapa de bytes de la fila\n> fila inventada",
    ] {
        let error = record_error(verify_record(&log, &format!("{card}{extra}")));
        assert!(
            error.contains("texto extra") || error.contains("mapa"),
            "{error}"
        );
    }

    let passport = format!("{}\n\ntexto extra", valid_vsh_passport());
    let error = record_error(verify_record(&log, &passport));
    assert!(error.contains("texto extra"), "{error}");
}

// ---------------------------------------------------------------------------
// verify_curve_csv: CSV no confiable
// ---------------------------------------------------------------------------

#[test]
fn verify_curve_csv_rechaza_archivo_inexistente_y_directorio() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();

    let missing = dir.path().join("no-existe.csv");
    let error = verify_curve_csv(Arc::clone(&log), &missing).unwrap_err();
    assert!(error.starts_with("CSV:"), "{error}");

    let error = verify_curve_csv(Arc::clone(&log), dir.path()).unwrap_err();
    assert_eq!(error, "Selecciona un archivo CSV regular.");
}

#[test]
fn verify_curve_csv_rechaza_vacio_y_cabecera_alterada() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();

    let empty = dir.path().join("vacio.csv");
    std::fs::write(&empty, "").unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &empty).unwrap_err();
    assert_eq!(error, "El CSV no contiene muestras.");

    let (valid, content) = write_valid_csv(dir.path());
    let header = content.split("\r\n").next().unwrap();
    let header_only = dir.path().join("solo-cabecera.csv");
    std::fs::write(&header_only, format!("{header}\r\n")).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &header_only).unwrap_err();
    assert_eq!(error, "El CSV no contiene muestras.");

    let altered = dir.path().join("cabecera-alterada.csv");
    let altered_content = content.replacen("vsh_resultado_v_v", "vsh_resultado_v_x", 1);
    assert_ne!(altered_content, content);
    std::fs::write(&altered, altered_content).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &altered).unwrap_err();
    assert_eq!(
        error,
        "Las columnas no corresponden al esquema declarado en el CSV."
    );

    // El mismo archivo intacto sigue siendo aceptado.
    assert_eq!(verify_curve_csv(log, &valid).unwrap(), 3);
}

#[test]
fn verify_curve_csv_rechaza_esquema_desconocido_o_de_otro_tipo() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();
    let (_, content) = write_valid_csv(dir.path());

    let unknown = dir.path().join("esquema-desconocido.csv");
    let unknown_content = content.replacen("visor-dlis-vsh-1", "visor-dlis-vsh-9", 1);
    assert_ne!(unknown_content, content);
    std::fs::write(&unknown, unknown_content).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &unknown).unwrap_err();
    assert_eq!(
        error,
        "El esquema del CSV no es compatible con esta versión del visor."
    );

    let wrong_kind = dir.path().join("esquema-phi-d.csv");
    let wrong_kind_content = content.replacen("visor-dlis-vsh-1", "visor-dlis-phi-d-1", 1);
    std::fs::write(&wrong_kind, wrong_kind_content).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &wrong_kind).unwrap_err();
    assert_eq!(
        error,
        "Las columnas no corresponden al esquema declarado en el CSV."
    );
}

#[test]
fn verify_curve_csv_rechaza_truncado_y_salto_de_linea_extra() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();
    let (_, content) = write_valid_csv(dir.path());

    let mut truncated_bytes = content.clone().into_bytes();
    truncated_bytes.truncate(truncated_bytes.len() - 7);
    let truncated = dir.path().join("truncado.csv");
    std::fs::write(&truncated, truncated_bytes).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &truncated).unwrap_err();
    assert!(error.contains("El CSV está incompleto."), "{error}");

    let extra_line = dir.path().join("salto-extra.csv");
    std::fs::write(&extra_line, format!("{content}\r\n")).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &extra_line).unwrap_err();
    assert_eq!(
        error,
        "El CSV contiene datos adicionales después de la última fila."
    );
}

#[test]
fn verify_curve_csv_detecta_un_solo_byte_alterado() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();
    let (valid, content) = write_valid_csv(dir.path());
    assert_eq!(verify_curve_csv(Arc::clone(&log), &valid).unwrap(), 3);

    let changed = content.replacen("41 F0 00 00", "41 F0 00 01", 1);
    assert_ne!(changed, content);
    let altered = dir.path().join("byte-alterado.csv");
    std::fs::write(&altered, changed).unwrap();
    let error = verify_curve_csv(Arc::clone(&log), &altered).unwrap_err();
    assert!(
        error.contains("El CSV difiere del cálculo y la evidencia del DLIS en el byte"),
        "{error}"
    );
}

// ---------------------------------------------------------------------------
// verify_batch: lote no confiable
// ---------------------------------------------------------------------------

#[test]
fn verify_batch_rechaza_una_lista_vacia_sin_crear_informe() {
    let dir = tempfile::tempdir().unwrap();
    let log = arc_log();
    let report = dir.path().join("informe.csv");
    let inputs: [PathBuf; 0] = [];
    let error = verify_batch(Arc::clone(&log), &report, &inputs)
        .err()
        .expect("se esperaba un lote rechazado");
    assert_eq!(
        error,
        "Indica al menos una ficha, pasaporte o CSV de curva."
    );
    assert!(!report.exists());
}

#[test]
fn verify_batch_no_sobrescribe_un_informe_existente() {
    let dir = tempfile::tempdir().unwrap();
    let (valid, _) = write_valid_csv(dir.path());
    let log = arc_log();
    let report = dir.path().join("informe.csv");
    std::fs::write(&report, "contenido previo\n").unwrap();

    let inputs = [valid];
    let error = verify_batch(Arc::clone(&log), &report, &inputs)
        .err()
        .expect("se esperaba un informe ya existente");
    assert!(error.contains("El destino ya existe"), "{error}");
    assert_eq!(
        std::fs::read_to_string(&report).unwrap(),
        "contenido previo\n"
    );
}

#[test]
fn verify_batch_mezcla_una_entrada_valida_con_una_invalida() {
    let dir = tempfile::tempdir().unwrap();
    let (valid, _) = write_valid_csv(dir.path());
    let invalid = dir.path().join("version-desconocida.txt");
    let invalid_text = valid_vsh_passport().replacen("Versión: 1", "Versión: 999", 1);
    std::fs::write(&invalid, invalid_text).unwrap();

    let log = arc_log();
    let report = dir.path().join("informe.csv");
    let inputs = [invalid, valid];
    let totals = verify_batch(Arc::clone(&log), &report, &inputs).unwrap();
    assert_eq!((totals.accepted, totals.rejected), (1, 1));

    let report_text = std::fs::read_to_string(&report).unwrap();
    assert!(report_text.contains("CSV de curva: 3 filas cotejadas."));
    assert!(report_text.contains("La versión 999 del registro no está soportada."));
    assert!(report_text.contains("aceptada"));
    assert!(report_text.contains("rechazada"));

    let mut reader = csv::Reader::from_path(&report).unwrap();
    let rows = reader.records().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 2);

    // Un informe ya publicado no se puede reutilizar como destino.
    assert!(verify_batch(log, &report, &inputs).is_err());
    assert_eq!(report_text, std::fs::read_to_string(&report).unwrap());
}

fn is_card(record: &VerifiedRecord) -> bool {
    matches!(record, VerifiedRecord::Card(_))
}
