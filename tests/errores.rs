//! Errores accionables del lector con archivos sintéticos pequeños: cada caso
//! comprueba causa, offset o grupo y el siguiente paso, sin depender del corpus.
use std::fs;

use visor_dlis::model::{AxisKind, OpenLog};
use visor_dlis::open_dlis;
use visor_dlis::petrophysics::VshParameters;
use visor_dlis::session::Session;

#[derive(Clone, Copy)]
struct Canal<'a> {
    id: &'a str,
    representacion: Option<u8>,
    dimension: &'a [u8],
    unidad: Option<&'a str>,
}

struct Archivo {
    bytes: Vec<u8>,
    grupo: usize,
    datos: usize,
    codigos: Vec<usize>,
}

fn ident(bytes: &mut Vec<u8>, text: &str) {
    bytes.push(u8::try_from(text.len()).expect("identificador sintético corto"));
    bytes.extend_from_slice(text.as_bytes());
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

/// Añade un registro visible con un solo segmento y devuelve el inicio del cuerpo.
fn segment(file: &mut Vec<u8>, flags: u8, kind: u8, body: &[u8]) -> usize {
    let length = (body.len() + 4).max(16).next_multiple_of(2);
    let padding = length - 4 - body.len();
    file.extend(u16::try_from(length + 4).unwrap().to_be_bytes());
    file.extend([0xff, 0x01]);
    file.extend(u16::try_from(length).unwrap().to_be_bytes());
    file.extend([flags | u8::from(padding > 0), kind]);
    let body_start = file.len();
    file.extend(body);
    if padding > 0 {
        file.resize(file.len() + padding - 1, 0);
        file.push(u8::try_from(padding).unwrap());
    }
    body_start
}

fn base() -> Vec<u8> {
    let mut file = vec![b' '; 80];
    file[..20].copy_from_slice(b"   1V1.00RECORD 8192");
    file
}

fn add_file_header(file: &mut Vec<u8>) {
    segment(file, 0x80, 0, b"\xf0\x0bFILE-HEADER");
}

fn channels(entries: &[Canal<'_>]) -> (Vec<u8>, Vec<usize>) {
    let mut bytes = set(
        "CHANNEL",
        &[
            ("REPRESENTATION-CODE", 15),
            ("DIMENSION", 18),
            ("UNITS", 27),
        ],
    );
    let mut code_offsets = Vec::new();
    for entry in entries {
        bytes.push(0x70);
        name(&mut bytes, entry.id);
        match entry.representacion {
            Some(code) => {
                bytes.push(0x21); // valores presentes con el código de la plantilla
                code_offsets.push(bytes.len());
                bytes.push(code);
            }
            None => bytes.push(0x00), // atributo ausente
        }
        if let [dimension] = entry.dimension {
            bytes.push(0x21);
            bytes.push(*dimension);
        } else {
            bytes.push(0x29); // valores y cuenta explícita
            bytes.push(u8::try_from(entry.dimension.len()).unwrap());
            bytes.extend_from_slice(entry.dimension);
        }
        if let Some(unit) = entry.unidad {
            bytes.push(0x21);
            ident(&mut bytes, unit);
        }
    }
    (bytes, code_offsets)
}

type Grupo<'a> = (&'a str, Option<&'a str>, Option<&'a [&'a str]>);

fn frames(entries: &[Grupo<'_>]) -> Vec<u8> {
    let mut bytes = set("FRAME", &[("CHANNELS", 23), ("INDEX-TYPE", 19)]);
    for &(id, axis, channels) in entries {
        bytes.push(0x70);
        name(&mut bytes, id);
        match channels {
            Some(channels) => {
                bytes.push(0x29); // valores y cuenta explícita
                bytes.push(u8::try_from(channels.len()).unwrap());
                for channel in channels {
                    name(&mut bytes, channel);
                }
            }
            None => bytes.push(0x00), // CHANNELS ausente
        }
        if let Some(axis) = axis {
            bytes.push(0x21);
            ident(&mut bytes, axis);
        }
    }
    bytes
}

fn fdata(frame: &str, values: &[u8]) -> Vec<u8> {
    let mut body = Vec::new();
    name(&mut body, frame);
    body.push(1); // FRAME-NUMBER 1
    body.extend_from_slice(values);
    body
}

fn depth_and_value() -> Vec<u8> {
    let mut values = Vec::new();
    values.extend(1000_i32.to_be_bytes());
    values.extend(42.0_f32.to_be_bytes());
    values
}

fn archivo(
    canales: &[Canal<'_>],
    axis: Option<&str>,
    frame_channels: Option<&[&str]>,
    values: &[u8],
) -> Archivo {
    let mut bytes = base();
    add_file_header(&mut bytes);
    let (channel_body, code_offsets) = channels(canales);
    let channel_start = segment(&mut bytes, 0x80, 3, &channel_body);
    let group_body = frames(&[("A", axis, frame_channels)]);
    let group_start = segment(&mut bytes, 0x80, 4, &group_body);
    let data_start = segment(&mut bytes, 0, 0, &fdata("A", values));
    Archivo {
        bytes,
        grupo: group_start,
        datos: data_start,
        codigos: code_offsets
            .into_iter()
            .map(|offset| channel_start + offset)
            .collect(),
    }
}

fn open(bytes: &[u8]) -> Result<Box<dyn OpenLog>, String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sintetico.dlis");
    fs::write(&path, bytes).unwrap();
    open_dlis(&path)
}

fn open_error(bytes: &[u8], context: &str) -> String {
    match open(bytes) {
        Ok(_) => panic!("se esperaba un error: {context}"),
        Err(error) => error,
    }
}

fn require_error<T>(result: Result<T, String>, context: &str) -> String {
    match result {
        Ok(_) => panic!("se esperaba un error: {context}"),
        Err(error) => error,
    }
}

fn posicion(offset: usize) -> String {
    format!("posición 0x{offset:X}")
}

fn canal<'a>(
    id: &'a str,
    representacion: u8,
    dimension: &'a [u8],
    unidad: Option<&'a str>,
) -> Canal<'a> {
    Canal {
        id,
        representacion: Some(representacion),
        dimension,
        unidad,
    }
}

#[test]
fn distingue_vacio_demasiado_pequeno_y_sin_etiqueta_dlis() {
    let empty = open_error(b"", "archivo vacío");
    assert!(empty.contains("vacío (0 bytes)"), "{empty}");
    assert!(empty.contains(&posicion(0)), "{empty}");
    assert!(empty.contains("Selecciona un DLIS"), "{empty}");

    let small = open_error(b"DLIS", "archivo de 4 bytes");
    assert!(small.contains("mide 4 bytes"), "{small}");
    assert!(small.contains("al menos 80"), "{small}");
    assert!(small.contains(&posicion(4)), "{small}");
    assert!(small.contains("copia está incompleta"), "{small}");

    let foreign = open_error(&[b'x'; 80], "archivo ajeno a DLIS");
    assert!(foreign.contains("V1.00RECORD"), "{foreign}");
    assert!(foreign.contains(&posicion(4)), "{foreign}");
    assert!(foreign.contains("no parece un DLIS"), "{foreign}");
    assert!(foreign.contains("sin envoltorio de cinta"), "{foreign}");
}

#[test]
fn informa_el_offset_y_la_accion_cuando_el_archivo_esta_truncado() {
    let completo = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[1], Some("gAPI")),
        ],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let visible_start = completo.datos - 8; // cabecera visible + cabecera de segmento
    let mut truncado = completo.bytes;
    truncado.truncate(truncado.len() - 2);
    let error = open_error(&truncado, "registro visible truncado");
    assert!(error.contains("La copia está truncada"), "{error}");
    assert!(error.contains("vuelve a copiarla completa"), "{error}");
    assert!(error.contains(&posicion(visible_start)), "{error}");

    let mut cabecera_cortada = base();
    cabecera_cortada.extend([0, 20]); // faltan dos bytes de la cabecera visible
    let error = open_error(&cabecera_cortada, "cabecera visible truncada");
    assert!(
        error.contains("termina dentro de la cabecera del registro visible"),
        "{error}"
    );
    assert!(error.contains(&posicion(80)), "{error}");
}

