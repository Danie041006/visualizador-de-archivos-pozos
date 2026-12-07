use std::hint::black_box;
use std::io::{self, BufWriter, Write};
use std::ops::Range;
use std::path::Path;
use std::time::Instant;

use visor_dlis::format::hex_bytes;
use visor_dlis::model::OpenLog;
use visor_dlis::open_dlis;
use visor_dlis::session::Session;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let mode = args
        .next()
        .ok_or("Uso: auditar_corpus censo|cotejo|medir ARCHIVO…")?;
    let first = args.next().ok_or("Indica al menos un DLIS.")?;
    let paths = std::iter::once(first).chain(args);
    let mut output = BufWriter::new(io::stdout().lock());
    match mode.to_str() {
        Some("censo" | "cotejo") => {
            for path in paths {
                audit(Path::new(&path), mode == "cotejo", &mut output)?;
            }
        }
        Some("medir") => {
            for path in paths {
                measure_original(Path::new(&path), &mut output)?;
            }
        }
        _ => return Err("Modo esperado: censo, cotejo o medir.".into()),
    }
    output.flush()?;
    Ok(())
}

fn audit(
    path: &Path,
    details: bool,
    output: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let log = match open_dlis(path) {
        Ok(log) => log,
        Err(error) => {
            writeln!(
                output,
                "ERR\t{}\t{}",
                path.display(),
                error.replace('\t', " ")
            )?;
            return Ok(());
        }
    };
    let elapsed = start.elapsed().as_micros();
    let catalog = log.catalog();
    let rows: usize = catalog.frames.iter().map(|frame| frame.row_count).sum();
    writeln!(
        output,
        "OK\t{}\t{}\t{rows}\t{}\t{elapsed}\t{}\t{}\t{}\t{}",
        path.display(),
        catalog.frames.len(),
        catalog.channel_count,
        catalog.sha256,
        catalog.logical_files,
        catalog.skipped_frames.len(),
        catalog.skipped_private_records,
    )?;
    if details {
        write_samples(log.as_ref(), output)?;
    }
    Ok(())
}

fn write_samples(
    log: &dyn OpenLog,
    output: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    for (frame_id, frame) in log.catalog().frames.iter().enumerate() {
        writeln!(
            output,
            "GRUPO\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            frame.logical_file,
            frame.origin,
            frame.copy,
            frame.name,
            frame.axis.label(),
            frame.row_count,
            frame.channels.len(),
            frame.unplotted_channels,
        )?;
        let last = frame.channels.len() - 1;
        for channel in (0..frame.channels.len()).filter(|&channel| channel == 0 || channel == last)
        {
            let curve = &frame.channels[channel];
            let mut rows = vec![0, frame.row_count / 2, frame.row_count - 1];
            rows.dedup();
            for row in rows {
                let [sample]: [_; 1] = log
                    .read_samples(frame_id, channel, row..row + 1)?
                    .try_into()
                    .map_err(|_| "No se devolvió la muestra solicitada.")?;
                let raw = &sample.evidence;
                writeln!(
                    output,
                    "MUESTRA\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                    curve.name,
                    curve.origin,
                    curve.copy,
                    curve.representation_code,
                    curve.position_in_row,
                    sample.row,
                    sample.frame_number,
                    raw.visible_record_offset,
                    raw.segment_offset,
                    raw.frame_number_offset,
                    frame.depth.representation_code,
                    curve.unit.as_deref().unwrap_or(""),
                    sample.depth,
                    sample.value,
                    hex_bytes(&raw.depth_bytes),
                    intervals(raw.depth_offset, raw.depth_bytes.len(), &raw.depth_parts),
                    hex_bytes(&raw.value_bytes),
                    intervals(raw.value_offset, raw.value_bytes.len(), &raw.value_parts),
                )?;
            }
        }
    }
    Ok(())
}

fn intervals(offset: usize, width: usize, parts: &[Range<usize>]) -> String {
    if parts.is_empty() {
        return format!("{offset}:{}", offset + width);
    }
    parts
        .iter()
        .map(|part| format!("{}:{}", part.start, part.end))
        .collect::<Vec<_>>()
        .join(",")
}

fn measure_original(
    path: &Path,
    output: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let start = Instant::now();
    let log = open_dlis(path)?;
    let opened = start.elapsed().as_micros();
    let mut session = Session::new(log)?;
    let (frame, channels) = session
        .colab_example()
        .ok_or("Indica el DLIS original del semillero.")?;
    session.show_tracks(frame, &channels, 0, 1)?;
    let start = Instant::now();
    for _ in 0..6 {
        for channel in channels {
            session.visit_values(channel, 0..session.frame().row_count, |_, index, value| {
                black_box((index, value));
            })?;
        }
    }
    let values = start.elapsed().as_micros();
    let case = session
        .case_study()
        .ok_or("No se encontró el caso de GR.")?;
    session.show(case.frame, case.channel, case.row)?;
    let start = Instant::now();
    for _ in 0..80 {
        black_box(session.exact_matches()?);
    }
    writeln!(
        output,
        "MEDIR\t{opened}\t{values}\t{}",
        start.elapsed().as_micros()
    )?;
    Ok(())
}
