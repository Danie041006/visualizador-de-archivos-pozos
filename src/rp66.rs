//! Capa de bajo nivel de RP66: segmentos, cursores, objetos y valores.
//! Aquí se resuelven los rangos lógicos frente a los físicos; no se interpreta
//! petrofísica ni se conoce la interfaz.
use std::ops::Range;

use crate::model::{Checksums, ReadResult as Result};

const EXPLICIT: u8 = 0x80;
const PREDECESSOR: u8 = 0x40;
const SUCCESSOR: u8 = 0x20;
const ENCRYPTED: u8 = 0x10;
const ENCRYPTION_PACKET: u8 = 0x08;
const CHECKSUM: u8 = 0x04;
const TRAILING_LENGTH: u8 = 0x02;
const PADDING: u8 = 0x01;

pub(crate) fn at(offset: usize, message: &str) -> String {
    format!("{message} (posición 0x{offset:X})")
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct ObjectName<T> {
    pub origin: u32,
    pub copy: u8,
    pub id: T,
}

impl ObjectName<&[u8]> {
    pub fn owned(self) -> ObjectName<Vec<u8>> {
        ObjectName {
            origin: self.origin,
            copy: self.copy,
            id: self.id.to_vec(),
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Cursor<'a> {
    bytes: &'a [u8],
    parts: &'a [Segment],
    used: usize,
}

impl<'a> Cursor<'a> {
    pub fn position(&self) -> usize {
        self.physical_at(self.used)
    }

    pub fn logical_position(&self) -> usize {
        self.used
    }

    pub fn segment_at(&self, position: usize) -> &Segment {
        &self.parts[self.part_index(position)]
    }

    fn part_index(&self, position: usize) -> usize {
        if self.parts.len() == 1 {
            0
        } else {
            self.parts
                .partition_point(|part| part.logical_start <= position)
                - 1
        }
    }

    fn physical_at(&self, position: usize) -> usize {
        self.segment_at(position).physical_at(position)
    }

    pub fn physical_ranges(&self, range: Range<usize>) -> Vec<Range<usize>> {
        self.parts[self.part_index(range.start)..]
            .iter()
            .take_while(|part| part.logical_start < range.end)
            .filter_map(|part| {
                let start = range.start.max(part.logical_start);
                let end = range.end.min(part.logical_end());
                (start < end).then(|| part.physical_at(start)..part.physical_at(end))
            })
            .collect()
    }

    pub fn remaining(&self) -> usize {
        self.bytes.len() - self.used
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.used).copied()
    }

    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        if count > self.remaining() {
            return Err(at(
                self.position(),
                &format!(
                    "El campo de {count} bytes excede los {} disponibles en el registro. El registro está truncado o declara una longitud menor que su contenido; vuelve a copiar el DLIS completo",
                    self.remaining()
                ),
            ));
        }
        let start = self.used;
        self.used += count;
        Ok(&self.bytes[start..self.used])
    }

    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }

    pub fn uvari(&mut self) -> Result<u32> {
        let first = u32::from(self.byte()?);
        match first {
            0..=0x7f => Ok(first),
            0x80..=0xbf => Ok((first & 0x3f) << 8 | u32::from(self.byte()?)),
            _ => {
                let rest = self.take(3)?;
                Ok(u32::from_be_bytes([
                    first as u8 & 0x3f,
                    rest[0],
                    rest[1],
                    rest[2],
                ]))
            }
        }
    }

    fn ident(&mut self) -> Result<&'a [u8]> {
        let count = usize::from(self.byte()?);
        self.take(count)
    }

    pub fn object_name(&mut self) -> Result<ObjectName<&'a [u8]>> {
        Ok(ObjectName {
            origin: self.uvari()?,
            copy: self.byte()?,
            id: self.ident()?,
        })
    }

    pub fn set_type(&mut self) -> Result<&'a [u8]> {
        let start = self.position();
        if self.byte()? & 0xf0 != 0xf0 {
            return Err(at(start, "Se esperaba un conjunto de metadatos ordinario"));
        }
        self.ident()
    }
}

pub(crate) struct Segment {
    pub visible_start: usize,
    pub start: usize,
    body: Range<usize>,
    logical_start: usize,
}

impl Segment {
    pub fn logical_end(&self) -> usize {
        self.logical_start + self.body.len()
    }

