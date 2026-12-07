//! Formato común de textos y números: offsets hexadecimales, bytes, unidades y
//! redondeo de fichas. Mantener aquí esas reglas evita que cada pantalla invente
//! su propia representación.
use std::fmt::Display;
use std::ops::Range;

use crate::model::ChannelInfo;

pub(crate) const CARD_TITLE: &str = "Ficha de evidencia · Visor DLIS";
pub(crate) const TEXT_SCHEMA_VERSION: &str = "1";

pub fn offset(position: usize) -> String {
    format!("0x{position:X}")
}

/// Ubicación física del primer byte, o todos los intervalos si el campo está partido.
pub fn physical_location(first: usize, parts: &[Range<usize>]) -> String {
    if parts.is_empty() {
        return offset(first);
    }
    parts
        .iter()
        .map(|part| format!("[{}, {})", offset(part.start), offset(part.end)))
        .collect::<Vec<_>>()
        .join(" + ")
}

pub fn hex_bytes(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02X}"))
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn unit_suffix(unit: Option<&str>) -> String {
    unit.map_or_else(String::new, |unit| format!(" {unit}"))
}

pub(crate) fn card_identity(name: impl Display, origin: u32, copy: u8) -> String {
    format!("{name} · origen {origin} · copia {copy}")
}

pub(crate) fn card_representation(channel: &ChannelInfo, width: usize) -> String {
    format!(
        "{} ({:02X}), {width} bytes, posición {} en la fila",
        channel.representation, channel.representation_code, channel.position_in_row
    )
}

pub(crate) fn plain_number(value: f64, precision: usize) -> String {
    let text = format!("{value:.precision$}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn integer(value: usize) -> String {
    group_digits(&value.to_string())
}

fn group_digits(digits: &str) -> String {
    let mut output = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            output.push('.');
        }
        output.push(digit);
    }
    output
}

pub fn decimal(value: f64, precision: usize) -> String {
    if value.is_nan() {
        return "NaN".into();
    }
    let sign = if value.is_sign_negative() && value != 0.0 {
        "−"
    } else {
        ""
    };
    let magnitude = value.abs();
    if magnitude.is_infinite() {
        return format!("{sign}∞");
    }
    if magnitude != 0.0 && !(0.0001..1e8).contains(&magnitude) {
        return format!("{sign}{}", format!("{magnitude:.3e}").replace('.', ","));
    }
    let text = format!("{magnitude:.precision$}");
    let (whole, fraction) = text.split_once('.').unwrap_or((&text, ""));
    let fraction = fraction.trim_end_matches('0');
    let whole = group_digits(whole);
    if fraction.is_empty() {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole},{fraction}")
    }
}

#[cfg(test)]
mod tests {
    use super::{decimal, integer};

    #[test]
    fn muestra_valores_de_la_fila_326() {
        assert_eq!(decimal(-999.25, 4), "−999,25");
        assert_eq!(decimal(3369.6128, 4), "3.369,6128");
        assert_eq!(decimal(29.0, 4), "29");
        assert_eq!(integer(4758), "4.758");
    }
}
