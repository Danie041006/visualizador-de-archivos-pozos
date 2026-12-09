use super::*;
use crate::format::{offset, physical_location};
use crate::session::Session;

fn ident(bytes: &mut Vec<u8>, text: &str) {
    bytes.push(text.len() as u8);
    bytes.extend(text.as_bytes());
}

fn name(bytes: &mut Vec<u8>, text: &str) {
    bytes.extend([0, 0]); // origen y copia
    ident(bytes, text);
}

fn set(kind: &str, attributes: &[(&str, u8)]) -> Vec<u8> {
    let mut bytes = vec![0xf0];
    ident(&mut bytes, kind);
    for &(label, code) in attributes {
        bytes.push(0x34); // descriptor de atributo con etiqueta y representación
        ident(&mut bytes, label);
        bytes.push(code);
    }
    bytes
}

fn segment(file: &mut Vec<u8>, flags: u8, kind: u8, body: &[u8]) -> Range<usize> {
    let length = (body.len() + 4).max(16).next_multiple_of(2);
    let padding = length - 4 - body.len();
    file.extend(((length + 4) as u16).to_be_bytes());
    file.extend([0xff, 0x01]);
    file.extend((length as u16).to_be_bytes());
    file.extend([flags | u8::from(padding > 0), kind]);
    let start = file.len();
    file.extend(body);
    let end = file.len();
    if padding > 0 {
        file.resize(end + padding - 1, 0xcc);
        file.push(padding as u8);
    }
    start..end
}

fn data(frame: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    name(&mut bytes, frame);
    bytes.extend([0x81, 0x23]); // FRAMENO 291
    bytes.extend(1234_i32.to_be_bytes());
    bytes.extend([0x00, 0x02, 0x00, 0x03]); // dos UNORM del canal vectorial
    bytes.extend(12.5_f32.to_be_bytes());
    bytes
}

fn example() -> (Vec<u8>, [Range<usize>; 4]) {
    let mut file = vec![b' '; 80];
    file[..20].copy_from_slice(b"   1V1.00RECORD 8192");
    let mut header = set("FILE-HEADER", &[]);
    header.push(0x70);
    name(&mut header, "H");
    segment(&mut file, 0x80, 0, &header);

    // Cuerpo privado con relleno cifrado: el último byte no es un contador legible.
    let mut private = [0xff; 12];
    private[..4].copy_from_slice(&[0, 4, 0x01, 0xb8]);
    segment(&mut file, 0x99, 132, &private);

    let mut channels = set(
        "CHANNEL",
        &[
            ("REPRESENTATION-CODE", 15),
            ("DIMENSION", 18),
            ("UNITS", 27),
        ],
    );
    for (id, code, count, unit) in [("X", 14, 1, "ms"), ("V", 16, 2, ""), ("GR", 2, 1, "gAPI")] {
        channels.push(0x70);
        name(&mut channels, id);
        channels.extend([0x21, code, 0x21, count, 0x21]);
        ident(&mut channels, unit);
    }
    segment(&mut file, 0xa0, 3, &channels[..13]);
    segment(&mut file, 0xc0, 3, &channels[13..]);

    let mut frames = set("FRAME", &[("CHANNELS", 23), ("INDEX-TYPE", 19)]);
    for (id, axis, channels) in [
        ("A", "TIME", &["X", "V", "GR"][..]),
        ("B", "TIME", &["X", "V", "GR"][..]),
        ("C", "BOREHOLE-DEPTH", &["X", "V", "GR"][..]),
        ("D", "TIME", &["X", "V"][..]),
    ] {
        frames.push(0x70);
        name(&mut frames, id);
        frames.extend([0x29, channels.len() as u8]);
        for channel in channels {
            name(&mut frames, channel);
        }
        frames.push(0x21);
        ident(&mut frames, axis);
    }
    segment(&mut file, 0x80, 4, &frames);

    let row = data("A");
    let ranges = [
        segment(&mut file, 0x20, 0, &row[..5]),
        segment(&mut file, 0x60, 0, &row[5..8]),
        segment(&mut file, 0x60, 0, &row[8..16]),
        segment(&mut file, 0x40, 0, &row[16..]),
    ];
    segment(&mut file, 0, 0, &data("B"));
    segment(&mut file, 0, 0, &data("C"));
    segment(&mut file, 0, 0, &data("D")[..14]);
    (file, ranges)
}

