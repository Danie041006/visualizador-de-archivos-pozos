//! Verificación de fichas y pasaportes. Vuelve a leer el DLIS, compara la
//! evidencia y recalcula el resultado; no confía en el texto pegado.
use crate::format::{
    CARD_TITLE, TEXT_SCHEMA_VERSION, card_identity, card_representation, hex_bytes, integer,
    offset, physical_location, plain_number, unit_suffix,
};
use crate::model::{AxisKind, Catalog, ChannelInfo, FrameInfo, OpenLog, ReadResult, Sample};
use crate::petrophysics::{
    DensityPorosityParameters, FLUID_LABEL, FORMULA, GR_MAX_LABEL, GR_MIN_LABEL, MATRIX_LABEL,
    PASSPORT_TITLE, PERCENT_LABEL, RESULT_LABEL, VSH_CLIP_LABEL, VSH_CLIPPED, VSH_FORMULA,
    VSH_OBSERVATION_NOTE, VSH_PARAMETERS_NOTE, VSH_PASSPORT_TITLE, VSH_PERCENT_LABEL,
    VSH_RESULT_LABEL, VSH_UNCLIPPED, VshParameters,
};
use crate::row::{MAP_TITLE, RowLayout};

pub const MAX_CARD_BYTES: usize = 1024 * 1024;

pub struct VerifiedCard {
    pub frame: usize,
    pub channel: usize,
    pub sample: Sample,
    /// Bytes de valores cotejados en el mapa, si la ficha incluía uno.
    pub row_value_bytes: Option<usize>,
}

pub fn verify_card(log: &dyn OpenLog, text: &str) -> ReadResult<VerifiedCard> {
    let card = Card::parse(text)?;
    let catalog = log.catalog();
    if !catalog.sha256.eq_ignore_ascii_case(card.sha256) {
        return Err("La huella SHA-256 de la ficha no coincide con el DLIS abierto.".into());
    }
    let (frame, metadata) = find_frame(catalog, card.group, card.logical_file)?;
    let (channel, curve) = find_channel(metadata, card.channel)?;
    let row = card.row.index(metadata.row_count)?;
    let [sample]: [Sample; 1] = log
        .read_samples(frame, channel, row..row + 1)?
        .try_into()
        .map_err(|_| "El lector no devolvió una sola muestra para la fila indicada.")?;
    card.check_sample(&sample, metadata, curve)?;
    check_checksums(catalog, card.checksums)?;
    let row_value_bytes = card.check_map(log, frame, curve, &sample)?;
    Ok(VerifiedCard {
        frame,
        channel,
        sample,
        row_value_bytes,
    })
}

pub struct VerifiedDensityPorosity {
    pub frame: usize,
    pub channel: usize,
    pub sample: Sample,
    pub parameters: DensityPorosityParameters,
    pub result: f64,
}

pub struct VerifiedVsh {
    pub frame: usize,
    pub channel: usize,
    pub sample: Sample,
    pub parameters: VshParameters,
    pub raw_result: f64,
    pub result: f64,
}

pub enum VerifiedRecord {
    Card(VerifiedCard),
    DensityPorosity(VerifiedDensityPorosity),
    Vsh(VerifiedVsh),
}

pub fn verify_record(log: &dyn OpenLog, text: &str) -> ReadResult<VerifiedRecord> {
    let title = non_empty_lines(text, "El registro supera 1 MiB.")?.next();
    match title {
        Some(CARD_TITLE) => verify_card(log, text).map(VerifiedRecord::Card),
        Some(PASSPORT_TITLE) => {
            verify_density_porosity(log, text).map(VerifiedRecord::DensityPorosity)
        }
        Some(VSH_PASSPORT_TITLE) => verify_vsh(log, text).map(VerifiedRecord::Vsh),
        _ => Err("El texto debe empezar con el título de una ficha o pasaporte del visor.".into()),
    }
}

struct PassportHeader<'a> {
    sha256: &'a str,
    group: &'a str,
    logical_file: &'a str,
    channel: &'a str,
    representation: &'a str,
    row: RowClaim<'a>,
    axis: AxisKind,
    depth: &'a str,
    value: &'a str,
    record: &'a str,
    checksums: &'a str,
    formula: &'a str,
}

struct DensityPassport<'a> {
    header: PassportHeader<'a>,
    parameters: DensityPorosityParameters,
    result: f64,
    percent: f64,
}

