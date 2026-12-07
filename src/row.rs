//! Mapa de bytes de una fila: qué campo ocupa cada intervalo y cuál está
//! seleccionado. Sirve para explicar la estructura de un FDATA sin adivinar.
use std::fmt::{self, Display, Formatter};
use std::iter::once;

use crate::format::{hex_bytes, offset};
use crate::model::{ChannelInfo, FrameInfo, ReadResult, RowBytes, Sample};

pub(crate) const MAP_TITLE: &str = "Mapa de bytes de la fila";

pub struct RowField<'a> {
    pub channel: &'a ChannelInfo,
    pub offset: usize,
    pub bytes: &'a [u8],
    pub selected: bool,
}

pub struct RowLayout<'a> {
    pub bytes: RowBytes<'a>,
    pub frame_number: u32,
    pub fields: Vec<RowField<'a>>,
}

impl<'a> RowLayout<'a> {
    pub(crate) fn from_bytes(
        bytes: RowBytes<'a>,
        frame: &'a FrameInfo,
        selected: &'a ChannelInfo,
        sample: &Sample,
    ) -> ReadResult<Self> {
        if frame.unplotted_channels != 0 {
            return Err("El mapa completo requiere el esquema de todos los canales.".into());
        }
        let source = &sample.evidence;
        let values_start = bytes.values_offset();
        if bytes.frame_number_offset != source.frame_number_offset
            || values_start != source.depth_offset
            || frame.depth.position_in_row != 0
        {
            return Err("El inicio de la fila no coincide con la muestra seleccionada.".into());
        }
        let fields = layout_fields(frame, &bytes, selected)?;
        let selection_matches = fields.iter().any(|field| {
            field.selected
                && field.offset == source.value_offset
                && field.bytes == source.value_bytes
        });
        if fields[0].bytes != source.depth_bytes || !selection_matches {
            return Err("Los bytes de la fila no coinciden con la muestra seleccionada.".into());
        }
        Ok(Self {
            bytes,
            frame_number: sample.frame_number,
            fields,
        })
    }
}

fn layout_fields<'a>(
    frame: &'a FrameInfo,
    bytes: &RowBytes<'a>,
    selected: &ChannelInfo,
) -> ReadResult<Vec<RowField<'a>>> {
    let channels = once(&frame.depth).chain(&frame.channels);
    let ends = frame
        .channels
        .iter()
        .map(|channel| channel.position_in_row)
        .chain(once(bytes.values.len()));
    channels
        .zip(ends)
        .map(|(channel, end)| {
            let start = channel.position_in_row;
            let raw_value = bytes
                .values
                .get(start..end)
                .filter(|raw| !raw.is_empty())
                .ok_or("El esquema no encaja en el bloque de valores.")?;
            Ok(RowField {
                channel,
                offset: bytes.values_offset() + start,
                bytes: raw_value,
                selected: start == selected.position_in_row,
            })
        })
        .collect()
}

impl Display for RowLayout<'_> {
    fn fmt(&self, text: &mut Formatter<'_>) -> fmt::Result {
        let start = self.bytes.values_offset();
        let size = self.bytes.values.len();
        writeln!(text, "{MAP_TITLE}")?;
        writeln!(
            text,
            "FRAMENO: {} · UVARI · {} en {}",
            self.frame_number,
            hex_bytes(self.bytes.frame_number),
            offset(self.bytes.frame_number_offset)
        )?;
        writeln!(
            text,
            "Valores: [{}, {}) · {size} bytes · fin excluido",
            offset(start),
            offset(start + size)
        )?;
        writeln!(
            text,
            "Hex del bloque de valores: {}",
            hex_bytes(self.bytes.values)
        )?;
        writeln!(
            text,
            "Posición | Offset | Canal [origen,copia] | Tipo | Bytes"
        )?;
        for field in &self.fields {
            let channel = field.channel;
            writeln!(
                text,
                "{} +{} | {} | {} [{},{}] | {} ({:02X}) | {}",
                if field.selected { ">" } else { " " },
                channel.position_in_row,
                offset(field.offset),
                channel.name,
                channel.origin,
                channel.copy,
                channel.representation,
                channel.representation_code,
                hex_bytes(field.bytes)
            )?;
        }
        write!(text, "> Curva seleccionada")
    }
}