#[test]
fn reconstruye_el_eje_y_valor_sin_inventar_offsets_contiguos() {
    let (bytes, [first, second, third, last]) = example();
    let log = DlisFile::parse("segmentado.dlis".into(), bytes).unwrap();
    assert_eq!(log.catalog().skipped_private_records, 1);
    assert_eq!(log.catalog().skipped_frames[0].label, "D");
    assert_eq!(log.catalog().frames.len(), 3);
    assert!(log.row_bytes(0, 0).unwrap().is_none());
    assert_eq!(log.row_bytes(1, 0).unwrap().unwrap().values.len(), 12);

    let session = Session::new(Box::new(log)).unwrap();
    assert_eq!(session.frame().axis, AxisKind::Time);
    assert_eq!(session.frame().unplotted_channels, 1);
    assert_eq!(session.channel().name, "GR");
    assert_eq!(session.channel().position_in_row, 8);
    let sample = session.selected();
    let evidence = &sample.evidence;
    assert_eq!(sample.frame_number, 291);
    assert_eq!(evidence.frame_number_offset, first.end - 1);
    assert_eq!(sample.depth, 1234.0);
    assert_eq!(sample.value, 12.5);
    assert_eq!(
        evidence.depth_parts,
        [second.start + 1..second.end, third.start..third.start + 2]
    );
    assert_eq!(
        evidence.value_parts,
        [third.end - 2..third.end, last.clone()]
    );
    assert_eq!(evidence.depth_bytes, 1234_i32.to_be_bytes());
    assert_eq!(evidence.value_bytes, 12.5_f32.to_be_bytes());

    let mut visited = Vec::new();
    session
        .visit_values(0, 0..1, |row, x, value| visited.push((row, x, value)))
        .unwrap();
    assert_eq!(visited, [(1, 1234.0, 12.5)]);
    let report = session.exact_matches().unwrap();
    assert_eq!(report.matches.len(), 1);
    assert_eq!(report.matches[0].location.frame, 1);

    let card = session.evidence_card(false);
    assert!(card.contains("Tiempo: 1234 ms"));
    assert!(session.verify_card(&card).is_ok());
    let location = physical_location(evidence.value_offset, &evidence.value_parts);
    assert!(card.contains(&location));
    let missing_part = card.replacen(&location, &offset(evidence.value_offset), 1);
    assert!(session.verify_card(&missing_part).is_err());
    assert!(
        session
            .verify_card(&card.replace("Tiempo:", "Profundidad:"))
            .is_err()
    );
}

#[test]
fn rechaza_un_sucesor_ajeno_al_registro() {
    let (mut bytes, [_, second, _, _]) = example();
    bytes[second.start - 1] = 1; // cambia el tipo del sucesor
    let error = DlisFile::parse("tipo-incorrecto.dlis".into(), bytes)
        .err()
        .unwrap();
    assert!(error.contains("El sucesor no corresponde"));
}

#[test]
fn un_fdata_con_otra_fila_no_altera_el_recuento() {
    let (mut bytes, _) = example();
    let mut row = data("A");
    row.extend(data("A").into_iter().skip(4));
    segment(&mut bytes, 0, 0, &row);
    let error = DlisFile::parse("fila-extra.dlis".into(), bytes)
        .err()
        .unwrap();
    assert!(error.contains("no coinciden con el esquema"));
}

#[test]
fn el_limite_de_archivo_depende_del_ancho_de_puntero() {
    assert_eq!(max_file_bytes(32), 128 * 1024 * 1024);
    assert_eq!(max_file_bytes(64), 512 * 1024 * 1024);
    assert_eq!(
        MAX_FILE_BYTES,
        max_file_bytes(std::mem::size_of::<usize>() * 8)
    );
}