struct VshPassport<'a> {
    header: PassportHeader<'a>,
    parameters: VshParameters,
    result: f64,
    percent: f64,
}

/// Coteja un pasaporte φD contra el archivo abierto y recalcula el resultado.
pub fn verify_density_porosity(
    log: &dyn OpenLog,
    text: &str,
) -> ReadResult<VerifiedDensityPorosity> {
    DensityPassport::parse(text)?.verify(log)
}

/// Coteja un pasaporte Vsh contra el archivo abierto y recalcula el resultado.
pub fn verify_vsh(log: &dyn OpenLog, text: &str) -> ReadResult<VerifiedVsh> {
    VshPassport::parse(text)?.verify(log)
}

fn non_empty_lines<'a>(text: &'a str, max_err: &str) -> ReadResult<impl Iterator<Item = &'a str>> {
    if text.len() > MAX_CARD_BYTES {
        return Err(max_err.to_string());
    }
    Ok(text
        .trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty()))
}

impl<'a> PassportHeader<'a> {
    fn parse(
        lines: &mut impl Iterator<Item = &'a str>,
        expected_title: &str,
        title_error: &str,
    ) -> ReadResult<Self> {
        if lines.next() != Some(expected_title) {
            return Err(title_error.to_string());
        }
        read_version_and_filename(lines)?;
        let mut field = |label| read_field(lines, label);
        let sha256 = field("SHA-256")?;
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(
                "La huella SHA-256 del pasaporte debe tener 64 caracteres hexadecimales.".into(),
            );
        }
        let group = field("Grupo")?;
        let logical_file = field("Archivo lógico")?;
        let channel = field("Curva")?;
        let representation = field("Representación")?;
        let row = RowClaim::parse(field("Fila")?)?;
        let (axis, depth) = match lines.next().and_then(|line| line.split_once(':')) {
            Some(("Profundidad", claim)) => (AxisKind::MeasuredDepth, claim.trim()),
            Some(("Tiempo", claim)) => (AxisKind::Time, claim.trim()),
            _ => return Err("Falta el campo «Profundidad» o «Tiempo».".into()),
        };
        let mut field = |label| read_field(lines, label);
        let value = field("Valor")?;
        let record = field("Registro visible")?;
        let checksums = field("Sumas de control RP66")?;
        let formula = field("Fórmula")?;
        Ok(Self {
            sha256,
            group,
            logical_file,
            channel,
            representation,
            row,
            axis,
            depth,
            value,
            record,
            checksums,
            formula,
        })
    }

    fn verify(
        &self,
        log: &dyn OpenLog,
        value_label: &'static str,
        check_channel: impl FnOnce(&FrameInfo, usize) -> ReadResult<()>,
    ) -> ReadResult<(usize, usize, Sample)> {
        let catalog = log.catalog();
        if !catalog.sha256.eq_ignore_ascii_case(self.sha256) {
            return Err("La huella SHA-256 del pasaporte no coincide con el DLIS abierto.".into());
        }
        let (frame, metadata) = find_frame(catalog, self.group, self.logical_file)?;
        let (channel, curve) = find_channel(metadata, self.channel)?;
        check_channel(metadata, channel)?;
        let index = self.row.index(metadata.row_count)?;
        let [sample]: [Sample; 1] = log
            .read_samples(frame, channel, index..index + 1)?
            .try_into()
            .map_err(|_| "El lector no devolvió una sola muestra para la fila indicada.")?;
        check_passport_sample(self, &sample, metadata, curve, value_label)?;
        check_checksums(catalog, self.checksums)?;
        Ok((frame, channel, sample))
    }
}

impl<'a> DensityPassport<'a> {
    fn parse(text: &'a str) -> ReadResult<Self> {
        let mut lines = non_empty_lines(
            text,
            "El pasaporte supera 1 MiB. Pega un solo pasaporte del visor.",
        )?;
        let header = PassportHeader::parse(
            &mut lines,
            PASSPORT_TITLE,
            "Pega el pasaporte completo, empezando por «Pasaporte de cálculo φD».",
        )?;
        if header.formula != FORMULA {
            return Err("La fórmula del pasaporte no es la fórmula φD esperada.".into());
        }
        let mut field = |label| read_field(&mut lines, label);
        let matrix = parse_number(field(MATRIX_LABEL)?, "la densidad de matriz")?;
        let fluid = parse_number(field(FLUID_LABEL)?, "la densidad del fluido")?;
        let parameters = DensityPorosityParameters::new(matrix, fluid)?;
        let result = parse_number(field(RESULT_LABEL)?, "el resultado φD")?;
        let percent = parse_number(field(PERCENT_LABEL)?, "el resultado φD en porcentaje")?;
        field("Parámetros")?;
        field("Observación local")?;
        if lines.next().is_some() {
            return Err(
                "El pasaporte contiene texto extra después de la observación local.".into(),
            );
        }
        Ok(Self {
            header,
            parameters,
            result,
            percent,
        })
    }

