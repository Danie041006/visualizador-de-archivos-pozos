use std::path::{Path, PathBuf};

use visor_dlis::open_dlis;
use visor_dlis::petrophysics::{ThoriumPotassiumCheck, VshParameters};
use visor_dlis::session::Session;

fn spectral_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("archivos_dlis")
        .join("iodp-exp390-u1557d")
        .join("390-U1557D_TripleCombo_011PUP.DLIS")
}

#[test]
#[ignore = "requiere el DLIS espectral de IODP en archivos_dlis/"]
fn el_grupo_60b_expone_torio_uranio_y_potasio() {
    let log = open_dlis(&spectral_path()).expect("abrir el DLIS espectral de IODP");
    let catalog = log.catalog();
    assert_eq!(catalog.frames.len(), 5);
    assert_eq!(
        catalog
            .frames
            .iter()
            .map(|frame| frame.row_count)
            .sum::<usize>(),
        8_369
    );
    assert_eq!(catalog.channel_count, 555);

    let frame = catalog
        .frames
        .iter()
        .position(|frame| frame.label == "60B")
        .expect("el grupo 60B");
    let channel = |name: &str| {
        catalog.frames[frame]
            .channels
            .iter()
            .position(|channel| channel.name == name)
            .unwrap_or_else(|| panic!("falta el canal {name}"))
    };
    let (htho, hura, hfk, hsgr, htpr) = (
        channel("HTHO"),
        channel("HURA"),
        channel("HFK"),
        channel("HSGR"),
        channel("HTPR"),
    );
    let spec = &catalog.frames[frame];
    assert_eq!(spec.row_count, 816);
    let vector = spec
        .vector_channels
        .iter()
        .find(|channel| channel.name == "S1SP")
        .expect("el espectro S1SP");
    assert!(!vector.scalar);
    assert_eq!(vector.dimension.iter().product::<usize>(), 254);

    let tracks = spec.spectral_tracks();
    assert_eq!(tracks, [hsgr, htho, hura, hfk]);
    assert_eq!(spec.spectral_corrected_gamma(), Some(channel("HCGR")));
    assert_eq!(spec.spectral_thorium_potassium_ratio(), Some(htpr));
    let pair = spec.spectral_pair().expect("el par Th–K");
    assert_eq!((pair.thorium, pair.potassium), (htho, hfk));

    let mut session = Session::new(log).expect("abrir la sesión");
    session.show_tracks(frame, &tracks, 0, 1).unwrap();
    assert_eq!(session.tracks().len(), 4);
    let thorium = session.read_sample(htho, 1).unwrap().value;
    assert!((thorium - 2.647_491_2).abs() < 1e-5);
    let uranium = session.read_sample(hura, 1).unwrap().value;
    assert!((uranium - 0.860_315_1).abs() < 1e-5);
    let potassium = session.read_sample(hfk, 1).unwrap().value;
    assert!((potassium - 0.011_224_167).abs() < 1e-7);
    let percent = pair.potassium_unit.to_percent(potassium);
    assert!((percent - 1.122_416_742).abs() < 1e-8);
    let ratio = session.read_sample(htpr, 1).unwrap().value;
    assert!((ratio - 2.358_741_8).abs() < 1e-5);
    let check = ThoriumPotassiumCheck::compare(thorium, percent, ratio).unwrap();
    assert!(check.agrees());
    assert!((check.absolute_difference - 2.267_286_269_841_406_5e-8).abs() < 1e-12);

    for row in 1..=session.frame().row_count {
        let th = session.read_sample(htho, row).unwrap().value;
        let k = pair
            .potassium_unit
            .to_percent(session.read_sample(hfk, row).unwrap().value);
        let stored = session.read_sample(htpr, row).unwrap().value;
        let check = ThoriumPotassiumCheck::compare(th, k, stored).unwrap();
        assert!(check.agrees(), "HTPR difiere en la fila {row}");
    }

    for (channel, row, offset, bytes) in [
        (htho, 1, 0x548e3, [0x40, 0x29, 0x70, 0x7f]),
        (hfk, 1, 0x548eb, [0x3c, 0x37, 0xe5, 0x92]),
        (htpr, 1, 0x54943, [0x40, 0x16, 0xf5, 0xa0]),
        (hfk, 816, 0xaff050, [0x3b, 0x4e, 0x2d, 0x3e]),
    ] {
        let card = session.evidence_card_at(channel, row).unwrap();
        let verified = session.verify_card(&card).unwrap();
        assert_eq!((verified.frame, verified.channel), (frame, channel));
        assert_eq!(verified.sample.row, row);
        assert_eq!(verified.sample.evidence.value_offset, offset);
        assert_eq!(verified.sample.evidence.value_bytes, bytes);
    }
    let unit_card = session.unit_card(hfk, &session.read_sample(hfk, 1).unwrap());
    assert!(unit_card.contains("K (%) = HFK × 100"));
    assert!(unit_card.contains("Factor: ×100"));
    assert!(unit_card.contains("1,122416742"));
    assert!(unit_card.contains("3C 37 E5 92"));
    let card = session.evidence_card_at(hfk, 816).unwrap();
    let altered = card.replace("3B 4E 2D 3E", "3B 4E 2D 3F");
    assert_ne!(card, altered);
    assert!(session.verify_card(&altered).is_err());
    let last = session.read_sample(hura, 816).unwrap();
    assert!((last.value - (-0.088_282_212_6)).abs() < 1e-9);
    assert_eq!(last.evidence.value_bytes, [0xbd, 0xb4, 0xcd, 0x4e]);
    assert_eq!(session.selected().row, 1);
    assert_eq!(session.channel().name, "HSGR");

    assert!(session.frame().is_gamma_ray_for_vsh(hsgr));
    assert!(!session.frame().is_gamma_ray_for_vsh(htpr));
    let vsh_params = VshParameters::new(15.0, 120.0, false).unwrap();
    let vsh_passport = session.vsh_card_at(hsgr, 1, vsh_params).unwrap();
    let verified_vsh = session.verify_vsh(&vsh_passport).unwrap();
    let hsgr_1 = session.read_sample(hsgr, 1).unwrap().value;
    assert!((verified_vsh.result - (hsgr_1 - 15.0) / 105.0).abs() < 1e-15);
    assert!(
        session
            .verify_vsh(&vsh_passport.replace("GRmin (gAPI): 15", "GRmin (gAPI): 16"))
            .is_err()
    );
}