    pub fn physical_at(&self, position: usize) -> usize {
        self.body.start + (position - self.logical_start)
    }
}

pub(crate) struct Record<'a> {
    file: &'a [u8],
    parts: &'a [Segment],
    pub explicit: bool,
    pub kind: u8,
    pub encrypted: bool,
}

impl Record<'_> {
    pub fn start(&self) -> usize {
        self.parts[0].start
    }

    pub fn cursor<'a>(&'a self, scratch: &'a mut Vec<u8>) -> Result<Cursor<'a>> {
        let bytes = if let [part] = self.parts {
            &self.file[part.body.clone()]
        } else {
            scratch.clear();
            let length = self.parts.last().unwrap().logical_end();
            scratch.try_reserve(length).map_err(|_| {
                at(
                    self.start(),
                    "No hay memoria para unir el registro segmentado",
                )
            })?;
            for part in self.parts {
                scratch.extend_from_slice(&self.file[part.body.clone()]);
            }
            scratch.as_slice()
        };
        Ok(Cursor {
            bytes,
            parts: self.parts,
            used: 0,
        })
    }
}

pub(crate) struct Records<'a> {
    file: &'a [u8],
    next_segment: usize,
    visible_start: usize,
    visible_end: usize,
    parts: Vec<Segment>,
    pub checksums: Checksums,
}

impl<'a> Records<'a> {
    pub fn new(file: &'a [u8]) -> Result<Self> {
        if file.is_empty() {
            return Err(at(
                0,
                "El archivo está vacío (0 bytes): no hay etiqueta RECORD que leer. Selecciona un DLIS v1.00 completo",
            ));
        }
        if file.len() < 80 {
            return Err(at(
                file.len(),
                &format!(
                    "El archivo mide {} bytes y un DLIS v1.00 necesita al menos 80 para la etiqueta RECORD. La copia está incompleta o el archivo no es DLIS; consigue el original completo",
                    file.len()
                ),
            ));
        }
        if file.get(4..15) != Some(b"V1.00RECORD") {
            return Err(at(
                4,
                "No encuentro la etiqueta V1.00RECORD en los bytes 4–14: el archivo no parece un DLIS v1.00. Abre una copia DLIS sin envoltorio de cinta",
            ));
        }
        Ok(Self {
            file,
            next_segment: 80,
            visible_start: 80,
            visible_end: 80,
            parts: Vec::new(),
            checksums: Checksums::default(),
        })
    }