#[test]
fn exige_la_cabecera_del_archivo_logico_y_la_nombra_por_offset() {
    let mut file = base();
    let (channel_body, _) = channels(&[canal("X", 14, &[1], Some("m"))]);
    let body_start = segment(&mut file, 0x80, 3, &channel_body);
    let error = open_error(&file, "CHANNEL sin FILE-HEADER");
    assert!(
        error.contains("Falta la cabecera del archivo lógico"),
        "{error}"
    );
    assert!(error.contains(&posicion(body_start - 4)), "{error}");
    assert!(error.contains("FILE-HEADER"), "{error}");
    assert!(error.contains("no esté truncada"), "{error}");
}

#[test]
fn identifica_un_fdata_sin_frame_y_su_grupo() {
    let mut file = base();
    add_file_header(&mut file);
    let body_start = segment(&mut file, 0, 0, &fdata("A", &depth_and_value()));
    let error = open_error(&file, "FDATA sin FRAME");
    assert!(
        error.contains("FDATA sin definición FRAME previa"),
        "{error}"
    );
    assert!(error.contains("grupo A"), "{error}");
    assert!(error.contains("antes de su FRAME"), "{error}");
    assert!(error.contains(&posicion(body_start + 4)), "{error}");
}

#[test]
fn explica_un_frame_sin_eje_y_sin_lista_de_canales() {
    let sin_eje = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[1], Some("gAPI")),
        ],
        None,
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let error = open_error(&sin_eje.bytes, "FRAME sin INDEX-TYPE");
    assert!(
        error.contains("El FRAME A no declara INDEX-TYPE"),
        "{error}"
    );
    assert!(error.contains("BOREHOLE-DEPTH o TIME"), "{error}");
    assert!(error.contains(&posicion(sin_eje.grupo - 4)), "{error}");

    let sin_canales = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[1], Some("gAPI")),
        ],
        Some("TIME"),
        Some(&[]),
        &depth_and_value(),
    );
    let error = open_error(&sin_canales.bytes, "FRAME sin CHANNELS");
    assert!(error.contains("FRAME A sin canal de eje"), "{error}");
    assert!(error.contains("CHANNELS está vacía"), "{error}");
    assert!(error.contains(&posicion(sin_canales.grupo - 4)), "{error}");

    let eje_ajeno = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[1], Some("gAPI")),
        ],
        Some("DEPTH"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let error = open_error(&eje_ajeno.bytes, "FRAME con INDEX-TYPE ajeno");
    assert!(
        error.contains("El FRAME A declara INDEX-TYPE DEPTH"),
        "{error}"
    );
    assert!(error.contains("fuera de la cobertura del visor"), "{error}");
    assert!(error.contains(&posicion(eje_ajeno.grupo - 4)), "{error}");
}

