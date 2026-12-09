//! Lector DLIS v1/RP66. Convierte los registros y objetos del archivo en un
//! `Catalog` estable y responde lecturas por rango sin volver a recorrer el
//! archivo completo. Conserva offsets físicos, sumas de control y diagnósticos.
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::fs::File;
use std::io::Read;
use std::num::NonZeroU32;
use std::ops::Range;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::model::{
    AxisKind, Catalog, ChannelInfo, CurveLocation, DeclaredSource, Evidence, FrameInfo, OpenLog,
    ReadResult as Result, RowBytes, Sample, SkippedFrame,
};
use crate::rp66::{
    Cursor, FieldValue, Object, ObjectName, Records, Value, at, fixed_width, objects,
};

#[cfg(test)]
mod tests;

const MAX_FILE_BYTES_64: u64 = 512 * 1024 * 1024;
const MAX_FILE_BYTES_32: u64 = 128 * 1024 * 1024;

const fn max_file_bytes(pointer_width: usize) -> u64 {
    if pointer_width == 32 {
        MAX_FILE_BYTES_32
    } else {
        MAX_FILE_BYTES_64
    }
}

const MAX_FILE_BYTES: u64 = max_file_bytes(std::mem::size_of::<usize>() * 8);
const MAX_INDEXED_ROWS: usize = 8_000_000;
type Name = ObjectName<Vec<u8>>;

const fn max_file_mib() -> u64 {
    MAX_FILE_BYTES / (1024 * 1024)
}

fn file_limit_note() -> &'static str {
    if cfg!(target_pointer_width = "32") {
        "La compilación de 32 bits está limitada a 128 MiB; usa la versión de 64 bits para archivos mayores. "
    } else {
        ""
    }
}