#[test]
#[ignore = "requiere el DLIS espectral de IODP en archivos_dlis/"]
fn el_grupo_60b_localiza_las_variantes_de_incertidumbre() {
    let log = open_dlis(&spectral_path()).expect("abrir el DLIS espectral de IODP");
    let spec = log
        .catalog()
        .frames
        .iter()
        .find(|frame| frame.label == "60B")
        .expect("el grupo 60B");
    let channel = |name: &str| {
        spec.channels
            .iter()
            .position(|channel| channel.name == name)
            .unwrap_or_else(|| panic!("falta el canal {name}"))
    };

    let uncertainty = spec
        .spectral_uncertainty()
        .expect("el grupo declara variantes de HSGR y HCGR");
    let standard = uncertainty.standard.expect("variantes de HSGR");
    let computed = uncertainty.computed.expect("variantes de HCGR");
    assert_eq!(
        (standard.central, standard.minus, standard.plus),
        (channel("HSGR"), channel("MSGR"), channel("PSGR"))
    );
    assert_eq!(
        (computed.central, computed.minus, computed.plus),
        (channel("HCGR"), channel("MCGR"), channel("PCGR"))
    );
    assert_eq!(uncertainty.for_central(channel("HSGR")), Some(standard));
    assert_eq!(uncertainty.for_central(channel("HCGR")), Some(computed));
    assert_eq!(uncertainty.for_central(channel("HTHO")), None);
    for pair in [standard, computed] {
        for channel in [pair.central, pair.minus, pair.plus] {
            assert_eq!(
                spec.channels[channel].unit.as_deref(),
                Some("gAPI"),
                "unidad gamma declarada en {}",
                spec.channels[channel].name
            );
        }
    }
}

#[test]
#[ignore = "requiere el DLIS espectral de IODP en archivos_dlis/"]
fn una_fila_de_60b_tiene_valor_central_y_variantes() {
    let log = open_dlis(&spectral_path()).expect("abrir el DLIS espectral de IODP");
    let frame = log
        .catalog()
        .frames
        .iter()
        .position(|frame| frame.label == "60B")
        .expect("el grupo 60B");
    let (hsgr, hcgr) = {
        let spec = &log.catalog().frames[frame];
        (
            spec.channel_by_name("HSGR").expect("HSGR"),
            spec.channel_by_name("HCGR").expect("HCGR"),
        )
    };
    let mut session = Session::new(log).expect("abrir la sesión");
    session.show_tracks(frame, &[hsgr, hcgr], 0, 1).unwrap();
    let uncertainty = session
        .frame()
        .spectral_uncertainty()
        .expect("las variantes del grupo");

    for (central_id, expected) in [
        (hsgr, (34.263_614_7, 30.964_346, 37.562_881)),
        (hcgr, (28.780_748, 18.473_431, 39.088_066)),
    ] {
        let pair = uncertainty
            .for_central(central_id)
            .expect("el par de la curva central");
        let central = session.read_sample(central_id, 1).unwrap();
        let minus = session.read_sample(pair.minus, 1).unwrap();
        let plus = session.read_sample(pair.plus, 1).unwrap();
        for (channel, value, expected) in [
            (central_id, central.value, expected.0),
            (pair.minus, minus.value, expected.1),
            (pair.plus, plus.value, expected.2),
        ] {
            assert!(
                (value - expected).abs() < 1e-5,
                "{} en la fila 1: {value} != {expected}",
                session.frame().channels[channel].name
            );
        }
        assert!(minus.value < central.value && central.value < plus.value);
    }
}
