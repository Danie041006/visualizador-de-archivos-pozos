//! Diálogo «Verificar ficha»: pega una ficha o pasaporte y muestra el veredicto
//! con la evidencia recalculada.
use eframe::egui::{self, Context, Frame, RichText, ScrollArea, TextEdit, TextStyle, Ui};
use visor_dlis::format::{decimal, hex_bytes, integer, physical_location, unit_suffix};
use visor_dlis::model::ReadResult;
use visor_dlis::session::Session;
use visor_dlis::verification::{
    MAX_CARD_BYTES, VerifiedCard, VerifiedDensityPorosity, VerifiedRecord, VerifiedVsh,
};

use super::theme::{self, AMBER, PALE_AMBER, PAPER, TEAL, primary, quiet};

#[derive(Default)]
pub(super) struct VerificationDialog {
    open: bool,
    focus_input: bool,
    text: String,
    result: Option<ReadResult<VerifiedRecord>>,
}

impl VerificationDialog {
    pub(super) fn open(&mut self) {
        self.open = true;
        self.focus_input = true;
    }

    pub(super) fn close(&mut self) {
        self.open = false;
    }

    pub(super) fn clear_result(&mut self) {
        self.result = None;
    }

    pub(super) fn show(&mut self, ctx: &Context, session: &Session) {
        if !self.open {
            return;
        }
        let mut open = true;
        theme::dialog("Verificar ficha", ctx, 590.0)
            .open(&mut open)
            .default_height((ctx.content_rect().height() - 104.0).clamp(430.0, 585.0))
            .show(ctx, |ui| {
                theme::eyebrow(ui, "VERIFICACIÓN DE EVIDENCIA");
                ui.label(
                    "Pega el texto completo que genera «Copiar ficha», «Copiar pasaporte φD» o «Copiar pasaporte Vsh».",
                );
                quiet(ui, format!("DLIS abierto: {}", session.catalog().name));
                ui.add_space(8.0);
                self.edit_card(ui);
                ui.add_space(8.0);
                let verify = ui
                    .add_enabled(!self.text.trim().is_empty(), primary("Verificar"))
                    .clicked();
                if verify {
                    self.result = Some(session.verify_record(&self.text));
                }
                if let Some(verdict) = &self.result {
                    ui.add_space(8.0);
                    if verify {
                        ui.scroll_to_cursor(Some(egui::Align::Min));
                    }
                    show_verdict(ui, session, verdict);
                }
            });
        self.open = open;
    }

    fn edit_card(&mut self, ui: &mut Ui) {
        let edit = ui
            .scope(|ui| {
                ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
                ScrollArea::vertical()
                    .max_height(220.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.add(
                            TextEdit::multiline(&mut self.text)
                                .id_salt("verification_card")
                                .font(TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(11)
                                .hint_text("Pega aquí la ficha (Ctrl+V en WSL).")
                                .background_color(PAPER)
                                .char_limit(MAX_CARD_BYTES),
                        )
                    })
                    .inner
            })
            .inner;
        if self.focus_input {
            edit.request_focus();
            self.focus_input = false;
        }
        if edit.changed() {
            self.clear_result();
        }
    }
}

fn show_verdict(ui: &mut Ui, session: &Session, verdict: &ReadResult<VerifiedRecord>) {
    Frame::new()
        .fill(if verdict.is_ok() { PAPER } else { PALE_AMBER })
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            match verdict {
                Ok(VerifiedRecord::Card(verified)) => show_verified(ui, session, verified),
                Ok(VerifiedRecord::DensityPorosity(verified)) => {
                    show_calculation(ui, session, verified)
                }
                Ok(VerifiedRecord::Vsh(verified)) => show_vsh(ui, session, verified),
                Err(reason) => {
                    ui.label(RichText::new("No se pudo verificar").strong().color(AMBER));
                    ui.label(reason);
                }
            }
        });
}