pub fn open_dlis(path: &Path) -> Result<Box<dyn OpenLog>> {
    let name = path.file_name().ok_or_else(|| {
        format!(
            "La ruta {} no termina en un nombre de archivo. Selecciona un archivo DLIS.",
            path.display()
        )
    })?;
    let error = |issue| format!("No se pudo leer {}: {issue}", path.display());
    let metadata = path.metadata().map_err(error)?;
    if !metadata.is_file() {
        return Err(format!(
            "{} no es un archivo regular. Selecciona un archivo DLIS.",
            path.display()
        ));
    }
    if metadata.len() > MAX_FILE_BYTES {
        return Err(format!(
            "{} mide {:.1} MiB y el visor admite hasta {} MiB. {}Divide el registro o usa una copia más pequeña.",
            path.display(),
            metadata.len() as f64 / (1024.0 * 1024.0),
            max_file_mib(),
            file_limit_note()
        ));
    }
    let file = File::open(path).map_err(error)?;
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(metadata.len() as usize + 1)
        .map_err(|_| "No hay memoria disponible para abrir el DLIS.".to_string())?;
    file.take(MAX_FILE_BYTES + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() as u64 > MAX_FILE_BYTES {
        return Err(format!(
            "{} supera los {} MiB que admite el visor. {}Divide el registro o usa una copia más pequeña.",
            path.display(),
            max_file_mib(),
            file_limit_note()
        ));
    }
    Ok(Box::new(DlisFile::parse(
        label_text(name.to_string_lossy().as_bytes()),
        bytes,
    )?))
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Numeric {
    Fsingl = 2,
    Fdoubl = 7,
    Sshort = 12,
    Snorm = 13,
    Slong = 14,
    Ushort = 15,
    Unorm = 16,
    Ulong = 17,
}

impl Numeric {
    fn from_code(code: u8) -> Option<Self> {
        Some(match code {
            2 => Self::Fsingl,
            7 => Self::Fdoubl,
            12 => Self::Sshort,
            13 => Self::Snorm,
            14 => Self::Slong,
            15 => Self::Ushort,
            16 => Self::Unorm,
            17 => Self::Ulong,
            _ => return None,
        })
    }

    fn width(self) -> usize {
        fixed_width(self as u8).unwrap()
    }

    fn name(self) -> &'static str {
        match self {
            Self::Fsingl => "FSINGL",
            Self::Fdoubl => "FDOUBL",
            Self::Sshort => "SSHORT",
            Self::Snorm => "SNORM",
            Self::Slong => "SLONG",
            Self::Ushort => "USHORT",
            Self::Unorm => "UNORM",
            Self::Ulong => "ULONG",
        }
    }

    fn read(self, bytes: &[u8]) -> f64 {
        match self {
            Self::Fsingl => f64::from(f32::from_be_bytes(bytes.try_into().unwrap())),
            Self::Fdoubl => f64::from_be_bytes(bytes.try_into().unwrap()),
            Self::Sshort => f64::from(i8::from_be_bytes([bytes[0]])),
            Self::Snorm => f64::from(i16::from_be_bytes(bytes.try_into().unwrap())),
            Self::Slong => f64::from(i32::from_be_bytes(bytes.try_into().unwrap())),
            Self::Ushort => f64::from(bytes[0]),
            Self::Unorm => f64::from(u16::from_be_bytes(bytes.try_into().unwrap())),
            Self::Ulong => f64::from(u32::from_be_bytes(bytes.try_into().unwrap())),
        }
    }
}

struct Channel {
    start: usize,
    description: Option<String>,
    unit: Option<String>,
    unit_offset: Option<usize>,
    source: Option<DeclaredSource>,
    representation: Option<(u8, usize)>,
    dimension: Vec<usize>,
    elements: Option<usize>,
    scalar: bool,
}

impl Channel {
    fn from_object(object: &Object<'_>) -> Self {
        let representation = match object.attribute("REPRESENTATION-CODE") {
            [
                FieldValue {
                    value: Value::Unsigned(code),
                    offset,
                },
            ] => u8::try_from(*code).ok().map(|code| (code, *offset)),
            _ => None,
        };
        let dimension: Option<Vec<usize>> = object
            .attribute("DIMENSION")
            .iter()
            .map(|field| match field.value {
                Value::Unsigned(size) if size > 0 => Some(size as usize),
                _ => None,
            })
            .collect();
        let scalar = dimension.as_deref() == Some(&[1]);
        let elements = dimension.as_ref().and_then(|dimension| {
            (!dimension.is_empty()).then(|| {
                dimension
                    .iter()
                    .try_fold(1_usize, |count, size| count.checked_mul(*size))
            })?
        });
        let dimension = dimension.unwrap_or_default();
        let units = text_field(object, "UNITS")
            .filter(|(text, _)| text.iter().any(|byte| !byte.is_ascii_whitespace()));
        let source = match object.attribute("SOURCE") {
            [
                FieldValue {
                    value: Value::ObjectRef { kind, name },
                    offset,
                },
            ] if !kind.is_empty() && !name.id.is_empty() => Some(DeclaredSource {
                kind: label_text(kind),
                name: label_text(name.id),
                origin: name.origin,
                copy: name.copy,
                offset: *offset,
            }),
            _ => None,
        };
        Self {
            start: object.start,
            description: text_field(object, "LONG-NAME").map(|(text, _)| display_text(text)),
            unit: units.map(|(text, _)| label_text(text)),
            unit_offset: units.map(|(_, offset)| offset),
            source,
            representation,
            dimension,
            elements,
            scalar,
        }
    }

    fn info(
        &self,
        name: &Name,
        numeric: Numeric,
        code_offset: usize,
        position_in_row: usize,
    ) -> ChannelInfo {
        ChannelInfo {
            name: label_text(&name.id),
            origin: name.origin,
            copy: name.copy,
            description: self.description.clone(),
            unit: self.unit.clone(),
            representation: numeric.name(),
            representation_code: numeric as u8,
            code_offset,
            unit_offset: self.unit_offset,
            source: self.source.clone(),
            position_in_row,
            dimension: self.dimension.clone(),
            scalar: self.scalar,
        }
    }

    fn vector_info(
        &self,
        name: &Name,
        code_offset: usize,
        position_in_row: usize,
    ) -> Option<ChannelInfo> {
        let (code, _) = self.representation?;
        let numeric = Numeric::from_code(code)?;
        Some(self.info(name, numeric, code_offset, position_in_row))
    }

    fn slot(&self, name: &Name) -> Result<(Option<Numeric>, usize, usize)> {
        let label = || label_text(&name.id);
        let (code, offset) = self.representation.ok_or_else(|| {
            at(
                self.start,
                &format!(
                    "Canal {} sin código de representación: no se puede calcular el ancho de sus valores. Añade REPRESENTATION-CODE al CHANNEL o revisa el exportador",
                    label()
                ),
            )
        })?;
        let elements = self.elements.ok_or_else(|| {
            at(
                self.start,
                &format!(
                    "Dimensión ausente o inválida en {}: DIMENSION debe declarar al menos un tamaño mayor que cero. Corrige el CHANNEL para poder delimitar la fila",
                    label()
                ),
            )
        })?;
        let width = fixed_width(code).ok_or_else(|| {
            at(
                offset,
                &format!(
                    "El lector no puede delimitar {}: la representación {code} no está soportada. Usa FSINGL (2), FDOUBL (7), SSHORT (12), SNORM (13), SLONG (14), USHORT (15), UNORM (16) o ULONG (17)",
                    label()
                ),
            )
        })?;
        let width = width.checked_mul(elements).ok_or_else(|| {
            at(
                offset,
                &format!(
                    "La representación {code} de {} con {elements} elementos excede el ancho máximo de una fila. Reduce DIMENSION o divide la curva",
                    label()
                ),
            )
        })?;
        let numeric = Numeric::from_code(code).filter(|_| self.scalar);
        Ok((numeric, width, offset))
    }
}

fn display_text(bytes: &[u8]) -> String {
    // Las referencias se comparan por bytes; la codificación solo afecta a su etiqueta.
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_owned(),
        Err(_) => bytes.iter().copied().map(char::from).collect(),
    }
}