    fn verify(&self, log: &dyn OpenLog) -> ReadResult<VerifiedDensityPorosity> {
        let (frame, channel, sample) =
            self.header
                .verify(log, "Valor de RHOB", check_density_channel)?;
        let recomputed = self.parameters.density_porosity(sample.value);
        if !recomputed.is_finite() {
            return Err("La lectura de RHOB no permite recalcular φD.".into());
        }
        check_recomputed_pair(
            recomputed,
            self.result,
            self.percent,
            "El resultado φD no se reproduce con la lectura y los parámetros del pasaporte.",
        )?;
        Ok(VerifiedDensityPorosity {
            frame,
            channel,
            sample,
            parameters: self.parameters,
            result: recomputed,
        })
    }
}

impl<'a> VshPassport<'a> {
    fn parse(text: &'a str) -> ReadResult<Self> {
        let mut lines = non_empty_lines(
            text,
            "El pasaporte supera 1 MiB. Pega un solo pasaporte del visor.",
        )?;
        let header = PassportHeader::parse(
            &mut lines,
            VSH_PASSPORT_TITLE,
            "Pega el pasaporte completo, empezando por «Pasaporte de cálculo Vsh».",
        )?;
        if header.formula != VSH_FORMULA {
            return Err("La fórmula del pasaporte no es la fórmula Vsh esperada.".into());
        }
        let mut field = |label| read_field(&mut lines, label);
        let gr_min = parse_number(field(GR_MIN_LABEL)?, "GRmin")?;
        let gr_max = parse_number(field(GR_MAX_LABEL)?, "GRmax")?;
        let clip_to_unit = match field(VSH_CLIP_LABEL)? {
            VSH_UNCLIPPED => false,
            VSH_CLIPPED => true,
            _ => {
                return Err(
                    "El campo «Recorte 0–1» debe declarar «sin recorte» o «recortado a 0–1 v/v»."
                        .into(),
                );
            }
        };
        let parameters = VshParameters::new(gr_min, gr_max, clip_to_unit)?;
        let result = parse_number(field(VSH_RESULT_LABEL)?, "el resultado Vsh")?;
        let percent = parse_number(field(VSH_PERCENT_LABEL)?, "el resultado Vsh en porcentaje")?;
        if field("Parámetros")? != VSH_PARAMETERS_NOTE {
            return Err("La nota de parámetros del pasaporte Vsh fue modificada.".into());
        }
        if field("Observación local")? != VSH_OBSERVATION_NOTE {
            return Err("La observación local del pasaporte Vsh fue modificada.".into());
        }
        if lines.next().is_some() {
            return Err(
                "El pasaporte contiene texto extra después de la observación local.".into(),
            );
        }
        Ok(Self {
            header,
            parameters,
            result,
            percent,
        })
    }

    fn verify(&self, log: &dyn OpenLog) -> ReadResult<VerifiedVsh> {
        let (frame, channel, sample) = self.header.verify(log, "Valor de GR", check_vsh_channel)?;
        if !sample.value.is_finite() {
            return Err("La lectura de GR no permite recalcular Vsh.".into());
        }
        let eval = self.parameters.evaluate(sample.value);
        if !eval.value.is_finite() {
            return Err("La lectura de GR no permite recalcular Vsh.".into());
        }
        check_recomputed_pair(
            eval.value,
            self.result,
            self.percent,
            "El resultado Vsh no se reproduce con la lectura y los parámetros del pasaporte.",
        )?;
        Ok(VerifiedVsh {
            frame,
            channel,
            sample,
            parameters: self.parameters,
            raw_result: eval.raw,
            result: eval.value,
        })
    }
}

fn check_density_channel(metadata: &FrameInfo, channel: usize) -> ReadResult<()> {
    if metadata
        .density_neutron_pair()
        .is_none_or(|pair| pair.density != channel)
    {
        return Err(
            "La curva del pasaporte no es el RHOB del par densidad–neutrón del grupo.".into(),
        );
    }
    Ok(())
}

