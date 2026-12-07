//! Paquete de evidencia: CSV + manifiesto + LEEME, verificables por un tercero.
//! No crea archivos ocultos ni sobrescribe un directorio existente.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};

use crate::export::verify_curve_csv;
use crate::model::{OpenLog, ReadResult};

pub const BUNDLE_SCHEMA: &str = "visor-dlis-evidencia-1";
pub const MANIFEST_FILE: &str = "manifiesto.csv";
pub const README_FILE: &str = "LEEME.txt";

const MANIFEST_COLUMNS: [&str; 12] = [
    "esquema",
    "sha256_dlis",
    "sha256_csv",
    "archivo_csv",
    "filas",
    "esquema_csv",
    "grupo",
    "archivo_logico",
    "curva",
    "formula",
    "parametros",
    "version_visor",
];
const PARAMETER_COLUMNS: [&str; 5] = [
    "grmin",
    "grmax",
    "recorte_0_1",
    "rho_matriz_g_cm3",
    "rho_fluido_g_cm3",
];

pub struct BundleReport {
    pub directory: PathBuf,
    pub csv: PathBuf,
    pub manifest: PathBuf,
    pub readme: PathBuf,
    pub rows: usize,
    pub sha256_csv: String,
}

pub struct BundleVerification {
    pub rows: usize,
    pub sha256_csv: String,
}

struct CsvMetadata {
    schema: String,
    sha256_dlis: String,
    group: String,
    logical: String,
    curve: String,
    formula: String,
    parameters: String,
}

/// Copia un CSV ya verificado a un directorio nuevo o vacío y escribe su manifiesto.
pub fn write_bundle(
    log: Arc<dyn OpenLog>,
    csv: &Path,
    directory: &Path,
) -> ReadResult<BundleReport> {
    let created = if directory.exists() {
        if !directory.is_dir() {
            return Err("El destino del paquete debe ser un directorio.".into());
        }
        if fs::read_dir(directory)
            .map_err(|error| format!("No se pudo leer el destino: {error}"))?
            .next()
            .is_some()
        {
            return Err(format!(
                "El paquete ya existe y no está vacío: {}. Elige otro directorio.",
                directory.display()
            ));
        }
        false
    } else {
        fs::create_dir(directory)
            .map_err(|error| format!("No se pudo crear el paquete: {error}"))?;
        true
    };
    let name = csv
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or("El CSV necesita un nombre de archivo válido.")?;
    if name == MANIFEST_FILE || name == README_FILE {
        return Err("El CSV no puede llamarse como un archivo del paquete.".into());
    }
    let parent = directory
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return Err(format!(
            "El directorio padre no existe: {}.",
            parent.display()
        ));
    }
    let rows = verify_curve_csv(Arc::clone(&log), csv)?;
    let metadata = CsvMetadata::read(csv)?;
    let result = write_bundle_files(log, csv, directory, name, rows, &metadata);
    if result.is_err() && created {
        let _ = fs::remove_dir_all(directory);
    }
    result
}

fn write_bundle_files(
    log: Arc<dyn OpenLog>,
    csv: &Path,
    directory: &Path,
    name: &str,
    rows: usize,
    metadata: &CsvMetadata,
) -> ReadResult<BundleReport> {
    let csv_destination = directory.join(name);
    fs::copy(csv, &csv_destination)
        .map_err(|error| format!("No se pudo copiar el CSV al paquete: {error}"))?;
    let sha256_csv = sha256_file(&csv_destination)?;
    let manifest = directory.join(MANIFEST_FILE);
    write_manifest(&manifest, metadata, name, rows, &sha256_csv)?;
    let readme = directory.join(README_FILE);
    let original = log.catalog().name.as_str();
    fs::write(
        &readme,
        format!(
            "\
Paquete de evidencia · Visor DLIS
Versión: 1
Archivo original: {original}
SHA-256 original: {dlis}
CSV: {name}
SHA-256 del CSV: {csv_sha}
Filas: {rows}
Esquema del CSV: {schema}

Contenido:
- {name}: la curva completa, con sus valores, unidades, bytes, offsets y metadatos.
- {MANIFEST_FILE}: identidad, hashes y parámetros del cálculo.
- {README_FILE}: este archivo.

Cómo verificar:
  cargo run --release --locked --no-default-features --example verificar_evidencia -- <original.dlis> <este directorio>

Qué prueba:
- que el CSV se reproduce desde el DLIS original;
- que el SHA-256 del DLIS y del CSV coinciden con el manifiesto;
- que el número de filas es el declarado.

Qué no prueba:
- autoría, calidad del registro ni interpretación geológica;
- que el CSV siga siendo válido si se vuelve a guardar con otra herramienta.
",
            dlis = metadata.sha256_dlis,
            csv_sha = sha256_csv,
            schema = metadata.schema,
        ),
    )
    .map_err(|error| format!("No se pudo escribir el LEEME: {error}"))?;
    Ok(BundleReport {
        directory: directory.to_path_buf(),
        csv: csv_destination,
        manifest,
        readme,
        rows,
        sha256_csv,
    })
}