fn label_text(bytes: &[u8]) -> String {
    // Los nombres y las unidades se usan en fichas y comparaciones. Deben ser reversibles.
    if let Ok(text) = std::str::from_utf8(bytes)
        && text.trim() == text
        && !text.contains('\\')
        && !text.chars().any(char::is_control)
    {
        return text.to_owned();
    }
    let mut label = String::new();
    for &byte in bytes {
        if byte.is_ascii_graphic() && byte != b'\\' {
            label.push(char::from(byte));
        } else {
            let _ = write!(label, "\\x{byte:02X}");
        }
    }
    label
}

fn text_field<'a>(object: &Object<'a>, label: &str) -> Option<(&'a [u8], usize)> {
    let field = object.attribute(label).first()?;
    match field.value {
        Value::Text(text) if !text.is_empty() => Some((text, field.offset)),
        _ => None,
    }
}

struct FrameSpec {
    name: Name,
    channels: Vec<Name>,
    index_type: Option<String>,
    start: usize,
    data: Option<Result<(FrameInfo, FrameRows)>>,
}

impl FrameSpec {
    fn from_object(object: &Object<'_>, start: usize) -> Result<Self> {
        let channels = object
            .attribute("CHANNELS")
            .iter()
            .map(|field| match field.value {
                Value::Name(name) => Ok(name.owned()),
                _ => Err(at(
                    field.offset,
                    "Referencia de canal inválida en CHANNELS: se esperaba el nombre de un CHANNEL. Corrige la lista del FRAME en el exportador",
                )),
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            name: object.name.owned(),
            channels,
            index_type: text_field(object, "INDEX-TYPE").map(|(text, _)| label_text(text)),
            start,
            data: None,
        })
    }
}

#[derive(Default)]
struct LogicalFile {
    number: usize,
    channels: HashMap<Name, Channel>,
    frames: Vec<FrameSpec>,
    // El índice toma prestado el nombre del FDATA; no asigna memoria por referencia de fila.
    frame_ids: HashMap<Vec<u8>, Vec<usize>>,
}

impl LogicalFile {
    fn add_frame(&mut self, frame: FrameSpec) -> Result<()> {
        let ids = self.frame_ids.entry(frame.name.id.clone()).or_default();
        if ids.iter().any(|&id| self.frames[id].name == frame.name) {
            return Err(at(
                frame.start,
                &format!(
                    "Definición FRAME duplicada para {} en el archivo lógico {}: un FRAME solo puede declararse una vez. Elimina la repetición o usa otro nombre",
                    label_text(&frame.name.id),
                    self.number
                ),
            ));
        }
        ids.push(self.frames.len());
        self.frames.push(frame);
        Ok(())
    }

    fn add_data(&mut self, mut body: Cursor<'_>, row_budget: &mut usize) -> Result<()> {
        let name = body.object_name()?;
        let index = self.frame_ids.get(name.id).and_then(|ids| {
            ids.iter().copied().find(|&id| {
                let key = &self.frames[id].name;
                key.origin == name.origin && key.copy == name.copy
            })
        });
        let Some(frame) = index.map(|index| &mut self.frames[index]) else {
            return Err(at(
                body.position(),
                &format!(
                    "FDATA sin definición FRAME previa para el grupo {} en el archivo lógico {}: los datos llegan antes de su FRAME o a otro archivo lógico. Mueve el FRAME antes de los FDATA o revisa el exportador",
                    label_text(name.id),
                    self.number
                ),
            ));
        };
        if body.remaining() == 0 {
            return Err(at(
                body.position(),
                &format!(
                    "FDATA sin número ni valores de fila para el grupo {}: después del nombre no hay datos. El registro está truncado; vuelve a copiar el DLIS completo",
                    label_text(&frame.name.id)
                ),
            ));
        }
        let frame_start = frame.start;
        let data = frame.data.get_or_insert_with(|| {
            prepare_frame(
                self.number,
                frame_start,
                &frame.name,
                &frame.channels,
                frame.index_type.as_deref(),
                &self.channels,
            )
        });
        if let Ok((info, rows)) = data {
            rows.add_record(info, body, row_budget)?;
        }
        Ok(())
    }

