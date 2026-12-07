use std::path::Path;
use std::process::ExitCode;

use visor_dlis::{export::verify_vsh_csv, open_dlis};

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(dlis), Some(csv), None) = (args.next(), args.next(), args.next()) else {
        eprintln!("Uso: verificar_vsh <original.dlis> <exportación.csv>");
        return ExitCode::FAILURE;
    };
    match open_dlis(Path::new(&dlis)).and_then(|log| verify_vsh_csv(log, Path::new(&csv))) {
        Ok(rows) => {
            println!("{rows} filas: el CSV coincide con el DLIS y el cálculo reproducido.");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
