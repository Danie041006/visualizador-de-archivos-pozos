use std::path::Path;
use std::process::ExitCode;

use visor_dlis::las::csv_to_las;

fn main() -> ExitCode {
    let mut args = std::env::args_os().skip(1);
    let (Some(csv), Some(las)) = (args.next(), args.next()) else {
        eprintln!("Uso: csv_a_las <curva.csv> <salida.las>");
        return ExitCode::FAILURE;
    };
    match csv_to_las(Path::new(&csv), Path::new(&las)) {
        Ok(report) => {
            println!(
                "LAS creado: {} filas, {} nulas · {}",
                report.rows,
                report.nulls,
                Path::new(&las).display()
            );
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