    fn finish(self, frames: &mut Vec<(FrameInfo, FrameRows)>, skipped: &mut Vec<SkippedFrame>) {
        for frame in self.frames {
            match frame.data {
                Some(Ok(data)) => frames.push(data),
                Some(Err(reason)) => {
                    let name = label_text(&frame.name.id);
                    skipped.push(SkippedFrame {
                        logical_file: self.number,
                        label: frame_label(&name).to_owned(),
                        reason,
                    });
                }
                None => {}
            }
        }
    }
}

fn prepare_frame(
    logical_file: usize,
    start: usize,
    name: &Name,
    names: &[Name],
    index_type: Option<&str>,
    channels: &HashMap<Name, Channel>,
) -> Result<(FrameInfo, FrameRows)> {
    let frame_name = label_text(&name.id);
    let axis = match index_type {
        Some("BOREHOLE-DEPTH") => AxisKind::MeasuredDepth,
        Some("TIME") => AxisKind::Time,
        Some(kind) => {
            return Err(at(
                start,
                &format!(
                    "El FRAME {frame_name} declara INDEX-TYPE {kind}, un eje fuera de la cobertura del visor. El visor dibuja BOREHOLE-DEPTH o TIME; exporta el grupo con uno de esos ejes o elige otro grupo"
                ),
            ));
        }
        None => {
            return Err(at(
                start,
                &format!(
                    "El FRAME {frame_name} no declara INDEX-TYPE. Añade INDEX-TYPE BOREHOLE-DEPTH o TIME para que el visor sepa ordenar las filas"
                ),
            ));
        }
    };
    let channel = |name: &Name| {
        channels.get(name).ok_or_else(|| {
            at(
                start,
                &format!(
                    "Falta la definición de CHANNEL {} que usa el FRAME {frame_name}. Decláralo en el mismo archivo lógico antes de los datos o quita la referencia de CHANNELS",
                    label_text(&name.id)
                ),
            )
        })
    };
    let (depth_name, value_names) = names.split_first().ok_or_else(|| {
        at(
            start,
            &format!(
                "FRAME {frame_name} sin canal de eje: la lista CHANNELS está vacía. Declara al menos el canal del índice como primer nombre de CHANNELS"
            ),
        )
    })?;
    let depth = channel(depth_name)?;
    let (Some(depth_type), mut row_width, depth_code) = depth.slot(depth_name)? else {
        return Err(at(
            depth.start,
            &format!(
                "El canal del eje {} no es un número escalar compatible: usa DIMENSION [1] y una representación numérica (FSINGL, FDOUBL, SSHORT, SNORM, SLONG, USHORT, UNORM o ULONG). Revisa el CHANNEL de índice del FRAME {frame_name}",
                label_text(&depth_name.id)
            ),
        ));
    };
    let mut visible = Vec::new();
    let mut vector_channels = Vec::new();
    let mut value_types = Vec::new();
    let mut seen = HashSet::from([depth_name]);
    for name in value_names {
        if !seen.insert(name) {
            return Err(at(
                start,
                &format!(
                    "El FRAME {frame_name} repite el mismo CHANNEL {}: cada columna debe aparecer una sola vez. Elimina la referencia duplicada o usa otro FRAME",
                    label_text(&name.id)
                ),
            ));
        }
        let channel = channel(name)?;
        let (numeric, width, code_offset) = channel.slot(name)?;
        if let Some(numeric) = numeric {
            visible.push(channel.info(name, numeric, code_offset, row_width));
            value_types.push(numeric);
        } else if let Some(info) = channel.vector_info(name, code_offset, row_width) {
            vector_channels.push(info);
        }
        row_width = row_width.checked_add(width).ok_or_else(|| {
            at(
                start,
                &format!(
                    "El FRAME {frame_name} excede el ancho máximo de una fila al sumar {}. Divide el grupo en FRAME más pequeños",
                    label_text(&name.id)
                ),
            )
        })?;
    }
    // Texto contratado por tests/privados_rp66.rs: no añadir contexto sin actualizar ese test.
    if visible.is_empty() {
        return Err("El grupo no contiene curvas numéricas escalares compatibles.".into());
    }
    let unplotted_channels = value_names.len() - visible.len();
    let id = frame_name;
    Ok((
        FrameInfo {
            logical_file,
            label: frame_label(&id).to_owned(),
            name: id,
            origin: name.origin,
            copy: name.copy,
            axis,
            depth: depth.info(depth_name, depth_type, depth_code, 0),
            channels: visible,
            vector_channels,
            unplotted_channels,
            row_count: 0,
            min_depth: f64::INFINITY,
            max_depth: f64::NEG_INFINITY,
        },
        FrameRows {
            depth_type,
            value_types,
            row_width,
            rows: Vec::new(),
            split_rows: Vec::new(),
        },
    ))
}