#[test]
fn nombra_la_representacion_no_soportada_y_su_offset() {
    let file = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 99, &[1], Some("gAPI")),
        ],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let error = open_error(&file.bytes, "REPRESENTATION-CODE 99");
    assert!(
        error.contains("la representación 99 no está soportada"),
        "{error}"
    );
    assert!(error.contains("FSINGL (2)"), "{error}");
    assert!(error.contains(&posicion(file.codigos[1])), "{error}");

    let sin_codigo = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            Canal {
                id: "GR",
                representacion: None,
                dimension: &[1],
                unidad: Some("gAPI"),
            },
        ],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let error = open_error(&sin_codigo.bytes, "CHANNEL sin REPRESENTATION-CODE");
    assert!(
        error.contains("Canal GR sin código de representación"),
        "{error}"
    );
    assert!(error.contains("Añade REPRESENTATION-CODE"), "{error}");
    assert!(error.contains("posición 0x"), "{error}");
}

#[test]
fn explica_un_grupo_sin_curvas_escalares_sin_perder_el_grupo() {
    let file = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[2], Some("gAPI")),
        ],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let error = open_error(&file.bytes, "GR vectorial sin curvas escalares");
    assert_eq!(
        error,
        "Sin grupos graficables. A: El grupo no contiene curvas numéricas escalares compatibles."
    );
}

