//! Cotejo visual de series completas: empareja curvas por sus valores y permite
//! saltar a la muestra, conservando fuente, offsets y bytes.
use eframe::egui::{self, Align2, ComboBox, Context, Frame, RichText, Ui, vec2};
use visor_dlis::comparison::{CurveLocation, ExactMatches, StoredSample};
use visor_dlis::format::{decimal, hex_bytes, integer, offset, physical_location, unit_suffix};
use visor_dlis::model::{Catalog, ReadResult};
use visor_dlis::session::Session;

use super::{AMBER, PAPER, TEAL, primary, quiet};

#[derive(Default)]
pub(super) struct ComparisonDialog {
    report: Option<ReadResult<ExactMatches>>,
    selected: usize,
}

impl ComparisonDialog {
    pub(super) fn open(&mut self, session: &Session) {
        self.report = Some(session.exact_matches());
        self.selected = 0;
    }

    pub(super) fn close(&mut self) {
        self.report = None;
    }

    pub(super) fn show(
        &mut self,
        ctx: &Context,
        catalog: &Catalog,
    ) -> Option<(CurveLocation, usize)> {
        let report = self.report.as_ref()?;
        let mut open = true;
        let picked = egui::Window::new("Coincidencias exactas de la curva")
            .open(&mut open)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.set_width(620.0);
                match report {
                    Ok(report) => compare(ui, catalog, report, &mut self.selected),
                    Err(error) => {
                        ui.label(RichText::new(error).color(AMBER));
                        None
                    }
                }
            })
            .and_then(|window| window.inner)
            .flatten();
        if !open || picked.is_some() {
            self.close();
        }
        picked
    }
}

fn compare(
    ui: &mut Ui,
    catalog: &Catalog,
    report: &ExactMatches,
    selected: &mut usize,
) -> Option<(CurveLocation, usize)> {
    let frame = &catalog.frames[report.reference.location.frame];
    let reference = curve_label(catalog, report.reference.location);
    ui.label(RichText::new(reference).size(17.0).strong());
    quiet(
        ui,
        "Mismo tipo de eje, unidades y representaciones. Se cotejan los bytes del eje y del valor en el orden del archivo.",
    );
    if report.matches.is_empty() {
        ui.add_space(6.0);
        ui.label("No se encontró otra curva con la secuencia completa del eje y de los valores.");
        return None;
    }
    ui.add_space(6.0);
    let curves = if report.matches.len() == 1 {
        "curva coincide"
    } else {
        "curvas coinciden"
    };
    ui.label(
        RichText::new(format!(
            "{} {curves} en las {} filas",
            integer(report.matches.len()),
            integer(frame.row_count)
        ))
        .strong()
        .color(TEAL),
    );
    match_picker(ui, catalog, report, selected);
    let matched = &report.matches[*selected];
    ui.add_space(8.0);
    ui.columns(2, |columns| {
        occurrence(
            &mut columns[0],
            catalog,
            "Curva de partida",
            &report.reference,
        );
        occurrence(&mut columns[1], catalog, "Curva coincidente", matched);
    });
    ui.add_space(8.0);
    quiet(
        ui,
        "La coincidencia describe lo grabado. La fuente declarada es una referencia del DLIS.",
    );
    ui.add_space(4.0);
    ui.add(primary("Ir a la muestra coincidente"))
        .clicked()
        .then_some((matched.location, matched.sample.row))
}

fn match_picker(ui: &mut Ui, catalog: &Catalog, report: &ExactMatches, selected: &mut usize) {
    if report.matches.len() > 1 {
        ComboBox::from_id_salt("select_match")
            .width(360.0)
            .truncate()
            .selected_text(curve_label(catalog, report.matches[*selected].location))
            .show_ui(ui, |ui| {
                for (index, matched) in report.matches.iter().enumerate() {
                    ui.selectable_value(selected, index, curve_label(catalog, matched.location));
                }
            });
    }
}

fn curve_label(catalog: &Catalog, location: CurveLocation) -> String {
    let frame = &catalog.frames[location.frame];
    let channel = &frame.channels[location.channel];
    format!(
        "{} / lógico {} · {}",
        frame.label, frame.logical_file, channel.name
    )
}

fn occurrence(ui: &mut Ui, catalog: &Catalog, title: &str, stored: &StoredSample) {
    let frame = &catalog.frames[stored.location.frame];
    let channel = &frame.channels[stored.location.channel];
    let sample = &stored.sample;
    Frame::new()
        .fill(PAPER)
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            quiet(ui, title);
            ui.label(RichText::new(curve_label(catalog, stored.location)).strong());
            quiet(
                ui,
                format!(
                    "Fila {} · FRAMENO {}",
                    integer(sample.row),
                    sample.frame_number
                ),
            );
            ui.add_space(6.0);
            ui.label(format!(
                "{}: {}{}",
                frame.depth.name,
                decimal(sample.depth, 6),
                unit_suffix(frame.depth.unit.as_deref())
            ));
            ui.monospace(physical_location(
                sample.evidence.depth_offset,
                &sample.evidence.depth_parts,
            ));
            ui.label(format!(
                "Valor: {}{}",
                decimal(sample.value, 6),
                unit_suffix(channel.unit.as_deref())
            ));
            ui.monospace(format!(
                "{} en {}",
                hex_bytes(&sample.evidence.value_bytes),
                physical_location(sample.evidence.value_offset, &sample.evidence.value_parts)
            ));
            ui.add_space(6.0);
            quiet(ui, "Fuente declarada (SOURCE)");
            if let Some(source) = &channel.source {
                ui.label(format!(
                    "{} {} [{},{}]",
                    source.kind, source.name, source.origin, source.copy
                ));
                ui.monospace(offset(source.offset));
            } else {
                ui.label("Sin referencia disponible");
            }
        });
}