fn frame_label(name: &str) -> &str {
    let label = name
        .strip_prefix('[')
        .and_then(|text| text.strip_suffix(']'))
        .and_then(|text| text.splitn(3, ',').nth(2))
        .unwrap_or(name);
    label
        .split_once("/BOREHOLE-DEPTH/")
        .or_else(|| label.split_once("/TIME/"))
        .map_or(label, |(name, _)| name)
}

struct IndexedRow {
    depth: f64,
    // La apertura limita el tamaño del DLIS; sus offsets caben en u32.
    number: u32,
    number_offset: u32,
    visible_record_offset: u32,
    segment_offset: u32,
    values_start: u32,
    split: Option<NonZeroU32>,
}

struct FrameRows {
    depth_type: Numeric,
    value_types: Vec<Numeric>,
    row_width: usize,
    rows: Vec<IndexedRow>,
    // Solo se guardan intervalos adicionales para valores que cruzan un segmento.
    split_rows: Vec<Vec<Range<usize>>>,
}

impl FrameRows {
    fn add_record(
        &mut self,
        info: &mut FrameInfo,
        mut body: Cursor<'_>,
        row_budget: &mut usize,
    ) -> Result<()> {
        let row_position = body.position();
        *row_budget = row_budget.checked_sub(1).ok_or_else(|| {
            at(
                row_position,
                &format!(
                    "El índice del grupo {} supera el límite de ocho millones de filas por archivo. Abre una copia más pequeña o divide el registro en varios archivos",
                    info.label
                ),
            )
        })?;
        let number_position = body.logical_position();
        let number = body.uvari()?;
        let values_position = body.logical_position();
        // RP66 §4.1.5: un FDATA contiene exactamente una fila.
        if body.remaining() != self.row_width {
            return Err(at(
                body.position(),
                &format!(
                    "Los datos no coinciden con el esquema de esta fila del grupo {}: el FRAME espera {} bytes de valores y el FDATA trae {}. Reexporta el grupo o revisa la longitud del registro",
                    info.label,
                    self.row_width,
                    body.remaining()
                ),
            ));
        }
        let depth = self.depth_type.read(body.take(self.depth_type.width())?);
        let values_part = body.segment_at(values_position);
        let values_start = values_part.physical_at(values_position);
        if !depth.is_finite() {
            return Err(at(
                values_start,
                &format!(
                    "Eje {} no finito en {}: el índice de la fila no es un número utilizable. Revisa esa fila en el archivo o excluye el grupo",
                    info.axis.label(),
                    info.label
                ),
            ));
        }
        info.min_depth = info.min_depth.min(depth);
        info.max_depth = info.max_depth.max(depth);
        let values_end = values_position + self.row_width;
        let split = if values_end > values_part.logical_end() {
            self.split_rows
                .push(body.physical_ranges(values_position..values_end));
            NonZeroU32::new(self.split_rows.len() as u32)
        } else {
            None
        };
        let number_part = body.segment_at(number_position);
        self.rows.push(IndexedRow {
            depth,
            number,
            number_offset: number_part.physical_at(number_position) as u32,
            visible_record_offset: number_part.visible_start as u32,
            segment_offset: number_part.start as u32,
            values_start: values_start as u32,
            split,
        });
        info.row_count = self.rows.len();
        Ok(())
    }