    pub fn next(&mut self) -> Result<Option<Record<'_>>> {
        let Some((attributes, kind, first)) = self.next_segment()? else {
            return Ok(None);
        };
        let start = first.start;
        if attributes & PREDECESSOR != 0 {
            return Err(at(
                start,
                "Segmento con predecesor sin inicio de registro: el primer segmento no puede continuar otro registro. El archivo está dañado o los segmentos están desordenados; usa una copia íntegra",
            ));
        }
        let explicit = attributes & EXPLICIT != 0;
        let encrypted = attributes & ENCRYPTED != 0;
        if encrypted && !(explicit && kind >= 128) {
            return Err(at(
                start,
                "El visor no lee metadatos públicos ni datos de muestra cifrados. Pide una exportación sin cifrado o abre otro archivo",
            ));
        }
        if encrypted && attributes & ENCRYPTION_PACKET == 0 {
            return Err(at(
                start,
                "Falta el paquete de cifrado en el primer segmento. El encabezado cifrado está incompleto; pide una copia íntegra o sin cifrar",
            ));
        }
        self.parts.clear();
        self.parts.push(first);
        let mut successor = attributes & SUCCESSOR != 0;
        while successor {
            let Some((flags, segment_kind, mut part)) = self.next_segment()? else {
                return Err(at(
                    start,
                    "Falta el sucesor del registro segmentado: el archivo termina antes de completarlo. La copia está truncada; vuelve a copiarla completa",
                ));
            };
            if flags & PREDECESSOR == 0
                || (flags ^ attributes) & (EXPLICIT | ENCRYPTED) != 0
                || segment_kind != kind
            {
                return Err(at(
                    part.start,
                    "El sucesor no corresponde al registro segmentado: cambia el tipo, la marca de cifrado o el predecesor. El archivo está dañado o mezcla segmentos; usa una copia íntegra",
                ));
            }
            part.logical_start = self.parts.last().unwrap().logical_end();
            self.parts.push(part);
            successor = flags & SUCCESSOR != 0;
        }
        if explicit && kind == 0 && self.parts.len() != 1 {
            return Err(at(
                start,
                "FILE-HEADER requiere un solo segmento: el encabezado del archivo lógico está partido. Reexporta el DLIS con un encabezado íntegro",
            ));
        }
        Ok(Some(Record {
            file: self.file,
            parts: &self.parts,
            explicit,
            kind,
            encrypted,
        }))
    }

    fn next_segment(&mut self) -> Result<Option<(u8, u8, Segment)>> {
        if self.next_segment == self.visible_end {
            let start = self.visible_end;
            if start == self.file.len() {
                return Ok(None);
            }
            let header = self.file.get(start..start + 4).ok_or_else(|| {
                at(
                    start,
                    &format!(
                        "El archivo termina dentro de la cabecera del registro visible: quedan {} de 4 bytes. La copia está truncada; vuelve a copiarla completa",
                        self.file.len() - start
                    ),
                )
            })?;
            let length = unorm(header);
            if header[2..] != [0xff, 1] {
                return Err(at(
                    start,
                    "Cabecera de registro visible inesperada: se esperaba FF 01 en los bytes 2–3. El archivo no es un DLIS v1.00 o el registro está dañado; abre una copia sin transformar",
                ));
            }
            if !(20..=16_384).contains(&length) {
                return Err(at(
                    start,
                    &format!(
                        "Longitud de registro visible fuera de límites: declara {length} bytes (permitido 20–16384). El registro está dañado; usa una copia íntegra"
                    ),
                ));
            }
            if length > self.file.len() - start {
                return Err(at(
                    start,
                    &format!(
                        "El registro visible declara {length} bytes y solo quedan {} hasta el final del archivo. La copia está truncada; vuelve a copiarla completa",
                        self.file.len() - start
                    ),
                ));
            }
            self.visible_start = start;
            self.next_segment = start + 4;
            self.visible_end = start + length;
        }

        let start = self.next_segment;
        let mut body_start = start + 4;
        let header = self.file[start..self.visible_end]
            .get(..4)
            .ok_or_else(|| {
                at(
                    start,
                    "Cabecera de segmento incompleta: el registro visible termina antes de sus 4 bytes. La copia está truncada o la longitud del registro visible es menor que su contenido",
                )
            })?;
        let length = unorm(header);
        let attributes = header[2];
        let kind = header[3];
        if length < 16 || !length.is_multiple_of(2) {
            return Err(at(
                start,
                &format!(
                    "Longitud de segmento fuera de límites: declara {length} bytes y debe ser par y de al menos 16. El segmento está dañado; usa una copia íntegra"
                ),
            ));
        }
        if length > self.visible_end - start {
            return Err(at(
                start,
                &format!(
                    "El segmento declara {length} bytes y solo quedan {} dentro del registro visible. La copia está truncada o la cabecera está dañada; vuelve a copiarla completa",
                    self.visible_end - start
                ),
            ));
        }
        let end = start + length;
        let mut body_end = end;
        // Separamos el tráiler del contenido antes de interpretar los valores.
        if attributes & TRAILING_LENGTH != 0 {
            body_end -= 2;
            if unorm(&self.file[body_end..end]) != length {
                return Err(at(
                    body_end,
                    "La longitud repetida del segmento no coincide con su cabecera. El segmento está dañado; usa una copia íntegra",
                ));
            }
        }
        if attributes & CHECKSUM != 0 {
            body_end -= 2;
            let stored = unorm(&self.file[body_end..body_end + 2]) as u16;
            self.checksums.present += 1;
            if stored != checksum(&self.file[start..body_end]) {
                self.checksums.mismatched += 1;
            }
        }
        let encrypted = attributes & ENCRYPTED != 0;
        if attributes & ENCRYPTION_PACKET != 0 {
            let packet_length = unorm(&self.file[body_start..]);
            if !encrypted
                || packet_length < 4
                || !packet_length.is_multiple_of(2)
                || packet_length > body_end - body_start
            {
                return Err(at(
                    body_start,
                    "Paquete de cifrado inválido: falta la marca de cifrado o su longitud no cabe en el segmento. Pide una copia íntegra o sin cifrar",
                ));
            }
            body_start += packet_length;
        }
        // RP66 §2.2.2.1: en un cuerpo cifrado el relleno también está cifrado.
        if !encrypted && attributes & PADDING != 0 {
            let pad_count = usize::from(self.file[body_end - 1]);
            if pad_count == 0 || pad_count > body_end - body_start {
                return Err(at(
                    body_end - 1,
                    "Relleno de segmento inválido: el contador no cabe en el cuerpo. El segmento está dañado; usa una copia íntegra",
                ));
            }
            body_end -= pad_count;
        }
        self.next_segment = end;

        Ok(Some((
            attributes,
            kind,
            Segment {
                visible_start: self.visible_start,
                start,
                body: body_start..body_end,
                logical_start: 0,
            },
        )))
    }
}