fn check_vsh_channel(metadata: &FrameInfo, channel: usize) -> ReadResult<()> {
    if !metadata.is_gamma_ray_for_vsh(channel) {
        return Err("La curva del pasaporte no es una lectura GR compatible en gAPI o API.".into());
    }
    Ok(())
}

fn check_passport_sample(
    header: &PassportHeader<'_>,
    sample: &Sample,
    frame: &FrameInfo,
    curve: &ChannelInfo,
    value_label: &'static str,
) -> ReadResult<()> {
    if header.axis != frame.axis {
        return Err("El tipo de eje del pasaporte no coincide con el grupo.".into());
    }
    if sample.row != header.row.number || sample.frame_number != header.row.recorded {
        return Err("El número grabado no corresponde a la fila indicada.".into());
    }
    if header.representation != card_representation(curve, sample.evidence.value_bytes.len()) {
        return Err("El tipo, el ancho o la posición de la curva en la fila no coinciden.".into());
    }
    let expected_record = format!(
        "{} · segmento de datos: {}",
        offset(sample.evidence.visible_record_offset),
        offset(sample.evidence.segment_offset)
    );
    if !header.record.eq_ignore_ascii_case(&expected_record) {
        return Err("El registro visible o el segmento de datos no coinciden.".into());
    }
    let depth = Reading {
        label: "Profundidad",
        value: sample.depth,
        unit: frame.depth.unit.as_deref(),
        location: physical_location(sample.evidence.depth_offset, &sample.evidence.depth_parts),
        bytes: &sample.evidence.depth_bytes,
    };
    let value = Reading {
        label: value_label,
        value: sample.value,
        unit: curve.unit.as_deref(),
        location: physical_location(sample.evidence.value_offset, &sample.evidence.value_parts),
        bytes: &sample.evidence.value_bytes,
    };
    depth.check(header.depth, false)?;
    value.check(header.value, false)
}

fn check_recomputed_pair(
    recomputed: f64,
    claimed_result: f64,
    claimed_percent: f64,
    mismatch_message: &str,
) -> ReadResult<()> {
    if (recomputed - claimed_result).abs() > 1e-12 {
        return Err(mismatch_message.into());
    }
    if (recomputed * 100.0 - claimed_percent).abs() > 1e-9 {
        return Err("El resultado porcentual no coincide con el valor recalculado.".into());
    }
    Ok(())
}

fn parse_number(claim: &str, label: &str) -> ReadResult<f64> {
    let value: f64 = claim
        .parse()
        .map_err(|_| format!("No se pudo leer {label} como número."))?;
    if !value.is_finite() {
        return Err(format!("{label} debe ser finito."));
    }
    Ok(value)
}

fn find_frame<'a>(
    catalog: &'a Catalog,
    group: &str,
    logical_file: &str,
) -> ReadResult<(usize, &'a FrameInfo)> {
    catalog
        .frames
        .iter()
        .enumerate()
        .find(|(_, frame)| {
            frame.name == group
                && card_identity(frame.logical_file, frame.origin, frame.copy) == logical_file
        })
        .ok_or_else(|| "El grupo o el archivo lógico del registro no coinciden.".into())
}

fn find_channel<'a>(frame: &'a FrameInfo, identity: &str) -> ReadResult<(usize, &'a ChannelInfo)> {
    frame
        .channels
        .iter()
        .enumerate()
        .find(|(_, channel)| card_identity(&channel.name, channel.origin, channel.copy) == identity)
        .ok_or_else(|| "La curva, su origen o su copia no coinciden con el grupo.".into())
}

fn check_checksums(catalog: &Catalog, checksums: &str) -> ReadResult<()> {
    let present = catalog.checksums.present;
    let mismatched = catalog.checksums.mismatched;
    let expected = format!("{present} presentes; {mismatched} no coinciden");
    let grouped = format!(
        "{} presentes; {} no coinciden",
        integer(present),
        integer(mismatched)
    );
    if checksums != expected && checksums != grouped {
        return Err("El recuento de sumas de control RP66 no coincide.".into());
    }
    Ok(())
}