    fn field<'a>(&self, file: &'a [u8], row: &IndexedRow, slot: Range<usize>) -> StoredBytes<'a> {
        let Some(split) = row.split else {
            let start = row.values_start as usize;
            return StoredBytes::continuous(file, start + slot.start..start + slot.end);
        };
        let mut logical_start = 0;
        let mut parts = Vec::new();
        for part in &self.split_rows[split.get() as usize - 1] {
            let logical_end = logical_start + part.len();
            let start = slot.start.max(logical_start);
            let end = slot.end.min(logical_end);
            if start < end {
                let range = part.start + start - logical_start..part.start + end - logical_start;
                if range.len() == slot.len() {
                    return StoredBytes::continuous(file, range);
                }
                parts.push(range);
            }
            if logical_end >= slot.end {
                break;
            }
            logical_start = logical_end;
        }
        let mut bytes = Vec::with_capacity(slot.len());
        for part in &parts {
            bytes.extend_from_slice(&file[part.clone()]);
        }
        StoredBytes {
            offset: parts[0].start,
            bytes: Cow::Owned(bytes),
            parts,
        }
    }
}

struct StoredBytes<'a> {
    offset: usize,
    bytes: Cow<'a, [u8]>,
    parts: Vec<Range<usize>>,
}

impl<'a> StoredBytes<'a> {
    fn continuous(file: &'a [u8], range: Range<usize>) -> Self {
        Self {
            offset: range.start,
            bytes: Cow::Borrowed(&file[range]),
            parts: Vec::new(),
        }
    }
}

struct DlisFile {
    bytes: Vec<u8>,
    catalog: Catalog,
    storage: Vec<FrameRows>,
}

impl DlisFile {
    fn parse(name: String, bytes: Vec<u8>) -> Result<Self> {
        let mut scanner = Records::new(&bytes)?;
        let mut frames = Vec::new();
        let mut skipped_frames = Vec::new();
        let mut logical_count = 0;
        let mut channel_count = 0;
        let mut skipped_private_records = 0;
        let mut row_budget = MAX_INDEXED_ROWS;
        let mut logical = None;
        let mut scratch = Vec::new();

        while let Some(record) = scanner.next()? {
            let start = record.start();
            if record.explicit && record.kind == 0 {
                if let Some(previous) = logical.take() {
                    LogicalFile::finish(previous, &mut frames, &mut skipped_frames);
                }
                logical_count += 1;
                logical = Some(LogicalFile {
                    number: logical_count,
                    ..LogicalFile::default()
                });
                continue;
            }
            let current = logical.as_mut().ok_or_else(|| {
                at(
                    start,
                    "Falta la cabecera del archivo lógico antes de este registro: cada archivo lógico debe empezar con FILE-HEADER. Comprueba que no falte el primer registro o que la copia no esté truncada",
                )
            })?;
            if record.encrypted {
                skipped_private_records += 1;
                continue;
            }
            match (record.explicit, record.kind) {
                (true, 3) => {
                    let body = record.cursor(&mut scratch)?;
                    for object in objects(body, "CHANNEL")? {
                        let channel_name = label_text(object.name.id);
                        let channel = Channel::from_object(&object);
                        if current
                            .channels
                            .insert(object.name.owned(), channel)
                            .is_some()
                        {
                            return Err(at(
                                start,
                                &format!(
                                    "Definición CHANNEL duplicada para {channel_name} en el archivo lógico {}: un mismo nombre solo puede definirse una vez. Elimina la repetición o usa otro archivo lógico",
                                    current.number
                                ),
                            ));
                        }
                        channel_count += 1;
                    }
                }
                (true, 4) => {
                    let body = record.cursor(&mut scratch)?;
                    let mut header = body;
                    if header.set_type()? != b"PATH" {
                        for object in objects(body, "FRAME")? {
                            current.add_frame(FrameSpec::from_object(&object, start)?)?;
                        }
                    }
                }
                (true, 7) => {
                    return Err(at(
                        start,
                        "El archivo usa UPDATE; esta versión no aplica cambios de esquema. Abre una copia consolidada o expórtala desde el software de origen; el visor no combina revisiones",
                    ));
                }
                (false, 0) => current.add_data(record.cursor(&mut scratch)?, &mut row_budget)?,
                _ => {}
            }
        }

        if logical_count == 0 {
            return Err(at(
                80,
                &format!(
                    "El archivo no contiene ningún archivo lógico: tras la etiqueta RECORD de 80 bytes no hay FILE-HEADER ({} bytes leídos). La copia está truncada o el DLIS no incluye datos; consigue el original completo",
                    bytes.len()
                ),
            ));
        }

        if let Some(last) = logical {
            last.finish(&mut frames, &mut skipped_frames);
        }
        if frames.is_empty() {
            if let Some(first) = skipped_frames.first() {
                return Err(format!(
                    "Sin grupos graficables. {}: {}",
                    first.label, first.reason
                ));
            }
            return Err(format!(
                "El DLIS no contiene grupos graficables: se leyeron {logical_count} archivos lógicos y {channel_count} canales, pero ningún FRAME con datos escalares. Comprueba que el exportador incluya los grupos y que la copia no esté truncada"
            ));
        }

        let checksums = scanner.checksums;
        let (frames, storage) = frames.into_iter().unzip();
        let catalog = Catalog {
            name,
            sha256: format!("{:x}", Sha256::digest(&bytes)),
            bytes: bytes.len(),
            frames,
            logical_files: logical_count,
            channel_count,
            checksums,
            skipped_frames,
            skipped_private_records,
        };
        Ok(Self {
            bytes,
            catalog,
            storage,
        })
    }