fn unorm(bytes: &[u8]) -> usize {
    usize::from(u16::from_be_bytes([bytes[0], bytes[1]]))
}

// RP66, apéndice E: suma con acarreo y rotación de 16 bits por cada par.
fn checksum(bytes: &[u8]) -> u16 {
    let mut sum = 0u16;
    for &pair in bytes.as_chunks::<2>().0 {
        let term = u16::from_le_bytes(pair);
        let (low, carry) = sum.overflowing_add(term);
        sum = low.wrapping_add(u16::from(carry)).rotate_left(1);
    }
    sum
}

#[derive(Clone, Copy)]
pub(crate) enum Value<'a> {
    Text(&'a [u8]),
    Unsigned(u32),
    Name(ObjectName<&'a [u8]>),
    ObjectRef {
        kind: &'a [u8],
        name: ObjectName<&'a [u8]>,
    },
    Ignored,
}

#[derive(Clone, Copy)]
pub(crate) struct FieldValue<'a> {
    pub value: Value<'a>,
    pub offset: usize,
}

#[derive(Clone)]
struct Attribute<'a> {
    label: &'a [u8],
    count: usize,
    code: u8,
    values: Vec<FieldValue<'a>>,
}

pub(crate) struct Object<'a> {
    pub start: usize,
    pub name: ObjectName<&'a [u8]>,
    attributes: Vec<Attribute<'a>>,
}

impl<'a> Object<'a> {
    pub fn attribute(&self, label: &str) -> &[FieldValue<'a>] {
        self.attributes
            .iter()
            .find(|attribute| attribute.label == label.as_bytes())
            .map_or(&[], |attribute| attribute.values.as_slice())
    }
}