fn show_calculation(ui: &mut Ui, session: &Session, verified: &VerifiedDensityPorosity) {
    let frame = &session.catalog().frames[verified.frame];
    let curve = &frame.channels[verified.channel];
    let sample = &verified.sample;
    ui.label(
        RichText::new("Coincide con el DLIS abierto")
            .strong()
            .color(TEAL),
    );
    quiet(
        ui,
        format!(
            "{} / lógico {} · {} · fila {}",
            frame.label,
            frame.logical_file,
            curve.name,
            integer(sample.row)
        ),
    );
    ui.label(format!(
        "{}: {}{} · {}: {}{}",
        frame.axis.label(),
        decimal(sample.depth, 6),
        unit_suffix(frame.depth.unit.as_deref()),
        curve.name,
        decimal(sample.value, 9),
        unit_suffix(curve.unit.as_deref())
    ));
    ui.monospace(format!(
        "{} en {}",
        hex_bytes(&sample.evidence.value_bytes),
        physical_location(sample.evidence.value_offset, &sample.evidence.value_parts)
    ));
    ui.label(format!(
        "φD = ({} − {}) / ({} − {}) = {} v/v · {} %",
        decimal(verified.parameters.matrix, 2),
        decimal(sample.value, 9),
        decimal(verified.parameters.matrix, 2),
        decimal(verified.parameters.fluid, 2),
        decimal(verified.result, 6),
        decimal(verified.result * 100.0, 3)
    ));
    quiet(
        ui,
        "Resultado recalculado desde la lectura y los parámetros del pasaporte.",
    );
}

fn show_vsh(ui: &mut Ui, session: &Session, verified: &VerifiedVsh) {
    let frame = &session.catalog().frames[verified.frame];
    let curve = &frame.channels[verified.channel];
    let sample = &verified.sample;
    ui.label(
        RichText::new("Coincide con el DLIS abierto")
            .strong()
            .color(TEAL),
    );
    quiet(
        ui,
        format!(
            "{} / lógico {} · {} · fila {}",
            frame.label,
            frame.logical_file,
            curve.name,
            integer(sample.row)
        ),
    );
    ui.label(format!(
        "{}: {}{} · {}: {}{}",
        frame.axis.label(),
        decimal(sample.depth, 6),
        unit_suffix(frame.depth.unit.as_deref()),
        curve.name,
        decimal(sample.value, 9),
        unit_suffix(curve.unit.as_deref())
    ));
    ui.monospace(format!(
        "{} en {}",
        hex_bytes(&sample.evidence.value_bytes),
        physical_location(sample.evidence.value_offset, &sample.evidence.value_parts)
    ));
    ui.label(format!(
        "Vsh = ({} − {}) / ({} − {}) = {} v/v · {} % ({})",
        decimal(sample.value, 9),
        decimal(verified.parameters.gr_min, 2),
        decimal(verified.parameters.gr_max, 2),
        decimal(verified.parameters.gr_min, 2),
        decimal(verified.result, 6),
        decimal(verified.result * 100.0, 3),
        verified.parameters.clip_label(),
    ));
    if verified.parameters.clip_to_unit && (verified.raw_result - verified.result).abs() > 1e-12 {
        quiet(
            ui,
            format!(
                "Valor sin recorte: {} v/v.",
                decimal(verified.raw_result, 6)
            ),
        );
    }
    quiet(
        ui,
        "Resultado recalculado desde la lectura y los parámetros del pasaporte.",
    );
}

fn show_verified(ui: &mut Ui, session: &Session, verified: &VerifiedCard) {
    let frame = &session.catalog().frames[verified.frame];
    let curve = &frame.channels[verified.channel];
    let sample = &verified.sample;
    ui.label(
        RichText::new("Coincide con el DLIS abierto")
            .strong()
            .color(TEAL),
    );
    quiet(
        ui,
        format!(
            "{} / lógico {} · {} · fila {}",
            frame.label,
            frame.logical_file,
            curve.name,
            integer(sample.row)
        ),
    );
    ui.label(format!(
        "{}: {}{} · Valor: {}{}",
        frame.axis.label(),
        decimal(sample.depth, 6),
        unit_suffix(frame.depth.unit.as_deref()),
        decimal(sample.value, 6),
        unit_suffix(curve.unit.as_deref())
    ));
    ui.monospace(format!(
        "{} en {}",
        hex_bytes(&sample.evidence.value_bytes),
        physical_location(sample.evidence.value_offset, &sample.evidence.value_parts)
    ));
    if let Some(bytes) = verified.row_value_bytes {
        quiet(
            ui,
            format!("Mapa completo: {bytes} bytes de valores cotejados."),
        );
    } else {
        quiet(ui, "Eje y valor cotejados. La ficha no trae mapa de fila.");
    }
}