    fn series(&self, frame: usize, channel: usize) -> Result<(&FrameRows, Range<usize>, Numeric)> {
        let groups = self.catalog.frames.len();
        let spec = self
            .catalog
            .frames
            .get(frame)
            .ok_or_else(|| group_error(groups, frame))?;
        let curves = spec.channels.len();
        let metadata = spec
            .channels
            .get(channel)
            .ok_or_else(|| channel_error(&spec.label, curves, channel))?;
        let storage = self.storage.get(frame).ok_or_else(|| {
            format!("El grupo {frame} no tiene almacenamiento indexado; abre el DLIS de nuevo")
        })?;
        let numeric = storage.value_types[channel];
        let start = metadata.position_in_row;
        Ok((storage, start..start + numeric.width(), numeric))
    }
}

fn group_error(groups: usize, frame: usize) -> String {
    match groups {
        0 => "El catálogo no tiene grupos graficables; abre otro DLIS o revisa que el archivo incluya FRAME con datos"
            .to_owned(),
        1 => format!(
            "El grupo {frame} no existe: el catálogo tiene 1 grupo (índice 0). Elige el grupo 0 o abre otro DLIS"
        ),
        _ => format!(
            "El grupo {frame} no existe: el catálogo tiene {groups} grupos (índices 0..={}). Elige un grupo dentro de ese intervalo",
            groups - 1
        ),
    }
}

fn channel_error(label: &str, curves: usize, channel: usize) -> String {
    match curves {
        0 => format!(
            "El grupo {label} no expone curvas escalares; no existe la curva {channel}. Elige otro grupo o revisa el FRAME"
        ),
        1 => format!(
            "La curva {channel} no existe en el grupo {label}: tiene 1 curva (índice 0). Usa el índice 0 o elige otro grupo"
        ),
        _ => format!(
            "La curva {channel} no existe en el grupo {label}: tiene {curves} curvas (índices 0..={}). Elige una curva dentro de ese intervalo",
            curves - 1
        ),
    }
}

fn row_error(label: &str, rows: usize, row: usize) -> String {
    match rows {
        0 => format!(
            "El grupo {label} no tiene filas indexadas; no existe la fila {row}. Comprueba que sus FDATA no estén vacíos o elige otro grupo"
        ),
        1 => format!(
            "La fila solicitada (índice {row}) está fuera del grupo {label}: tiene 1 fila indexada (índice 0). Usa el índice 0"
        ),
        _ => format!(
            "La fila solicitada (índice {row}) está fuera del grupo {label}: tiene {rows} filas indexadas (índices 0..={}). Usa un índice dentro de ese intervalo",
            rows - 1
        ),
    }
}

fn range_error(label: &str, rows: usize, start: usize, end: usize) -> String {
    match rows {
        0 => format!(
            "El grupo {label} no tiene filas indexadas; no se puede leer el tramo {start}..{end}. Comprueba que sus FDATA no estén vacíos o elige otro grupo"
        ),
        1 => format!(
            "El tramo solicitado {start}..{end} está fuera del grupo {label}: tiene 1 fila (índice 0). Ajusta el rango a 0..1"
        ),
        _ => format!(
            "El tramo solicitado {start}..{end} está fuera del grupo {label}: tiene {rows} filas (índices 0..={}). Ajusta el rango a 0..{rows}",
            rows - 1
        ),
    }
}

