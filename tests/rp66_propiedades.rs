use std::fmt::Arguments;
use std::fs;
use std::panic::{catch_unwind, resume_unwind};

use visor_dlis::open_dlis;

const CANALES: &[u8] = b"\xf0\x07CHANNEL\
    \x34\x13REPRESENTATION-CODE\x0f\
    \x34\x09DIMENSION\x12\
    \x70\x00\x00\x01X\x21\x0e\x21\x01\
    \x70\x00\x00\x02GR\x21\x02\x21\x01";

fn agregar_segmento(archivo: &mut Vec<u8>, banderas: u8, tipo: u8, cuerpo: &[u8]) {
    let longitud = (cuerpo.len() + 4).max(16).next_multiple_of(2);
    let relleno = longitud - 4 - cuerpo.len();
    // Un segmento por registro visible. El último byte de relleno lleva su longitud.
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

fn archivo_sintetico(canales: &[u8]) -> Vec<u8> {
    let mut archivo = vec![b' '; 80];
    archivo[..20].copy_from_slice(b"   1V1.00RECORD 8192");
    agregar_segmento(&mut archivo, 0x80, 0, b"\xf0\x0bFILE-HEADER\x70\0\0\x01H");

    // La plantilla CHANNEL cruza registros visibles cuando alcanza el primer atributo.
    let corte = 13;
    if canales.len() > corte {
        agregar_segmento(&mut archivo, 0xa0, 3, &canales[..corte]);
        agregar_segmento(&mut archivo, 0xc0, 3, &canales[corte..]);
    } else {
        agregar_segmento(&mut archivo, 0x80, 3, canales);
    }

    let grupo = b"\xf0\x05FRAME\x34\x08CHANNELS\x17\x34\x0aINDEX-TYPE\x13\
        \x70\0\0\x01A\x29\x02\0\0\x01X\0\0\x02GR\x21\x04TIME";
    agregar_segmento(&mut archivo, 0x80, 4, grupo);

    // Fila 1 del grupo A: índice SLONG y curva FSINGL, con el índice partido.
    let fila = b"\0\0\x01A\x01\0\0\x04\xd2\x41\x48\0\0";
    agregar_segmento(&mut archivo, 0x20, 0, &fila[..7]);
    agregar_segmento(&mut archivo, 0x40, 0, &fila[7..]);
    archivo
}

#[test]
fn open_dlis_devuelve_result_sin_panic_con_entradas_sinteticas() {
    let dir = tempfile::tempdir().unwrap();
    let ruta = dir.path().join("sintetico.dlis");
    let abrir = |bytes: &[u8], caso: Arguments<'_>| {
        fs::write(&ruta, bytes).unwrap();
        match catch_unwind(|| open_dlis(&ruta)) {
            Ok(resultado) => resultado,
            Err(panic) => {
                eprintln!("open_dlis hizo panic: {caso}");
                resume_unwind(panic);
            }
        }
    };

    let original = archivo_sintetico(CANALES);
    let control = abrir(&original, format_args!("control íntegro")).expect("DLIS sintético válido");
    assert_eq!(control.catalog().frames.len(), 1);
    assert_eq!(control.catalog().frames[0].row_count, 1);

    // Presupuesto fijo: tres cambios de un bit por byte y un caso por prefijo propio.
    let mut variacion = original.clone();
    for (posicion, byte) in original.iter().copied().enumerate() {
        let _ = abrir(&original[..posicion], format_args!("EOF en {posicion}"));
        for mascara in [0x01, 0x40, 0x80] {
            variacion[posicion] = byte ^ mascara;
            let _ = abrir(
                &variacion,
                format_args!("byte {posicion}, máscara {mascara:#04x}"),
            );
        }
        variacion[posicion] = byte;
    }

    // Al mantener completas las cabeceras físicas, el lector llega al cursor de atributos.
    for longitud in 0..CANALES.len() {
        let _ = abrir(
            &archivo_sintetico(&CANALES[..longitud]),
            format_args!("cuerpo CHANNEL de {longitud} bytes"),
        );
    }
}