struct Card<'a> {
    sha256: &'a str,
    group: &'a str,
    logical_file: &'a str,
    channel: &'a str,
    representation: &'a str,
    row: RowClaim<'a>,
    axis: AxisKind,
    depth: &'a str,
    value: &'a str,
    record: &'a str,
    checksums: &'a str,
    map: Option<Vec<&'a str>>,
}

impl<'a> Card<'a> {
    fn parse(text: &'a str) -> ReadResult<Self> {
        let mut lines = non_empty_lines(
            text,
            "La ficha supera 1 MiB. Pega una sola ficha del visor.",
        )?;
        if lines.next() != Some(CARD_TITLE) {
            return Err("Pega la ficha completa, empezando por «Ficha de evidencia».".into());
        }

        read_version_and_filename(&mut lines)?;
        let mut field = |label| read_field(&mut lines, label);
        let sha256 = field("SHA-256")?;
        if sha256.len() != 64 || !sha256.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("La huella SHA-256 debe tener 64 caracteres hexadecimales.".into());
        }
        let group = field("Grupo")?;
        let logical_file = field("Archivo lógico")?;
        let channel = field("Curva")?;
        let representation = field("Representación")?;
        let row = RowClaim::parse(field("Fila")?)?;
        let (axis, depth) = match lines.next().and_then(|line| line.split_once(':')) {
            Some(("Profundidad", claim)) => (AxisKind::MeasuredDepth, claim.trim()),
            Some(("Tiempo", claim)) => (AxisKind::Time, claim.trim()),
            _ => return Err("Falta el campo «Profundidad» o «Tiempo».".into()),
        };
        let mut field = |label| read_field(&mut lines, label);
        let value = field("Valor")?;
        field("Regla de vista")?;
        let record = field("Registro visible")?;
        let checksums = field("Sumas de control RP66")?;
        field("Inspección REA")?;
        field("Observación local")?;
        let map = read_map(lines)?;
        Ok(Self {
            sha256,
            group,
            logical_file,
            channel,
            representation,
            row,
            axis,
            depth,
            value,
            record,
            checksums,
            map,
        })
    }

    fn check_sample(
        &self,
        sample: &Sample,
        frame: &FrameInfo,
        curve: &ChannelInfo,
    ) -> ReadResult<()> {
        let source = &sample.evidence;
        if self.axis != frame.axis {
            return Err("El tipo de eje de la ficha no coincide con el grupo.".into());
        }
        if sample.row != self.row.number || sample.frame_number != self.row.recorded {
            return Err("El número grabado no corresponde a la fila indicada.".into());
        }
        if self.representation != card_representation(curve, source.value_bytes.len()) {
            return Err(
                "El tipo, el ancho o la posición de la curva en la fila no coinciden.".into(),
            );
        }
        let expected_record = format!(
            "{} · segmento de datos: {}",
            offset(source.visible_record_offset),
            offset(source.segment_offset)
        );
        if !self.record.eq_ignore_ascii_case(&expected_record) {
            return Err("El registro visible o el segmento de datos no coinciden.".into());
        }
        let depth = Reading {
            label: frame.axis.label(),
            value: sample.depth,
            unit: frame.depth.unit.as_deref(),
            location: physical_location(source.depth_offset, &source.depth_parts),
            bytes: &source.depth_bytes,
        };
        let value = Reading {
            label: "Valor de la curva",
            value: sample.value,
            unit: curve.unit.as_deref(),
            location: physical_location(source.value_offset, &source.value_parts),
            bytes: &source.value_bytes,
        };
        depth.check(self.depth, self.map.is_some())?;
        value.check(self.value, self.map.is_some())
    }

    fn check_map(
        &self,
        log: &dyn OpenLog,
        frame: usize,
        curve: &ChannelInfo,
        sample: &Sample,
    ) -> ReadResult<Option<usize>> {
        let Some(lines) = &self.map else {
            return Ok(None);
        };
        let bytes = log
            .row_bytes(frame, sample.row - 1)?
            .ok_or("El lector no puede cotejar el bloque continuo que declara el mapa.")?;
        let layout = RowLayout::from_bytes(bytes, &log.catalog().frames[frame], curve, sample)?;
        compare_map(lines, &layout.to_string())?;
        Ok(Some(layout.bytes.values.len()))
    }
}

struct RowClaim<'a> {
    number: usize,
    total: &'a str,
    recorded: u32,
}

