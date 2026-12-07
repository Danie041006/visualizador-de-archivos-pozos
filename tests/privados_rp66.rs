use std::fs;

use visor_dlis::model::{AxisKind, OpenLog, ReadResult};
use visor_dlis::open_dlis;

fn agregar_segmento(archivo: &mut Vec<u8>, banderas: u8, tipo: u8, cuerpo: &[u8]) {
    let longitud = (cuerpo.len() + 4).max(16).next_multiple_of(2);
    let relleno = longitud - 4 - cuerpo.len();
    archivo.extend(u16::try_from(longitud + 4).unwrap().to_be_bytes());
    archivo.extend([0xff, 0x01]);
    archivo.extend(u16::try_from(longitud).unwrap().to_be_bytes());
    archivo.extend([banderas | u8::from(relleno > 0), tipo]);
    archivo.extend(cuerpo);
    if relleno > 0 {
        archivo.resize(archivo.len() + relleno - 1, 0);
        archivo.push(u8::try_from(relleno).unwrap());
    }
}

fn abrir_fixture(valores_gr: &[f32]) -> ReadResult<Box<dyn OpenLog>> {
    let mut archivo = vec![b' '; 80];
    archivo[..20].copy_from_slice(b"   1V1.00RECORD 8192");
    agregar_segmento(&mut archivo, 0x80, 0, b"\xf0\x0bFILE-HEADER\x70\0\0\x01H");

    // Patrón de src/dlis/tests.rs: paquete de cifrado y cuerpo simulado.
    // El relleno está marcado como cifrado; el último byte no indica su longitud.
    let privado = b"\0\x04\x01\xb8\xff\xff\xff\xff\xff\xff\xff\xff";
    agregar_segmento(&mut archivo, 0x99, 132, privado);

    let mut canales = b"\xf0\x07CHANNEL\
        \x34\x13REPRESENTATION-CODE\x0f\x34\x09DIMENSION\x12\
        \x70\0\0\x01X\x21\x0e\x21\x01\
        \x70\0\0\x02GR\x21\x02\x21"
        .to_vec();
    canales.push(u8::try_from(valores_gr.len()).unwrap());
    agregar_segmento(&mut archivo, 0x80, 3, &canales);

    let grupo = b"\xf0\x05FRAME\x34\x08CHANNELS\x17\x34\x0aINDEX-TYPE\x13\
        \x70\0\0\x01A\x29\x02\0\0\x01X\0\0\x02GR\x21\x04TIME";
    agregar_segmento(&mut archivo, 0x80, 4, grupo);

    let mut fila = b"\0\0\x01A\x01".to_vec(); // Grupo A, FRAMENO 1
    fila.extend(1234_i32.to_be_bytes());
    for valor in valores_gr {
        fila.extend(valor.to_be_bytes());
    }
    agregar_segmento(&mut archivo, 0, 0, &fila);

    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("privado-sintetico.dlis");
    fs::write(&ruta, archivo).unwrap();
    open_dlis(&ruta)
}

#[test]
fn omite_el_registro_privado_cifrado_y_conserva_la_curva_publica() {
    let log = abrir_fixture(&[12.5]).expect("el DLIS conserva una curva pública graficable");
    let catalogo = log.catalog();
    assert_eq!(catalogo.skipped_private_records, 1);
    assert!(catalogo.skipped_frames.is_empty());

    let [grupo] = catalogo.frames.as_slice() else {
        panic!("se esperaba solo el grupo público A");
    };
    assert_eq!(grupo.label, "A");
    assert_eq!(grupo.axis, AxisKind::Time);
    assert_eq!(grupo.row_count, 1);
    let [curva] = grupo.channels.as_slice() else {
        panic!("se esperaba solo la curva pública GR");
    };
    assert_eq!(curva.name, "GR");

    let muestras = log.read_samples(0, 0, 0..1).unwrap();
    let [muestra] = muestras.as_slice() else {
        panic!("se esperaba una muestra pública");
    };
    assert_eq!(
        (muestra.frame_number, muestra.depth, muestra.value),
        (1, 1234.0, 12.5)
    );
}

#[test]
fn identifica_el_grupo_y_la_causa_si_no_quedan_curvas_compatibles() {
    // GR tiene dos componentes: el grupo tiene datos pero ninguna curva escalar.
    let Err(error) = abrir_fixture(&[12.5, 13.5]) else {
        panic!("el lector abrió un DLIS sin curvas escalares compatibles");
    };
    assert_eq!(
        error,
        "Sin grupos graficables. A: El grupo no contiene curvas numéricas escalares compatibles."
    );
}