impl OpenLog for DlisFile {
    fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    fn row_bytes(&self, frame: usize, row: usize) -> Result<Option<RowBytes<'_>>> {
        let groups = self.catalog.frames.len();
        let spec = self
            .catalog
            .frames
            .get(frame)
            .ok_or_else(|| group_error(groups, frame))?;
        let storage = self.storage.get(frame).ok_or_else(|| {
            format!("El grupo {frame} no tiene almacenamiento indexado; abre el DLIS de nuevo")
        })?;
        let rows = storage.rows.len();
        let raw = storage
            .rows
            .get(row)
            .ok_or_else(|| row_error(&spec.label, rows, row))?;
        let number_offset = raw.number_offset as usize;
        let values_start = raw.values_start as usize;
        let number_length = [1, 1, 2, 4][(self.bytes[number_offset] >> 6) as usize];
        if raw.split.is_some() || values_start != number_offset + number_length {
            return Ok(None);
        }
        Ok(Some(RowBytes {
            frame_number_offset: number_offset,
            frame_number: &self.bytes[number_offset..values_start],
            values: &self.bytes[values_start..values_start + storage.row_width],
        }))
    }

    fn read_samples(
        &self,
        frame: usize,
        channel: usize,
        rows: Range<usize>,
    ) -> Result<Vec<Sample>> {
        let (storage, slot, numeric) = self.series(frame, channel)?;
        let depth_slot = 0..storage.depth_type.width();
        let start = rows.start;
        let end = rows.end;
        let rows = storage.rows.get(rows).ok_or_else(|| {
            range_error(
                &self.catalog.frames[frame].label,
                storage.rows.len(),
                start,
                end,
            )
        })?;
        Ok(rows
            .iter()
            .enumerate()
            .map(|(index, row)| {
                let depth = storage.field(&self.bytes, row, depth_slot.clone());
                let value = storage.field(&self.bytes, row, slot.clone());
                Sample {
                    row: start + index + 1,
                    frame_number: row.number,
                    depth: row.depth,
                    value: numeric.read(&value.bytes),
                    evidence: Evidence {
                        visible_record_offset: row.visible_record_offset as usize,
                        segment_offset: row.segment_offset as usize,
                        frame_number_offset: row.number_offset as usize,
                        depth_offset: depth.offset,
                        depth_bytes: depth.bytes.into_owned(),
                        depth_parts: depth.parts,
                        value_offset: value.offset,
                        value_bytes: value.bytes.into_owned(),
                        value_parts: value.parts,
                    },
                }
            })
            .collect())
    }

    fn visit_values(
        &self,
        frame: usize,
        channel: usize,
        rows: Range<usize>,
        visit: &mut dyn FnMut(usize, f64, f64),
    ) -> Result<()> {
        let (storage, slot, numeric) = self.series(frame, channel)?;
        let start = rows.start;
        let end = rows.end;
        let rows = storage.rows.get(rows).ok_or_else(|| {
            range_error(
                &self.catalog.frames[frame].label,
                storage.rows.len(),
                start,
                end,
            )
        })?;
        for (index, row) in rows.iter().enumerate() {
            let raw = storage.field(&self.bytes, row, slot.clone());
            visit(start + index + 1, row.depth, numeric.read(&raw.bytes));
        }
        Ok(())
    }

    fn same_stored_samples(
        &self,
        left: CurveLocation,
        right: CurveLocation,
        count: usize,
    ) -> Result<bool> {
        let left_frame = left.frame;
        let right_frame = right.frame;
        let (left, left_slot, _) = self.series(left_frame, left.channel)?;
        let (right, right_slot, _) = self.series(right_frame, right.channel)?;
        let left_label = &self.catalog.frames[left_frame].label;
        let right_label = &self.catalog.frames[right_frame].label;
        let left_rows = left.rows.get(..count).ok_or_else(|| {
            format!(
                "Tramo de partida incompleto: se piden {count} filas y el grupo {left_label} tiene {}. Reduce el tramo o elige otra fila inicial",
                left.rows.len()
            )
        })?;
        let right_rows = right.rows.get(..count).ok_or_else(|| {
            format!(
                "Tramo candidato incompleto: se piden {count} filas y el grupo {right_label} tiene {}. Reduce el tramo o elige otra fila inicial",
                right.rows.len()
            )
        })?;
        let left_depth = 0..left.depth_type.width();
        let right_depth = 0..right.depth_type.width();
        Ok(left_rows.iter().zip(right_rows).all(|(a, b)| {
            left.field(&self.bytes, a, left_depth.clone()).bytes
                == right.field(&self.bytes, b, right_depth.clone()).bytes
                && left.field(&self.bytes, a, left_slot.clone()).bytes
                    == right.field(&self.bytes, b, right_slot.clone()).bytes
        }))
    }
}
