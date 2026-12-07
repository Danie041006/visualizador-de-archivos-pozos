use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use visor_dlis::{batch::verify_batch, open_dlis};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(dlis), Some(report)) = (args.next(), args.next()) else {
        eprintln!("Uso: verificar_lote <original.dlis> <informe.csv> <entrada.txt|curva.csv>…");
        return ExitCode::FAILURE;
    };
    let inputs: Vec<_> = args.map(PathBuf::from).collect();
    match open_dlis(Path::new(&dlis))
        .and_then(|log| verify_batch(Arc::from(log), Path::new(&report), &inputs))
    {
        Ok(totals) => {
            println!(
                "{} aceptadas, {} rechazadas. Informe: {}",
                totals.accepted,
                totals.rejected,
                Path::new(&report).display(),
            );
            if totals.rejected == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
