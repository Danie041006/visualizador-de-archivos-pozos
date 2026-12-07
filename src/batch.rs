//! Cotejo por lote de fichas, pasaportes y CSV del mismo DLIS. Un error se
//! registra y no impide revisar las demás entradas.
use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::Arc;

use crate::export::{csv_text, save_new_csv, verify_curve_csv};
use crate::model::{OpenLog, ReadResult};
use crate::verification::{MAX_CARD_BYTES, VerifiedRecord, verify_record};

#[derive(Default)]
pub struct BatchReport {
    pub accepted: usize,
    pub rejected: usize,
}

/// Coteja cada entrada contra el mismo lector y guarda un dictamen por archivo.
pub fn verify_batch(
    log: Arc<dyn OpenLog>,
    report: &Path,
    inputs: &[impl AsRef<Path>],
) -> ReadResult<BatchReport> {
    if inputs.is_empty() {
        return Err("Indica al menos una ficha, pasaporte o CSV de curva.".into());
    }
    save_new_csv(report, |output| write_report(&log, output, inputs))
}

fn write_report(
    log: &Arc<dyn OpenLog>,
    output: impl Write,
    inputs: &[impl AsRef<Path>],
) -> ReadResult<BatchReport> {
    let mut csv = csv::Writer::from_writer(output);
    let mut totals = BatchReport::default();
    csv.write_record(["entrada", "sha256_dlis", "veredicto", "detalle"])
        .map_err(report_error)?;
    for input in inputs {
        let path = input.as_ref();
        let (verdict, detail) = match verify_input(log, path) {
            Ok(detail) => {
                totals.accepted += 1;
                ("aceptada", detail)
            }
            Err(reason) => {
                totals.rejected += 1;
                ("rechazada", reason)
            }
        };
        csv.write_record([
            &csv_text(&path.to_string_lossy()),
            log.catalog().sha256.as_str(),
            verdict,
            &csv_text(&detail),
        ])
        .map_err(report_error)?;
    }
    csv.flush().map_err(report_error)?;
    Ok(totals)
}

fn verify_input(log: &Arc<dyn OpenLog>, path: &Path) -> ReadResult<String> {
    if path
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
    {
        let rows = verify_curve_csv(Arc::clone(log), path)?;
        return Ok(format!("CSV de curva: {rows} filas cotejadas."));
    }
    let text = read_record_file(path)?;
    let (kind, frame, channel, row) = match verify_record(log.as_ref(), &text)? {
        VerifiedRecord::Card(card) => ("Ficha", card.frame, card.channel, card.sample.row),
        VerifiedRecord::DensityPorosity(card) => ("φD", card.frame, card.channel, card.sample.row),
        VerifiedRecord::Vsh(card) => ("Vsh", card.frame, card.channel, card.sample.row),
    };
    let frame = &log.catalog().frames[frame];
    Ok(format!(
        "{kind}: {} / lógico {} · {} · fila {row}.",
        frame.label, frame.logical_file, frame.channels[channel].name,
    ))
}

fn read_record_file(path: &Path) -> ReadResult<String> {
    let error = |error| format!("No se pudo leer la ficha: {error}");
    if !path.metadata().map_err(error)?.is_file() {
        return Err("La entrada no es un archivo regular.".into());
    }
    let mut bytes = Vec::new();
    File::open(path)
        .map_err(error)?
        .take(MAX_CARD_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() > MAX_CARD_BYTES {
        return Err("El registro supera 1 MiB.".into());
    }
    String::from_utf8(bytes).map_err(|_| "El registro no es texto UTF-8.".into())
}

fn report_error(error: impl std::fmt::Display) -> String {
    format!("Informe de cotejo: {error}")
}
