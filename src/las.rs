//! Exporta un CSV del visor a LAS 2.0 para handoff a otras herramientas.
//! No reemplaza el CSV de evidencia: el LAS pierde los offsets por fila.

use std::fs::File;
use std::io::Write;
use std::path::Path;

use crate::model::ReadResult;

const NULL_VALUE: &str = "-1.0E30";

pub struct LasReport {
    pub rows: usize,
    pub nulls: usize,
}

/// Convierte un CSV de curva en un LAS 2.0 con cabecera de procedencia.
pub fn csv_to_las(csv_path: &Path, las_path: &Path) -> ReadResult<LasReport> {
    if !las_path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("las"))
    {
        return Err("El archivo de salida debe terminar en .las.".into());
    }
    let mut reader = csv::Reader::from_path(csv_path).map_err(las_error)?;
    let headers = reader.headers().map_err(las_error)?.clone();
    let mut records = reader.records();
    let first = records
        .next()
        .ok_or("El CSV no contiene muestras.")?
        .map_err(las_error)?;
    let schema = field(&headers, &first, "esquema").ok_or("Falta la columna esquema en el CSV.")?;
    let depth_index = index(&headers, "valor_eje")?;
    let value_name = match schema {
        "visor-dlis-vsh-1" => ("VSH", "vsh_resultado_v_v", "v/v"),
        "visor-dlis-phi-d-1" => ("PHID", "phi_d_v_v", "v/v"),
        "visor-dlis-lectura-1" => ("VALOR", "lectura", "unidad_curva"),
        _ => {
            return Err(format!(
                "El esquema «{schema}» no se puede convertir a LAS."
            ));
        }
    };
    let value_index = index(&headers, value_name.1)?;
    let unit = field(&headers, &first, value_name.2).unwrap_or_default();
    let depth_unit = field(&headers, &first, "unidad_eje").unwrap_or_default();
    let mut rows = Vec::new();
    let mut nulls = 0;
    let first_for_rows = first.clone();
    for record in std::iter::once(Ok(first_for_rows)).chain(records) {
        let record = record.map_err(las_error)?;
        let depth = record
            .get(depth_index)
            .unwrap_or_default()
            .parse::<f64>()
            .map_err(|_| "El eje del CSV no es un número.".to_owned())?;
        if !depth.is_finite() {
            return Err("El eje del CSV no es finito.".into());
        }
        let value = match record.get(value_index).unwrap_or_default() {
            "" => {
                nulls += 1;
                None
            }
            text => match text.parse::<f64>() {
                Ok(value) if value.is_finite() => Some(value),
                _ => {
                    nulls += 1;
                    None
                }
            },
        };
        rows.push((depth, value));
    }
    if rows.is_empty() {
        return Err("El CSV no contiene filas.".into());
    }
    let start = rows[0].0;
    let stop = rows[rows.len() - 1].0;
    let step = if rows.len() > 1 {
        (rows[1].0 - rows[0].0).abs()
    } else {
        0.0
    };
    let irregular = rows
        .windows(2)
        .any(|pair| ((pair[1].0 - pair[0].0).abs() - step).abs() > 1e-6);
    let direction = if stop < start {
        "DESCENDING"
    } else {
        "ASCENDING"
    };
    let parent = las_path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut temporary = tempfile::NamedTempFile::new_in(parent)
        .map_err(|error| format!("No se pudo crear el LAS temporal: {error}"))?;
    let clean = |name: &str| {
        ascii_text(
            &field(&headers, &first, name)
                .unwrap_or_default()
                .replace(['\r', '\n'], " "),
        )
    };
    let parameters = [
        "grmin",
        "grmax",
        "recorte_0_1",
        "rho_matriz_g_cm3",
        "rho_fluido_g_cm3",
    ]
    .iter()
    .filter_map(|name| {
        let value = clean(name);
        (!value.is_empty()).then(|| format!("{name}={value}"))
    })
    .collect::<Vec<_>>()
    .join(";");
    let header = LasHeader {
        schema: schema.into(),
        value_name: value_name.0,
        value_unit: if unit.is_empty() {
            "v/v".into()
        } else {
            ascii_text(unit)
        },
        depth_unit: if depth_unit.is_empty() {
            "M".into()
        } else {
            ascii_text(depth_unit)
        },
        start,
        stop,
        step,
        irregular,
        direction,
        sha256: clean("sha256_dlis"),
        group: clean("grupo"),
        channel: clean("curva"),
        source: clean("source_declarado"),
        formula: clean("formula"),
        parameters,
        csv_schema: clean("esquema"),
    };
    write_las(temporary.as_file_mut(), &header, &rows)?;
    temporary
        .as_file()
        .sync_all()
        .map_err(|error| format!("No se pudo sincronizar el LAS: {error}"))?;
    temporary.persist_noclobber(las_path).map_err(|error| {
        if error.error.kind() == std::io::ErrorKind::AlreadyExists {
            "El destino ya existe. Elige otro nombre para el LAS.".into()
        } else {
            format!("No se pudo guardar {}: {}", las_path.display(), error.error)
        }
    })?;
    Ok(LasReport {
        rows: rows.len(),
        nulls,
    })
}

