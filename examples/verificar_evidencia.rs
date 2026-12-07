use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;

use visor_dlis::{bundle::verify_bundle, open_dlis};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(dlis), Some(directory)) = (args.next(), args.next()) else {
        eprintln!("Uso: verificar_evidencia <original.dlis> <directorio-del-paquete>");
        return ExitCode::FAILURE;
    };
    match open_dlis(Path::new(&dlis))
        .and_then(|log| verify_bundle(Arc::from(log), Path::new(&directory)))
    {
        Ok(report) => {
            println!(
                "Paquete verificado: {} filas · SHA-256 del CSV {}",
                report.rows, report.sha256_csv
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