#[test]
fn rechaza_update_con_causa_y_siguiente_paso() {
    let mut file = base();
    add_file_header(&mut file);
    let body_start = segment(&mut file, 0x80, 7, &[0x00]);
    let error = open_error(&file, "registro UPDATE");
    assert!(error.contains("El archivo usa UPDATE"), "{error}");
    assert!(error.contains("no aplica cambios de esquema"), "{error}");
    assert!(error.contains("copia consolidada"), "{error}");
    assert!(error.contains(&posicion(body_start - 4)), "{error}");
}

#[test]
fn rechaza_una_fila_fuera_del_rango_con_el_rango_valido() {
    let file = archivo(
        &[
            canal("X", 14, &[1], Some("m")),
            canal("GR", 2, &[1], Some("gAPI")),
        ],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let log = open(&file.bytes).expect("DLIS sintético válido");
    assert_eq!(log.catalog().frames.len(), 1);
    assert_eq!(log.catalog().frames[0].row_count, 1);

    let error = require_error(log.read_samples(0, 0, 1..2), "tramo 1..2");
    assert!(error.contains("El tramo solicitado 1..2"), "{error}");
    assert!(error.contains("grupo A"), "{error}");
    assert!(error.contains("Ajusta el rango a 0..1"), "{error}");

    let error = require_error(log.read_samples(0, 0, 0..2), "tramo 0..2");
    assert!(error.contains("tiene 1 fila (índice 0)"), "{error}");
    assert!(error.contains("Ajusta el rango a 0..1"), "{error}");

    let error = require_error(log.row_bytes(0, 1), "fila 1 de un grupo con una fila");
    assert!(error.contains("La fila solicitada (índice 1)"), "{error}");
    assert!(error.contains("1 fila indexada (índice 0)"), "{error}");

    let error = require_error(log.read_samples(9, 0, 0..1), "grupo inexistente");
    assert!(error.contains("El grupo 9 no existe"), "{error}");
    assert!(error.contains("1 grupo (índice 0)"), "{error}");

    let error = require_error(log.read_samples(0, 9, 0..1), "curva inexistente");
    assert!(
        error.contains("La curva 9 no existe en el grupo A"),
        "{error}"
    );
    assert!(error.contains("1 curva (índice 0)"), "{error}");
}

#[test]
fn la_unidad_ausente_bloquea_vsh_con_un_mensaje_que_nombra_la_unidad() {
    let file = archivo(
        &[canal("X", 14, &[1], Some("m")), canal("GR", 2, &[1], None)],
        Some("TIME"),
        Some(&["X", "GR"]),
        &depth_and_value(),
    );
    let log = open(&file.bytes).expect("DLIS sintético válido");
    let catalogo = log.catalog();
    assert_eq!(catalogo.frames[0].axis, AxisKind::Time);
    assert_eq!(catalogo.frames[0].channels[0].name, "GR");
    assert!(catalogo.frames[0].channels[0].unit.is_none());
    assert!(catalogo.frames[0].channels[0].unit_offset.is_none());

    let session = Session::new(log).expect("sesión sintética");
    let gr = session.frame().channel_by_name("GR").expect("canal GR");
    let parameters = VshParameters::new(20.0, 150.0, false).unwrap();
    let error = require_error(
        session.vsh_card_at(gr, 1, parameters),
        "Vsh con GR sin unidad",
    );
    assert!(error.contains("unidad gAPI o API"), "{error}");
}

#[test]
fn un_archivo_sin_archivos_logicos_dice_donde_falta_el_primero() {
    let error = open_error(&base(), "etiqueta RECORD sin FILE-HEADER");
    assert!(
        error.contains("no contiene ningún archivo lógico"),
        "{error}"
    );
    assert!(error.contains("80 bytes"), "{error}");
    assert!(error.contains(&posicion(80)), "{error}");
    assert!(error.contains("consigue el original completo"), "{error}");
}
