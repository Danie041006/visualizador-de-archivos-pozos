use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use visor_dlis::batch::verify_batch;
use visor_dlis::export::{verify_curve_csv, verify_vsh_csv};
use visor_dlis::model::NeutronUnit;
use visor_dlis::petrophysics::{DensityPorosityParameters, VshParameters};
use visor_dlis::{open_dlis, row::RowLayout, session::Session};

fn original_path() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let name = "1API_0001__PR_1API_0001__PR.dlis";
    let corpus = root.join("archivos_dlis").join(name);
    if corpus.is_file() {
        corpus
    } else {
        root.join(name)
    }
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn gr_de_comcen_008_conserva_valor_y_posicion_fisica() {
    let path = original_path();
    let log = open_dlis(&path).expect("abrir el DLIS original");
    let catalog = log.catalog();
    assert_eq!(catalog.logical_files, 47);
    assert_eq!(catalog.frames.len(), 47);
    assert_eq!(catalog.channel_count, 302);
    assert_eq!(
        catalog
            .frames
            .iter()
            .map(|frame| frame.row_count)
            .sum::<usize>(),
        309_661
    );
    assert_eq!(catalog.checksums.present, 309_990);
    assert_eq!(catalog.checksums.mismatched, 309_990);

    let mut session = Session::new(log).unwrap();
    let case = session
        .case_study()
        .expect("huella y grupo del caso revisado");
    assert_eq!(session.frame().label, "COMCEN.008");
    assert_eq!(session.frame().depth.unit.as_deref(), Some("m"));
    assert_eq!(session.channel().unit.as_deref(), Some("gAPI"));
    assert_eq!(session.channel().representation, "FSINGL");
    assert_eq!(session.channel().code_offset, 0x10B9D94);
    assert_eq!(session.channel().unit_offset, Some(0x10B9D99));

    session.show(case.frame, case.channel, case.row).unwrap();
    let sample = session.selected();
    assert_eq!(sample.frame_number, 326);
    assert!((sample.depth - 3369.6128).abs() < 1e-9);
    assert_eq!(sample.value, -999.25);
    assert!(session.possible_gap(sample));
    assert_eq!(sample.evidence.visible_record_offset, 0x10C3764);
    assert_eq!(sample.evidence.segment_offset, 0x10C3768);
    assert_eq!(sample.evidence.frame_number_offset, 0x10C3799);
    assert_eq!(sample.evidence.depth_offset, 0x10C379B);
    assert_eq!(sample.evidence.value_offset, 0x10C37A7);
    assert_eq!(sample.evidence.value_bytes, [0xC4, 0x79, 0xD0, 0x00]);
    let card = session.evidence_card(false);
    assert!(
        card.contains("SHA-256: 0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6")
    );
    assert!(card.contains("Valor: -999.25 gAPI (bytes C4 79 D0 00 en 0x10C37A7)"));
    assert!(card.contains(
        "Regla de vista: posible hueco en esta huella; la pista omite el valor de la escala"
    ));
    assert!(card.contains(
        "Inspección REA: ev_6715dd110c05244cd31da71a538c21fc7df5acf2236beb5a1466c2c33d972b84"
    ));
    assert!(card.contains("> +12 | 0x10C37A7 | GR [0,1] | FSINGL (02) | C4 79 D0 00"));

    let mut original = File::open(&path).unwrap();
    let row = session.row_layout().unwrap().unwrap();
    assert_eq!(row.bytes.frame_number, [0x81, 0x46]);
    assert_eq!(row.bytes.values.len(), 60);
    assert_eq!(row.fields.len(), 14);
    assert!(
        row.fields
            .iter()
            .skip(1)
            .all(|field| field.bytes == [0xC4, 0x79, 0xD0, 0x00])
    );
    assert_layout_matches_file(&mut original, &row);

    original
        .seek(SeekFrom::Start(sample.evidence.value_offset as u64))
        .unwrap();
    let mut raw = [0; 4];
    original.read_exact(&mut raw).unwrap();
    assert_eq!(sample.evidence.value_bytes, raw);
    let near = |number| {
        session
            .samples()
            .iter()
            .find(|sample| sample.row == number)
            .unwrap()
    };
    assert_eq!(near(325).value, 29.0);
    assert!((near(327).value - 28.9).abs() < 1e-5);

    let frames = &session.catalog().frames;
    let other = frames
        .iter()
        .position(|frame| frame.label == "COMCEN.011")
        .unwrap();
    let other_gr = frames[other]
        .channels
        .iter()
        .position(|channel| channel.name == "GR")
        .unwrap();
    session.show(other, other_gr, 326).unwrap();
    assert_eq!(session.selected().value, -999.25);
    assert!(!session.possible_gap(session.selected()));
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn comcen_010_expone_densidad_y_neutron_para_el_cruce() {
    let path = original_path();
    let log = open_dlis(&path).unwrap();
    let catalog = log.catalog();
    let frame = catalog
        .frames
        .iter()
        .position(|frame| frame.label == "COMCEN.010")
        .expect("el grupo COMCEN.010");
    let spec = &catalog.frames[frame];
    assert_eq!(spec.logical_file, 9);
    assert_eq!(spec.row_count, 585);
    let pair = spec
        .density_neutron_pair()
        .expect("el par RHOB–NPHI del grupo");
    assert_eq!(spec.channels[pair.density].name, "RHOB");
    assert_eq!(spec.channels[pair.density].unit.as_deref(), Some("g/cm3"));
    assert!(spec.channels[pair.density].scalar);
    assert_eq!(spec.channels[pair.density].dimension, [1]);

    assert_eq!(spec.channels[pair.neutron].name, "NPHI");
    assert_eq!(spec.channels[pair.neutron].unit.as_deref(), Some("%LS"));
    assert_eq!(pair.neutron_unit, NeutronUnit::Percent);
    let combo = spec
        .triple_combo_tracks()
        .expect("la plantilla GR, RHOB y NPHI del grupo");
    assert_eq!(
        combo.map(|channel| spec.channels[channel].name.as_str()),
        ["GR", "RHOB", "NPHI"]
    );
    let without_pair = catalog
        .frames
        .iter()
        .find(|frame| frame.label == "COMCEN.008")
        .unwrap();
    assert!(without_pair.density_neutron_pair().is_none());

    let mut session = Session::new(log).unwrap();
    let (example, channels) = session.density_example().expect("atajo del caso");
    assert_eq!((example, channels), (frame, [pair.density, pair.neutron]));
    session.show_tracks(example, &channels, 0, 1).unwrap();
    let density = session.read_sample(pair.density, 1).unwrap();
    let neutron = session.read_sample(pair.neutron, 1).unwrap();
    assert!((density.value - 2.482_999_802).abs() < 1e-9);
    assert!((neutron.value - 12.069_999_695).abs() < 1e-8);
    assert_eq!(density.evidence.value_offset, 0x11A4A26);
    assert_eq!(density.evidence.value_bytes, [0x40, 0x1E, 0xE9, 0x78]);
    assert_eq!(neutron.evidence.value_offset, 0x11A4A2E);
    assert_eq!(neutron.evidence.value_bytes, [0x41, 0x41, 0x1E, 0xB8]);
    let card = session.evidence_card_at(pair.neutron, 1).unwrap();
    assert!(card.contains("Valor: 12.07 %LS (bytes 41 41 1E B8 en 0x11A4A2E)"));
    let verified = session.verify_card(&card).unwrap();
    assert_eq!((verified.frame, verified.channel), (frame, pair.neutron));
    assert!(
        session
            .verify_card(&card.replace("41 41 1E B8", "41 41 1E B9"))
            .is_err()
    );

    let crossover = session.read_sample(pair.density, 307).unwrap();
    assert!((crossover.value - 2.501_999_855).abs() < 1e-9);
    assert_eq!(crossover.evidence.value_offset, 0x11AC7DD);

    let parameters = DensityPorosityParameters::new(2.71, 1.0).unwrap();
    let expected = parameters.density_porosity(crossover.value);
    let passport = session
        .density_porosity_card_at(307, parameters)
        .expect("pasaporte φD de la fila 307");
    assert!(passport.starts_with("Pasaporte de cálculo φD"));
    assert!(passport.contains("Fórmula: φD = (ρma − RHOB) / (ρma − ρf)"));
    assert!(passport.contains("Matriz ρma (g/cm3): 2.71"));
    assert!(passport.contains("Fluido ρf (g/cm3): 1"));
    assert!(passport.contains(&format!("Resultado φD (v/v): {expected}")));
    assert!(passport.contains(&format!("Resultado φD (%): {}", expected * 100.0)));
    assert!(passport.contains(&format!(
        "Valor: {} g/cm3 (bytes 40 20 20 C4 en 0x11AC7DD)",
        crossover.value
    )));
    let verified = session
        .verify_density_porosity(&passport)
        .expect("cotejo del pasaporte φD");
    assert_eq!((verified.frame, verified.channel), (frame, pair.density));
    assert_eq!(verified.sample.value, crossover.value);
    assert!((verified.result - expected).abs() < 1e-15);

    let altered_result = passport.replace(
        &format!("Resultado φD (v/v): {expected}"),
        &format!("Resultado φD (v/v): {}", expected + 0.01),
    );
    assert!(session.verify_density_porosity(&altered_result).is_err());
    assert!(
        session
            .verify_density_porosity(
                &passport.replace("Matriz ρma (g/cm3): 2.71", "Matriz ρma (g/cm3): 2.72")
            )
            .is_err()
    );
    assert!(
        session
            .verify_density_porosity(&passport.replace("40 20 20 C4", "40 20 20 C5"))
            .is_err()
    );
    assert!(
        session
            .verify_density_porosity(&passport.replace(
                "Fórmula: φD = (ρma − RHOB) / (ρma − ρf)",
                "Fórmula: φD = RHOB / ρma"
            ))
            .is_err()
    );
    assert!(
        session
            .verify_density_porosity(&passport.replace(
                "Curva: RHOB · origen 0 · copia 1",
                "Curva: NPHI · origen 0 · copia 1"
            ))
            .is_err()
    );
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn comcen_010_y_008_calculan_vsh_con_pasaporte_verificable() {
    let path = original_path();
    let log = open_dlis(&path).unwrap();
    let mut session = Session::new(log).unwrap();

    // COMCEN.001 / GR no declara unidad: no debe habilitar Vsh a ciegas.
    let (colab_frame, colab_channels) = session.colab_example().unwrap();
    session.show(colab_frame, colab_channels[0], 1).unwrap();
    assert!(!session.frame().is_gamma_ray_for_vsh(colab_channels[0]));
    let unitless_params = VshParameters::new(20.0, 150.0, false).unwrap();
    assert!(
        session
            .vsh_card_at(colab_channels[0], 1, unitless_params)
            .is_err()
    );

    // COMCEN.010 / lógico 9: tramo con GR finito en gAPI (fila 307 y fila 1 fuera de 0-1).
    let (frame, _) = session.density_example().unwrap();
    let gr = session.catalog().frames[frame]
        .channel_by_name("GR")
        .expect("canal GR en COMCEN.010");
    session.show(frame, gr, 307).unwrap();
    assert!(session.frame().is_gamma_ray_for_vsh(gr));

    let sample_307 = session.read_sample(gr, 307).unwrap();
    assert_eq!(sample_307.evidence.value_offset, 0x11AC7CD);
    assert_eq!(sample_307.evidence.value_bytes, [0x41, 0xCB, 0x33, 0x32]);
    let expected_307 = (sample_307.value - 20.0) / (150.0 - 20.0);
    assert!((expected_307 - 0.041_538_443_932_166_46).abs() < 1e-15);

    let passport = session.vsh_card_at(gr, 307, unitless_params).unwrap();
    assert!(passport.starts_with("Pasaporte de cálculo Vsh"));
    assert!(passport.contains("Fórmula: Vsh = (GR − GRmin) / (GRmax − GRmin)"));
    assert!(passport.contains("GRmin (gAPI): 20"));
    assert!(passport.contains("GRmax (gAPI): 150"));
    assert!(passport.contains("Recorte 0–1: sin recorte"));
    assert!(passport.contains(&format!("Resultado Vsh (v/v): {expected_307}")));
    let verified = session.verify_vsh(&passport).unwrap();
    assert_eq!((verified.frame, verified.channel), (frame, gr));
    assert!((verified.result - expected_307).abs() < 1e-15);

    // Rechaza alteraciones en resultado, parámetro, fórmula, curva, offset y byte.
    for altered in [
        passport.replace(
            &format!("Resultado Vsh (v/v): {expected_307}"),
            &format!("Resultado Vsh (v/v): {}", expected_307 + 0.05),
        ),
        passport.replace("GRmin (gAPI): 20", "GRmin (gAPI): 25"),
        passport.replace("GRmax (gAPI): 150", "GRmax (gAPI): 140"),
        passport.replace(
            "Fórmula: Vsh = (GR − GRmin) / (GRmax − GRmin)",
            "Fórmula: Vsh = GR / GRmax",
        ),
        passport.replace(
            "Curva: GR · origen 0 · copia 1",
            "Curva: CALI · origen 0 · copia 1",
        ),
        passport.replace("0x11AC7CD", "0x11AC7CE"),
        passport.replace("41 CB 33 32", "41 CB 33 33"),
    ] {
        assert!(session.verify_vsh(&altered).is_err(), "{altered}");
    }

    // Fila 1 de COMCEN.010 excede GRmax (168,3 gAPI): se conserva sin recortar y también admite recorte explícito.
    let sample_1 = session.read_sample(gr, 1).unwrap();
    assert_eq!(sample_1.evidence.value_offset, 0x11A4A16);
    assert_eq!(sample_1.evidence.value_bytes, [0x43, 0x28, 0x4C, 0xCC]);
    let raw_1 = (sample_1.value - 20.0) / 130.0;
    assert!(raw_1 > 1.0);
    let unclipped_1 = session.vsh_card_at(gr, 1, unitless_params).unwrap();
    assert!(unclipped_1.contains(&format!("Resultado Vsh (v/v): {raw_1}")));
    assert!(session.verify_vsh(&unclipped_1).is_ok());
    assert!(
        session
            .verify_vsh(&unclipped_1.replace(
                "Recorte 0–1: sin recorte",
                "Recorte 0–1: recortado a 0–1 v/v"
            ))
            .is_err()
    );

    let clipped_params = VshParameters::new(20.0, 150.0, true).unwrap();
    let clipped_1 = session.vsh_card_at(gr, 1, clipped_params).unwrap();
    assert!(clipped_1.contains("Recorte 0–1: recortado a 0–1 v/v"));
    assert!(clipped_1.contains("Resultado Vsh (v/v): 1"));
    assert!(
        session
            .verify_vsh(&clipped_1.replace(
                "Recorte 0–1: recortado a 0–1 v/v",
                "Recorte 0–1: sin recorte"
            ))
            .is_err()
    );
    let verified_clipped = session.verify_vsh(&clipped_1).unwrap();
    assert_eq!(verified_clipped.result, 1.0);
    assert!((verified_clipped.raw_result - raw_1).abs() < 1e-15);

    // Cuenta las 65 filas con GR = 0 (< 0 v/v) y las filas > 1 sin ocultarlas.
    let summary = session.vsh_summary(gr, unitless_params).unwrap();
    assert_eq!(summary.total_rows, 585);
    assert_eq!(summary.non_finite, 0);
    assert_eq!(summary.below_zero, 65);
    assert!(summary.above_one > 0);

    // En COMCEN.008, la fila 325 es GR finito (29,0 gAPI) y las 3 filas con -999,25 quedan contadas en below_zero.
    let case = session.case_study().unwrap();
    session.show(case.frame, case.channel, 325).unwrap();
    let p_325 = session
        .vsh_card_at(case.channel, 325, unitless_params)
        .unwrap();
    let v_325 = session.verify_vsh(&p_325).unwrap();
    assert!((v_325.result - (29.0 - 20.0) / 130.0).abs() < 1e-15);
    let summary_008 = session.vsh_summary(case.channel, unitless_params).unwrap();
    assert_eq!(summary_008.total_rows, 4758);
    assert!(summary_008.below_zero >= 3);
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn exporta_vsh_y_coteja_todas_las_filas_sin_sobrescribir() {
    let original = original_path();
    let log = || open_dlis(&original).unwrap();
    let mut session = Session::new(log()).unwrap();
    let (frame, _) = session.density_example().unwrap();
    let gr = session.catalog().frames[frame]
        .channel_by_name("GR")
        .unwrap();
    session.show(frame, gr, 307).unwrap();
    let export = session
        .vsh_export(VshParameters::new(20.0, 150.0, false).unwrap())
        .unwrap();
    let case = session.case_study().unwrap();
    session.show(case.frame, case.channel, case.row).unwrap();

    let dir = tempfile::tempdir().unwrap();
    let csv = dir.path().join("vsh.csv");
    assert_eq!(export.save(&csv).unwrap(), 585);
    assert_eq!(verify_vsh_csv(log(), &csv).unwrap(), 585);
    let content = std::fs::read_to_string(&csv).unwrap();
    assert!(content.contains("0.04153844393216646"));
    assert!(content.contains("41 CB 33 32"));
    assert!(content.contains("[0x11AC7CD, 0x11AC7D1)"));
    assert!(export.save(&csv).is_err());
    assert_eq!(std::fs::read_to_string(&csv).unwrap(), content);

    let control = dir.path().join("alterado.csv");
    for edited in [
        content.replacen("41 CB 33 32", "41 CB 33 33", 1),
        content.replacen("0.04153844393216646", "0.05153844393216646", 1),
        content[..content.len() - 2].to_string(),
        format!("{content}\r\n"),
    ] {
        assert_ne!(edited, content);
        std::fs::write(&control, edited).unwrap();
        assert!(verify_vsh_csv(log(), &control).is_err());
    }
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn lote_mixto_admite_pasaportes_anteriores_y_coteja_phi_d() {
    let original = original_path();
    let log = open_dlis(&original).unwrap();
    let mut session = Session::new(open_dlis(&original).unwrap()).unwrap();
    let (frame, tracks) = session.density_example().unwrap();
    session.show_tracks(frame, &tracks, 0, 307).unwrap();
    let parameters = DensityPorosityParameters::new(2.71, 1.0).unwrap();
    let passport = session.density_porosity_card_at(307, parameters).unwrap();
    let card = session.evidence_card(false);

    let dir = tempfile::tempdir().unwrap();
    let density_csv = dir.path().join("phi-d.csv");
    assert_eq!(
        session
            .density_export(parameters)
            .unwrap()
            .save(&density_csv)
            .unwrap(),
        585
    );
    assert!(passport.contains("\nVersión: 1\n"));
    assert!(card.contains("\nVersión: 1\n"));

    let mut csv = csv::Reader::from_path(&density_csv).unwrap();
    let columns = csv.headers().unwrap().clone();
    let col = |name| columns.iter().position(|column| column == name).unwrap();
    let rows = csv.records().collect::<Result<Vec<_>, _>>().unwrap();
    assert_eq!(rows.len(), 585);
    assert_eq!(&rows[306][col("esquema")], "visor-dlis-phi-d-1");
    assert_eq!(&rows[306][col("bytes_rhob")], "40 20 20 C4");
    assert_eq!(&rows[306][col("intervalos_rhob")], "[0x11AC7DD, 0x11AC7E1)");
    assert_eq!(&rows[306][col("phi_d_v_v")], "0.12163751167163513");
    assert_eq!(&rows[584][col("rhob")], "0");
    assert_eq!(&rows[584][col("phi_d_v_v")], "");
    assert_eq!(&rows[584][col("estado_phi_d")], "rhob_no_positiva");
    let no_positivas: Vec<_> = rows
        .iter()
        .filter(|row| &row[col("estado_phi_d")] == "rhob_no_positiva")
        .collect();
    assert_eq!(no_positivas.len(), 32);
    assert!(no_positivas.iter().all(|row| &row[col("rhob")] == "0"));
    drop(csv);

    let altered_csv = dir.path().join("alterado.csv");
    let contents = std::fs::read_to_string(&density_csv).unwrap();
    std::fs::write(
        &altered_csv,
        contents.replacen("40 20 20 C4", "40 20 20 C5", 1),
    )
    .unwrap();
    let old_passport = dir.path().join("phi-d.txt");
    std::fs::write(&old_passport, passport.replace("Versión: 1\n", "")).unwrap();
    let old_card = dir.path().join("ficha.txt");
    std::fs::write(&old_card, card.replace("Versión: 1\n", "")).unwrap();
    let unsupported = dir.path().join("version-desconocida.txt");
    std::fs::write(&unsupported, passport.replace("Versión: 1", "Versión: 999")).unwrap();
    let report = dir.path().join("informe.csv");

    let gr = session.frame().channel_by_name("GR").unwrap();
    session.show(frame, gr, 307).unwrap();
    let vsh = session
        .vsh_card_at(gr, 307, VshParameters::new(20.0, 150.0, false).unwrap())
        .unwrap();
    let old_vsh = dir.path().join("vsh.txt");
    std::fs::write(&old_vsh, vsh.replace("Versión: 1\n", "")).unwrap();

    let log: Arc<dyn visor_dlis::model::OpenLog> = Arc::from(log);
    assert_eq!(
        verify_curve_csv(Arc::clone(&log), &density_csv).unwrap(),
        585
    );
    let inputs = [
        unsupported,
        old_card,
        old_passport,
        density_csv,
        altered_csv,
        old_vsh,
    ];
    let totals = verify_batch(Arc::clone(&log), &report, &inputs).unwrap();
    assert_eq!((totals.accepted, totals.rejected), (4, 2));
    let report_text = std::fs::read_to_string(&report).unwrap();
    assert!(report_text.contains("La versión 999 del registro no está soportada."));
    assert!(report_text.contains("CSV de curva: 585 filas cotejadas."));
    assert!(report_text.contains("El CSV difiere del cálculo y la evidencia del DLIS"));
    assert!(verify_batch(log, &report, &inputs).is_err());
    assert_eq!(std::fs::read_to_string(&report).unwrap(), report_text);
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn las_pistas_de_colab_conservan_la_fila_y_la_evidencia_de_cada_curva() {
    let path = original_path();
    let mut session = Session::new(open_dlis(&path).unwrap()).unwrap();
    let (frame, channels) = session.colab_example().expect("grupo de Colab verificado");
    session.show_tracks(frame, &channels, 0, 1).unwrap();
    assert_eq!(session.frame().label, "COMCEN.001");
    assert_eq!(session.frame().logical_file, 1);
    assert_eq!(session.frame().depth.name, "INDEX4150");
    assert_eq!(session.frame().depth.unit.as_deref(), Some("m"));
    assert_eq!(session.frame().row_count, 141_359);
    assert_eq!(session.tracks().len(), 4);

    let expected = [
        (
            "GR",
            "Gamma Ray",
            None,
            0x171E,
            0xE46E73,
            [0x42, 0x26, 0xCC, 0xCC],
        ),
        (
            "CALI",
            "Caliper",
            Some("INCHES"),
            0x1706,
            0xE46E5B,
            [0x41, 0x0A, 0xB8, 0x52],
        ),
        (
            "CAL2",
            "Caliper",
            Some("INCHES"),
            0x172A,
            0xE46E7F,
            [0x41, 0x1C, 0x51, 0xEC],
        ),
        (
            "DEVI",
            "Deviation",
            None,
            0x170A,
            0xE46E5F,
            [0x3F, 0xD3, 0x33, 0x32],
        ),
    ];
    for (track, (name, description, unit, first_offset, _, bytes)) in expected.iter().enumerate() {
        session.select_visible_on(track, 0);
        assert_eq!(&session.channel().name, name);
        assert_eq!(session.channel().description.as_deref(), Some(*description));
        assert_eq!(session.channel().unit.as_deref(), *unit);
        let sample = session.selected();
        assert_eq!(sample.row, 1);
        assert_eq!(sample.frame_number, 1);
        assert_eq!(sample.evidence.depth_offset, 0x16FA);
        assert_eq!(sample.evidence.value_offset, *first_offset);
        assert_eq!(sample.evidence.value_bytes, *bytes);
        assert_eq!(sample.value, f64::from(f32::from_be_bytes(*bytes)));
        assert!((sample.depth - 3594.99804547119).abs() < 1e-9);
    }

    session.go_to(2, 122_932).unwrap();
    assert_eq!(session.channel().name, "CAL2");
    let row = session.row_layout().unwrap().unwrap();
    assert_eq!(row.bytes.frame_number_offset, 0xE46E4B);
    assert_eq!(row.bytes.frame_number, [0xC0, 0x01, 0xE0, 0x34]);
    assert_eq!(row.bytes.values_offset(), 0xE46E4F);
    assert_eq!(row.bytes.values.len(), 52);
    assert_eq!(row.fields.len(), 12);
    assert!(row.fields[11].selected);
    assert_eq!(row.fields[11].offset, 0xE46E7F);
    assert_layout_matches_file(&mut File::open(&path).unwrap(), &row);

    let index = session.selected_index();
    for (track, (_, _, _, _, low_offset, _)) in expected.iter().enumerate() {
        session.select_visible_on(track, index);
        let sample = session.selected();
        assert_eq!(sample.row, 122_932);
        assert_eq!(sample.frame_number, 122_932);
        assert!((sample.depth - 4209.656797027571).abs() < 1e-9);
        assert_eq!(sample.evidence.value_offset, *low_offset);
        assert_eq!(sample.evidence.value_bytes, [0xC4, 0x79, 0xD0, 0x00]);
        assert_eq!(sample.value, -999.25);
        assert!(!session.possible_gap(sample));
    }

    // Si falla una de las pistas, la comparación previa sigue siendo inspeccionable.
    assert!(
        session
            .show_tracks(frame, &[channels[0], usize::MAX], 0, 1)
            .is_err()
    );
    assert_eq!(session.tracks().len(), 4);
    assert_eq!(session.channel().name, "DEVI");
    assert_eq!(session.selected().row, 122_932);
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn el_mapa_conserva_el_ancho_de_snorm_y_excluye_el_trailer() {
    let path = original_path();
    let mut session = Session::new(open_dlis(&path).unwrap()).unwrap();
    let (frame, metadata) = session
        .catalog()
        .frames
        .iter()
        .enumerate()
        .find(|(_, frame)| frame.logical_file == 15 && frame.label == "COMCEN.001")
        .unwrap();
    let channel = metadata
        .channels
        .iter()
        .position(|channel| channel.name == "TENS")
        .unwrap();
    session.show(frame, channel, 1).unwrap();
    let row = session.row_layout().unwrap().unwrap();
    assert_eq!(row.bytes.frame_number_offset, 0x15410C5);
    assert_eq!(row.bytes.frame_number, [0x01]);
    assert_eq!(row.bytes.values_offset(), 0x15410C6);
    assert_eq!(row.bytes.values.len(), 46);
    let tension = row.fields.last().unwrap();
    assert!(tension.selected);
    assert_eq!(tension.channel.representation, "SNORM");
    assert_eq!(tension.offset, 0x15410F2);
    assert_eq!(tension.bytes, [0x00, 0x00]);
    assert_ne!(row.fields[1].bytes, tension.bytes);
    assert_layout_matches_file(&mut File::open(&path).unwrap(), &row);
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn la_verificacion_distingue_la_muestra_aunque_los_bytes_se_repitan() {
    let path = original_path();
    let mut session = Session::new(open_dlis(&path).unwrap()).unwrap();
    let (frame, channels) = session.colab_example().unwrap();
    session.show(frame, channels[0], 122_932).unwrap();
    let card = session.evidence_card(false);
    session.show(frame, channels[0], 122_957).unwrap();
    assert_eq!(
        session.selected().evidence.value_bytes,
        [0xC4, 0x79, 0xD0, 0x00]
    );
    assert_eq!(session.selected().evidence.value_offset, 0xE47A5D);

    let verified = session.verify_card(&card.replace('\n', "\r\n")).unwrap();
    assert_eq!(verified.frame, frame);
    assert_eq!(verified.channel, channels[0]);
    assert_eq!(verified.sample.row, 122_932);
    assert_eq!(verified.sample.evidence.value_offset, 0xE46E73);
    assert_eq!(verified.row_value_bytes, Some(52));

    let wrong_offset = card.replacen("en 0xE46E73)", "en 0xE47A5D)", 1);
    let changed_byte = card.replacen("C4 79 D0 00 en 0xE46E73", "C4 79 D0 01 en 0xE46E73", 1);
    let changed_channel = card.replacen(
        "CALI [0,1] | FSINGL (02) | C4 79 D0 00",
        "CALI [0,1] | FSINGL (02) | C4 79 D0 01",
        1,
    );
    let wrong_hash = card.replacen("0719146139", "1719146139", 1);
    let wrong_value = card.replacen("Valor: -999.25 ", "Valor: 32 ", 1);
    for (changed, reason) in [
        (wrong_offset, "el offset debe ser 0xE46E73"),
        (changed_byte, "los bytes en 0xE46E73 no coinciden"),
        (changed_channel, "El mapa no coincide"),
        (wrong_hash, "La huella SHA-256"),
        (wrong_value, "el número o la unidad"),
    ] {
        let error = session
            .verify_card(&changed)
            .err()
            .expect("rechazar la ficha alterada");
        assert!(error.contains(reason), "{error}");
    }

    let (legacy, _) = card.split_once("\n\nMapa de bytes de la fila").unwrap();
    let legacy = legacy
        .replace("4209.656797 m", "4209.6568 m")
        .replace(" de 141359", " de 141.359");
    assert_eq!(session.verify_card(&legacy).unwrap().row_value_bytes, None);
    let truncated = card.split_once("\nHex del bloque de valores: ").unwrap().0;
    assert!(session.verify_card(truncated).is_err());
    assert_eq!(session.selected().row, 122_957);
}

#[test]
#[ignore = "requiere el DLIS original del semillero en archivos_dlis/"]
fn las_series_iguales_conservan_su_procedencia_y_sus_offsets() {
    let path = original_path();
    let mut session = Session::new(open_dlis(&path).unwrap()).unwrap();
    let case = session.case_study().unwrap();
    assert_eq!(session.frame().row_count, 4758);
    let expected = [
        ("GR", 0x10C37A7, 0x11BD671, 0x10B9DA0, 0x11B4C8A),
        ("CALI", 0x10C37AB, 0x11BD675, 0x10B9DDA, 0x11B4CC4),
        ("TENS", 0x10C37D3, 0x11BD695, 0x10BA0D7, 0x11B4EE9),
    ];
    for (name, left_offset, right_offset, left_source, right_source) in expected {
        let channel = session
            .frame()
            .channels
            .iter()
            .position(|c| c.name == name)
            .unwrap();
        session.show(case.frame, channel, 326).unwrap();
        let report = session.exact_matches().unwrap();
        let [matched] = report.matches.as_slice() else {
            panic!("se esperaba una coincidencia")
        };
        let other = &session.catalog().frames[matched.location.frame];
        let other_channel = &other.channels[matched.location.channel];
        assert_eq!(other.logical_file, 10);
        assert_eq!(other_channel.name, name);
        assert_eq!(report.reference.sample.evidence.value_offset, left_offset);
        assert_eq!(matched.sample.evidence.value_offset, right_offset);
        assert_eq!(
            report.reference.sample.evidence.depth_bytes,
            matched.sample.evidence.depth_bytes
        );
        assert_eq!(
            report.reference.sample.evidence.value_bytes,
            matched.sample.evidence.value_bytes
        );
        let a = session.channel().source.as_ref().unwrap();
        let b = other_channel.source.as_ref().unwrap();
        assert_eq!(
            (&*a.kind, &*a.name, a.origin, a.copy, a.offset),
            ("TOOL", "COMCEN.008", 0, 1, left_source)
        );
        assert_eq!(
            (&*b.kind, &*b.name, b.origin, b.copy, b.offset),
            ("TOOL", "COMCEN.011", 0, 1, right_source)
        );
        assert_eq!(session.frame_id(), case.frame);
        assert_eq!(session.selected().row, 326);
    }
}

fn assert_layout_matches_file(original: &mut File, row: &RowLayout<'_>) {
    let raw = &row.bytes;
    original
        .seek(SeekFrom::Start(raw.frame_number_offset as u64))
        .unwrap();
    let mut block = vec![0u8; raw.frame_number.len() + raw.values.len()];
    original.read_exact(&mut block).unwrap();
    let (frame_number, values) = block.split_at(raw.frame_number.len());
    assert_eq!(raw.frame_number, frame_number);
    assert_eq!(raw.values, values);
    let mut position = raw.values_offset();
    for field in &row.fields {
        assert_eq!(field.offset, position);
        let start = position - raw.values_offset();
        assert_eq!(field.bytes, &values[start..start + field.bytes.len()]);
        position += field.bytes.len();
    }
    assert_eq!(position, raw.values_offset() + values.len());
}
