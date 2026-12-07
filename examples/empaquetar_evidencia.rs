use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use visor_dlis::{bundle::write_bundle, open_dlis};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(dlis), Some(csv), Some(directory)) = (args.next(), args.next(), args.next()) else {
        eprintln!("Uso: empaquetar_evidencia <original.dlis> <curva.csv> <directorio-nuevo>");
        return ExitCode::FAILURE;
    };
    match open_dlis(Path::new(&dlis))
        .and_then(|log| write_bundle(Arc::from(log), Path::new(&csv), &PathBuf::from(&directory)))
    {
        Ok(report) => {
            println!(
                "Paquete creado: {} filas, {} · {}",
                report.rows,
                report.sha256_csv,
                report.directory.display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