fn write_manifest(
    path: &Path,
    metadata: &CsvMetadata,
    csv_name: &str,
    rows: usize,
    sha256_csv: &str,
) -> ReadResult<()> {
    let mut writer = csv::Writer::from_writer(
        File::create(path).map_err(|error| format!("No se pudo crear el manifiesto: {error}"))?,
    );
    writer
        .write_record(MANIFEST_COLUMNS)
        .map_err(bundle_error)?;
    writer
        .write_record([
            BUNDLE_SCHEMA,
            metadata.sha256_dlis.as_str(),
            sha256_csv,
            csv_name,
            &rows.to_string(),
            metadata.schema.as_str(),
            metadata.group.as_str(),
            metadata.logical.as_str(),
            metadata.curve.as_str(),
            metadata.formula.as_str(),
            metadata.parameters.as_str(),
            env!("CARGO_PKG_VERSION"),
        ])
        .map_err(bundle_error)?;
    writer.flush().map_err(bundle_error)
}

/// Comprueba el manifiesto, el hash del CSV y reproduce el CSV desde el DLIS.
pub fn verify_bundle(log: Arc<dyn OpenLog>, directory: &Path) -> ReadResult<BundleVerification> {
    if !directory.is_dir() {
        return Err("Selecciona un directorio de evidencia.".into());
    }
    let manifest = directory.join(MANIFEST_FILE);
    let mut reader = csv::Reader::from_path(&manifest).map_err(bundle_error)?;
    if !reader
        .headers()
        .map_err(bundle_error)?
        .iter()
        .eq(MANIFEST_COLUMNS)
    {
        return Err("Las columnas del manifiesto no son compatibles.".into());
    }
    let mut records = reader.records();
    let record = records
        .next()
        .ok_or("El manifiesto no contiene datos.")?
        .map_err(bundle_error)?;
    if records.next().is_some() {
        return Err("El manifiesto contiene más de una fila.".into());
    }
    let field = |name: &str| {
        let index = MANIFEST_COLUMNS
            .iter()
            .position(|column| *column == name)
            .ok_or_else(|| format!("Falta la columna {name} en el manifiesto."))?;
        record
            .get(index)
            .ok_or_else(|| format!("Falta el valor {name} en el manifiesto."))
    };
    if field("esquema")? != BUNDLE_SCHEMA {
        return Err("El esquema del paquete no es compatible.".into());
    }
    if field("sha256_dlis")? != log.catalog().sha256 {
        return Err("El SHA-256 del DLIS no coincide con el manifiesto.".into());
    }
    let csv_name = safe_file_name(field("archivo_csv")?)?;
    let csv_path = directory.join(csv_name);
    let sha256_csv = sha256_file(&csv_path)?;
    if field("sha256_csv")? != sha256_csv {
        return Err("El SHA-256 del CSV no coincide con el manifiesto.".into());
    }
    let rows = verify_curve_csv(Arc::clone(&log), &csv_path)?;
    if field("filas")? != rows.to_string() {
        return Err("El número de filas no coincide con el manifiesto.".into());
    }
    let metadata = CsvMetadata::read(&csv_path)?;
    if field("esquema_csv")? != metadata.schema
        || field("grupo")? != metadata.group
        || field("archivo_logico")? != metadata.logical
        || field("curva")? != metadata.curve
        || field("formula")? != metadata.formula
        || field("parametros")? != metadata.parameters
    {
        return Err("El manifiesto no coincide con los metadatos del CSV.".into());
    }
    Ok(BundleVerification { rows, sha256_csv })
}

impl CsvMetadata {
    fn read(path: &Path) -> ReadResult<Self> {
        let mut reader = csv::Reader::from_path(path).map_err(bundle_error)?;
        let headers = reader.headers().map_err(bundle_error)?.clone();
        let record = reader
            .records()
            .next()
            .ok_or("El CSV no contiene muestras.")?
            .map_err(bundle_error)?;
        let field = |name: &str| {
            headers
                .iter()
                .position(|column| column == name)
                .and_then(|index| record.get(index))
                .unwrap_or("")
                .to_owned()
        };
        let parameters = PARAMETER_COLUMNS
            .iter()
            .filter_map(|name| {
                let value = field(name);
                (!value.is_empty()).then(|| format!("{name}={value}"))
            })
            .collect::<Vec<_>>()
            .join(";");
        Ok(Self {
            schema: field("esquema"),
            sha256_dlis: field("sha256_dlis"),
            group: field("grupo"),
            logical: field("archivo_logico"),
            curve: field("curva"),
            formula: field("formula"),
            parameters,
        })
    }
}

fn safe_file_name(name: &str) -> ReadResult<&str> {
    if name.is_empty()
        || name == MANIFEST_FILE
        || name == README_FILE
        || name.contains('/')
        || name.contains('\\')
        || name == "."
        || name == ".."
    {
        return Err("El nombre del CSV del paquete no es válido.".into());
    }
    Ok(name)
}

fn sha256_file(path: &Path) -> ReadResult<String> {
    let mut file =
        File::open(path).map_err(|error| format!("No se pudo leer {}: {error}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buffer = [0; 8192];
    loop {
        let read = file.read(&mut buffer).map_err(bundle_error)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn bundle_error(error: impl std::fmt::Display) -> String {
    format!("Evidencia: {error}")
}
