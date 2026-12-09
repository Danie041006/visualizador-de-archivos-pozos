//! Vuelca el catálogo (grupos graficables, curvas y sumas de control) de uno o
//! más DLIS usando el mismo lector del visor:
//! cargo run --release --example dump_catalogo -- <archivo.dlis> [otro.dlis ...]

use std::path::PathBuf;

use visor_dlis::open_dlis;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for arg in std::env::args().skip(1) {
        let path = PathBuf::from(arg);
        let log = open_dlis(&path)?;
        let catalog = log.catalog();
        println!("=== {} ===", path.display());
        println!("nombre         : {}", catalog.name);
        println!("tamaño (bytes) : {}", catalog.bytes);
        println!("lógicos        : {}", catalog.logical_files);
        println!("canales        : {}", catalog.channel_count);
        println!(
            "sumas          : {} de {} no coinciden",
            catalog.checksums.mismatched, catalog.checksums.present
        );
        if !catalog.skipped_frames.is_empty() {
            println!("grupos omitidos: {}", catalog.skipped_frames.len());
            for frame in catalog.skipped_frames.iter().take(20) {
                println!(
                    "  - lógico {} «{}»: {}",
                    frame.logical_file, frame.label, frame.reason
                );
            }
        }
        if catalog.skipped_private_records > 0 {
            println!(
                "registros privados omitidos: {}",
                catalog.skipped_private_records
            );
        }
        println!();
        for (i, frame) in catalog.frames.iter().enumerate() {
            println!(
                "[{}] «{}» lógico {} · {} filas · {:.3}–{:.3} {}",
                i,
                frame.label,
                frame.logical_file,
                frame.row_count,
                frame.min_depth,
                frame.max_depth,
                frame.depth.unit.clone().unwrap_or_default()
            );
            println!("     eje: {}", frame.depth.name);
            for channel in frame.channels.iter() {
                println!(
                    "     - {:<8} {:>10} {:<8} dim {:?} orig {} copia {}",
                    channel.name,
                    channel.unit.clone().unwrap_or_default(),
                    channel.representation,
                    channel.dimension,
                    channel.origin,
                    channel.copy
                );
            }
            for channel in frame.vector_channels.iter() {
                println!(
                    "     - {:<8} {:>10} {:<8} vectorial dim {:?}",
                    channel.name,
                    channel.unit.clone().unwrap_or_default(),
                    channel.representation,
                    channel.dimension
                );
            }
            if frame.unplotted_channels > 0 {
                println!("     - {} canales sin gráfica", frame.unplotted_channels);
            }
        }
        println!();
    }
    Ok(())
}