pub(crate) fn objects<'a>(mut body: Cursor<'a>, expected: &str) -> Result<Vec<Object<'a>>> {
    let start = body.position();
    let named = body.peek().is_some_and(|descriptor| descriptor & 0x08 != 0);
    let actual = body.set_type()?;
    if actual != expected.as_bytes() {
        return Err(at(
            start,
            &format!(
                "El tipo del conjunto no coincide con su cabecera: se esperaba {expected} y llegó {}. El registro contiene otro tipo o está dañado; revisa el archivo o usa otro exportador",
                String::from_utf8_lossy(actual)
            ),
        ));
    }
    if named {
        body.ident()?;
    }

    let mut template = Vec::new();
    while let Some(descriptor) = body.peek().filter(|byte| byte >> 5 != 3) {
        let role = descriptor >> 5;
        if !matches!(role, 1 | 2) {
            return Err(at(
                body.position(),
                "Descriptor de plantilla inesperado: se esperaba un atributo ordinario o invariante. La plantilla del conjunto está dañada; revisa el archivo",
            ));
        }
        let defaults = Attribute {
            label: b"",
            count: 1,
            code: 19,
            values: Vec::new(),
        };
        let attribute = read_attribute(&mut body, &defaults)?;
        if attribute.label.is_empty() {
            return Err(at(
                body.position(),
                "Atributo sin nombre en la plantilla: no se puede asociar su valor con un objeto. Corrige la plantilla en el exportador",
            ));
        }
        if template
            .iter()
            .any(|(previous, _): &(Attribute<'_>, bool)| previous.label == attribute.label)
        {
            return Err(at(
                body.position(),
                "Atributo repetido en la plantilla: cada etiqueta debe aparecer una sola vez. Corrige la plantilla en el exportador",
            ));
        }
        template.push((attribute, role == 2));
    }

    let mut results = Vec::new();
    while body.remaining() > 0 {
        let start = body.position();
        if body.byte()? != 0x70 {
            return Err(at(
                start,
                "Se esperaba un objeto con nombre (0x70) y llegó otro descriptor. El conjunto está dañado o le faltan objetos; revisa el archivo",
            ));
        }
        let name = body.object_name()?;
        if name.id.is_empty() {
            return Err(at(
                body.position(),
                "El identificador del objeto está vacío: no se puede referenciar el objeto. Corrige el nombre en el exportador",
            ));
        }
        let mut attributes = Vec::with_capacity(template.len());
        for (defaults, invariant) in &template {
            if *invariant || body.peek().is_none_or(|byte| byte >> 5 == 3) {
                attributes.push(defaults.clone());
            } else if body.peek() == Some(0) {
                body.byte()?;
            } else if body.peek().is_some_and(|byte| byte >> 4 == 2) {
                attributes.push(read_attribute(&mut body, defaults)?);
            } else {
                return Err(at(
                    body.position(),
                    "Descriptor de atributo inesperado: se esperaba un valor, una ausencia (0x00) o el final del objeto. El objeto está dañado; revisa el archivo",
                ));
            }
        }
        results.push(Object {
            start,
            name,
            attributes,
        });
    }
    Ok(results)
}

fn read_attribute<'a>(body: &mut Cursor<'a>, defaults: &Attribute<'a>) -> Result<Attribute<'a>> {
    let descriptor = body.byte()?;
    let label = if descriptor & 0x10 != 0 {
        body.ident()?
    } else {
        defaults.label
    };
    let count = if descriptor & 0x08 != 0 {
        body.uvari()? as usize
    } else {
        defaults.count
    };
    let code = if descriptor & 0x04 != 0 {
        body.byte()?
    } else {
        defaults.code
    };
    if descriptor & 0x02 != 0 {
        body.ident()?;
    }
    let values = if descriptor & 0x01 != 0 {
        if count > body.remaining() {
            return Err(at(
                body.position(),
                &format!(
                    "Demasiados valores para este atributo: declara {count} y solo quedan {} en el registro. El atributo está truncado o su cuenta está dañada; revisa el archivo",
                    body.remaining()
                ),
            ));
        }
        (0..count)
            .map(|_| {
                let start = body.logical_position();
                let value = read_value(body, code)?;
                let position = match value {
                    Value::Text(text) => body.logical_position() - text.len(),
                    _ => start,
                };
                Ok(FieldValue {
                    value,
                    offset: body.physical_at(position),
                })
            })
            .collect::<Result<_>>()?
    } else if code == defaults.code && count <= defaults.values.len() {
        defaults.values.iter().copied().take(count).collect()
    } else {
        // No atribuir un offset a un valor nulo, implícito o de otro código.
        Vec::new()
    };
    Ok(Attribute {
        label,
        count,
        code,
        values,
    })
}

fn read_value<'a>(body: &mut Cursor<'a>, code: u8) -> Result<Value<'a>> {
    match code {
        15 => return Ok(Value::Unsigned(u32::from(body.byte()?))),
        18 | 22 => return Ok(Value::Unsigned(body.uvari()?)),
        19 | 27 => return Ok(Value::Text(body.ident()?)),
        20 => {
            let count = body.uvari()? as usize;
            return Ok(Value::Text(body.take(count)?));
        }
        23 => return Ok(Value::Name(body.object_name()?)),
        24 | 25 => {
            let kind = body.ident()?;
            let name = body.object_name()?;
            if code == 25 {
                body.ident()?;
                return Ok(Value::Ignored);
            }
            return Ok(Value::ObjectRef { kind, name });
        }
        _ => {}
    }
    let width = fixed_width(code).ok_or_else(|| {
        at(
            body.position(),
            &format!(
                "Código de representación {code} desconocido: no se puede medir el ancho de su valor. Usa un código RP66 estándar o revisa el archivo"
            ),
        )
    })?;
    body.take(width)?;
    Ok(Value::Ignored)
}

pub(crate) fn fixed_width(code: u8) -> Option<usize> {
    Some(match code {
        12 | 15 | 26 => 1,
        1 | 13 | 16 => 2,
        2 | 5 | 6 | 14 | 17 => 4,
        3 | 7 | 10 | 21 => 8,
        4 => 12,
        8 | 11 => 16,
        9 => 24,
        _ => return None,
    })
}