impl<'a> RowClaim<'a> {
    fn parse(line: &'a str) -> ReadResult<Self> {
        let invalid = "No se pudo leer la fila y su número grabado en la ficha.";
        let (position, rest) = line.split_once(" de ").ok_or(invalid)?;
        let (total, recorded) = rest.split_once(" · número grabado ").ok_or(invalid)?;
        Ok(Self {
            number: position.parse().map_err(|_| invalid)?,
            total,
            recorded: recorded.parse().map_err(|_| invalid)?,
        })
    }

    fn index(&self, row_count: usize) -> ReadResult<usize> {
        if self.total != row_count.to_string() && self.total != integer(row_count) {
            return Err("La cantidad de filas indicada no coincide con el grupo.".into());
        }
        if !(1..=row_count).contains(&self.number) {
            return Err(format!("La fila {} está fuera del grupo.", self.number));
        }
        Ok(self.number - 1)
    }
}

struct Reading<'a> {
    label: &'static str,
    value: f64,
    unit: Option<&'a str>,
    location: String,
    bytes: &'a [u8],
}

impl Reading<'_> {
    fn check(&self, claim: &str, full_map: bool) -> ReadResult<()> {
        let invalid = || format!("La ficha tiene un campo incompleto: {}.", self.label);
        let (reading, physical) = claim.rsplit_once(" (bytes ").ok_or_else(invalid)?;
        let (bytes, position) = physical
            .strip_suffix(')')
            .and_then(|line| line.rsplit_once(" en "))
            .ok_or_else(invalid)?;
        if !position.eq_ignore_ascii_case(&self.location) {
            return Err(format!(
                "{}: el offset debe ser {}.",
                self.label, self.location
            ));
        }
        let expected_bytes = hex_bytes(self.bytes);
        if !bytes.eq_ignore_ascii_case(&expected_bytes) {
            return Err(format!(
                "{}: los bytes en {} no coinciden. El archivo contiene {expected_bytes}.",
                self.label, self.location
            ));
        }
        if !self.matches_printed_value(reading, full_map) {
            return Err(format!(
                "{}: el número o la unidad impresos no coinciden.",
                self.label
            ));
        }
        Ok(())
    }

    fn matches_printed_value(&self, printed: &str, full_map: bool) -> bool {
        let unit = unit_suffix(self.unit);
        let Some(number) = printed.strip_suffix(&unit) else {
            return false;
        };
        number == plain_number(self.value, 6)
            || (!full_map
                && (number == plain_number(self.value, 4) || number == self.value.to_string()))
    }
}

fn read_field<'a>(lines: &mut impl Iterator<Item = &'a str>, label: &str) -> ReadResult<&'a str> {
    let field = lines.next().and_then(|line| line.split_once(':'));
    match field {
        Some((name, value)) if name == label && !value.trim().is_empty() => Ok(value.trim()),
        _ => Err(format!("Falta el campo «{label}» o está fuera de lugar.")),
    }
}

fn read_version_and_filename<'a>(lines: &mut impl Iterator<Item = &'a str>) -> ReadResult<()> {
    let mut lines = lines.peekable();
    if lines
        .peek()
        .is_some_and(|line| line.starts_with("Versión:"))
    {
        let version = read_field(&mut lines, "Versión")?;
        if version != TEXT_SCHEMA_VERSION {
            return Err(format!(
                "La versión {version} del registro no está soportada."
            ));
        }
    }
    read_field(&mut lines, "Archivo")?;
    Ok(())
}

fn read_map<'a>(mut lines: impl Iterator<Item = &'a str>) -> ReadResult<Option<Vec<&'a str>>> {
    match lines.next() {
        Some(MAP_TITLE) => Ok(Some(lines.collect())),
        None => Ok(None),
        Some(line)
            if (line.starts_with("Mapa de fila: ")
                || line.starts_with("Mapa de fila no disponible: "))
                && lines.next().is_none() =>
        {
            Ok(None)
        }
        _ => Err("La ficha contiene texto extra o un mapa de fila incompleto.".into()),
    }
}

fn compare_map(lines: &[&str], expected_map: &str) -> ReadResult<()> {
    let expected = expected_map.lines().skip(1).map(str::trim);
    let mut actual = lines.iter().copied();
    for (index, line) in expected.enumerate() {
        if actual.next() != Some(line) {
            return Err(format!(
                "El mapa no coincide con el DLIS en la línea {}.",
                index + 2
            ));
        }
    }
    if actual.next().is_some() {
        return Err("El mapa de la ficha contiene líneas adicionales.".into());
    }
    Ok(())
}