struct LasHeader {
    schema: String,
    value_name: &'static str,
    value_unit: String,
    depth_unit: String,
    start: f64,
    stop: f64,
    step: f64,
    irregular: bool,
    direction: &'static str,
    sha256: String,
    group: String,
    channel: String,
    source: String,
    formula: String,
    parameters: String,
    csv_schema: String,
}

fn write_las(
    destination: &mut File,
    header: &LasHeader,
    rows: &[(f64, Option<f64>)],
) -> ReadResult<()> {
    writeln!(destination, "~VERSION INFORMATION").map_err(las_error)?;
    writeln!(
        destination,
        " VERS. 2.0 : CWLS LOG ASCII STANDARD - VERSION 2.0"
    )
    .map_err(las_error)?;
    writeln!(destination, " WRAP. NO  : ONE LINE PER DEPTH STEP").map_err(las_error)?;
    writeln!(destination, "~WELL INFORMATION").map_err(las_error)?;
    writeln!(destination, "#MNEM.UNIT DATA DESCRIPTION").map_err(las_error)?;
    writeln!(
        destination,
        " STRT.{} {:.6} : FIRST DEPTH",
        header.depth_unit, header.start
    )
    .map_err(las_error)?;
    writeln!(
        destination,
        " STOP.{} {:.6} : LAST DEPTH",
        header.depth_unit, header.stop
    )
    .map_err(las_error)?;
    writeln!(
        destination,
        " STEP.{} {:.6} : NOMINAL STEP",
        header.depth_unit, header.step
    )
    .map_err(las_error)?;
    writeln!(destination, " NULL. {NULL_VALUE} : NULL VALUE").map_err(las_error)?;
    writeln!(
        destination,
        " DIRECTION. {} : RECORD ORDER",
        header.direction
    )
    .map_err(las_error)?;
    writeln!(
        destination,
        " IRREGULAR. {} : STEP CHECK",
        if header.irregular { "YES" } else { "NO" }
    )
    .map_err(las_error)?;
    writeln!(destination, "~CURVE INFORMATION").map_err(las_error)?;
    writeln!(destination, "#MNEM.UNIT API CODE DESCRIPTION").map_err(las_error)?;
    writeln!(destination, " DEPT.{} : EJE", header.depth_unit).map_err(las_error)?;
    writeln!(
        destination,
        " {}.{} : {}",
        header.value_name, header.value_unit, header.value_name
    )
    .map_err(las_error)?;
    writeln!(destination, "~PARAMETER INFORMATION").map_err(las_error)?;
    writeln!(destination, "#MNEM.UNIT VALUE DESCRIPTION").map_err(las_error)?;
    writeln!(destination, " SHA256. - {} : DLIS SHA-256", header.sha256).map_err(las_error)?;
    writeln!(destination, " SCHEMA. - {} : CSV SCHEMA", header.schema).map_err(las_error)?;
    writeln!(destination, " GROUP. - {} : DLIS GROUP", header.group).map_err(las_error)?;
    writeln!(destination, " CHANNEL. - {} : DLIS CHANNEL", header.channel).map_err(las_error)?;
    writeln!(
        destination,
        " SOURCE. - {} : DECLARED SOURCE",
        header.source
    )
    .map_err(las_error)?;
    writeln!(destination, " FORMULA. - {} : CALCULATION", header.formula).map_err(las_error)?;
    writeln!(
        destination,
        " PARAMETERS. - {} : USER PARAMETERS",
        header.parameters
    )
    .map_err(las_error)?;
    writeln!(
        destination,
        " CSVSCHEMA. - {} : SOURCE CSV SCHEMA",
        header.csv_schema
    )
    .map_err(las_error)?;
    writeln!(destination, "~ASCII").map_err(las_error)?;
    for (depth, value) in rows {
        match value {
            Some(value) => writeln!(destination, "{depth:.6} {value:.10}").map_err(las_error)?,
            None => writeln!(destination, "{depth:.6} {NULL_VALUE}").map_err(las_error)?,
        }
    }
    Ok(())
}

fn ascii_text(text: &str) -> String {
    text.replace('φ', "phi")
        .replace('ρ', "rho")
        .replace(['−', '–', '—'], "-")
        .replace('·', "|")
        .replace('³', "3")
        .chars()
        .map(|character| match character {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'ñ' => 'n',
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' => 'U',
            'Ñ' => 'N',
            character if character.is_ascii() => character,
            _ => '?',
        })
        .collect()
}

fn field<'a>(
    headers: &csv::StringRecord,
    record: &'a csv::StringRecord,
    name: &str,
) -> Option<&'a str> {
    headers
        .iter()
        .position(|column| column == name)
        .and_then(|index| record.get(index))
}

fn index(headers: &csv::StringRecord, name: &str) -> ReadResult<usize> {
    headers
        .iter()
        .position(|column| column == name)
        .ok_or_else(|| format!("Falta la columna {name} en el CSV."))
}

fn las_error(error: impl std::fmt::Display) -> String {
    format!("LAS: {error}")
}
