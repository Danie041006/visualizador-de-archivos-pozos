//! Interfaz eframe/egui. Coordina la apertura de archivos, las pistas, el
//! inspector, los cruces, el gestor de curvas y los diálogos de verificación
//! y exportación. No decodifica DLIS: consume `visor_dlis`.
mod comparison;
mod crossplot;
mod derived;
mod export;
mod track;
mod verification;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Align2, Button, Color32, ComboBox, Context, Frame, Key, KeyboardShortcut, Label,
    Layout, Margin, PopupCloseBehavior, RichText, ScrollArea, Stroke, TextEdit, Ui, pos2, vec2,
};
use egui_file_dialog::{FileDialog, FileDialogLabels, Filter};
use visor_dlis::format::{decimal, hex_bytes, integer, offset, physical_location, unit_suffix};
use visor_dlis::model::{
    AxisKind, Catalog, ChannelFamily, ChannelInfo, CrossplotKind, FrameInfo, PotassiumUnit,
    ReadResult, channel_family,
};
use visor_dlis::open_dlis;
use visor_dlis::petrophysics::VshParameters;
use visor_dlis::qc::CurveQc;
use visor_dlis::session::{REA_EVIDENCE, Session, VshFrameSummary};

const INK: Color32 = Color32::from_rgb(25, 45, 51);
const TEAL: Color32 = Color32::from_rgb(8, 117, 105);
const PAPER: Color32 = Color32::from_rgb(242, 246, 245);
const MUTE: Color32 = Color32::from_rgb(72, 95, 100);
const GRID: Color32 = Color32::from_rgb(218, 229, 227);
const PALE_TEAL: Color32 = Color32::from_rgb(227, 242, 238);
const AMBER: Color32 = Color32::from_rgb(148, 76, 20);
const PALE_AMBER: Color32 = Color32::from_rgb(255, 242, 220);
const OPEN_SHORTCUT: KeyboardShortcut = KeyboardShortcut::new(egui::Modifiers::COMMAND, Key::O);

pub struct Desktop {
    picker: FileDialog,
    session: Option<Session>,
    loading: Option<Receiver<ReadResult<Session>>>,
    error: Option<String>,
    track: TrackControls,
    show_help: bool,
    verification: verification::VerificationDialog,
    comparison: comparison::ComparisonDialog,
    crossplot: crossplot::CrossplotDialog,
    derived: derived::DerivedCurves,
    export: export::ExportDialog,
    audit_picker: FileDialog,
    audit_status: Option<ReadResult<(PathBuf, usize)>>,
    copied: Option<(Instant, usize)>,
}

struct TrackControls {
    show_raw: bool,
    row_input: String,
    profile: Option<track::Profile>,
    open_crossplot: Option<CrossplotKind>,
    channel_filter: String,
    vsh: VshControls,
    scales: HashMap<(usize, usize), track::ScaleMode>,
    export_reading: bool,
    qc: Option<(usize, usize, ReadResult<CurveQc>)>,
    qc_copied: Option<Instant>,
    unit_copied: Option<(Instant, usize)>,
    audit_copied: Option<Instant>,
    audit_requested: bool,
}

#[derive(Clone)]
struct VshSnapshot {
    gr_min: f64,
    gr_max: f64,
    clip_to_unit: bool,
    row: usize,
    raw: f64,
    value: f64,
}

impl VshSnapshot {
    fn same_as(&self, other: &Self) -> bool {
        self.gr_min == other.gr_min
            && self.gr_max == other.gr_max
            && self.clip_to_unit == other.clip_to_unit
            && self.row == other.row
            && self.raw == other.raw
            && self.value == other.value
    }

    fn summary(&self) -> String {
        let extra = if self.clip_to_unit && (self.raw - self.value).abs() > 1e-12 {
            format!(" · sin recorte {}", decimal(self.raw, 6))
        } else {
            String::new()
        };
        format!(
            "GRmin {} · GRmax {} · {} · fila {} → {} v/v{}",
            decimal(self.gr_min, 2),
            decimal(self.gr_max, 2),
            if self.clip_to_unit {
                "recortado"
            } else {
                "sin recorte"
            },
            integer(self.row),
            decimal(self.value, 6),
            extra,
        )
    }
}

#[derive(Default)]
struct VshControls {
    gr_min_input: String,
    gr_max_input: String,
    clip_to_unit: bool,
    summary: Option<(usize, usize, u64, u64, ReadResult<VshFrameSummary>)>,
    copied_at: Option<(Instant, usize, usize)>,
    passport_error: Option<String>,
    export_available: bool,
    export_requested: Option<VshParameters>,
    stage_derived: Option<VshParameters>,
    history: Vec<VshSnapshot>,
    history_key: Option<(usize, usize)>,
}

impl VshControls {
    fn remember(&mut self, snapshot: VshSnapshot) {
        if self
            .history
            .last()
            .is_some_and(|last| last.same_as(&snapshot))
        {
            return;
        }
        self.history.push(snapshot);
        if self.history.len() > 8 {
            self.history.remove(0);
        }
    }
}

impl TrackControls {
    fn new(row: usize) -> Self {
        Self {
            show_raw: false,
            row_input: row.to_string(),
            profile: None,
            open_crossplot: None,
            channel_filter: String::new(),
            vsh: VshControls::default(),
            scales: HashMap::new(),
            export_reading: false,
            qc: None,
            qc_copied: None,
            unit_copied: None,
            audit_copied: None,
            audit_requested: false,
        }
    }

    fn reset_view(&mut self, row: usize) {
        let scales = std::mem::take(&mut self.scales);
        let history = std::mem::take(&mut self.vsh.history);
        let history_key = self.vsh.history_key;
        *self = Self::new(row);
        self.scales = scales;
        self.vsh.history = history;
        self.vsh.history_key = history_key;
    }

    fn scale(&self, frame: usize, channel: usize) -> track::ScaleMode {
        self.scales
            .get(&(frame, channel))
            .copied()
            .unwrap_or_default()
    }

    fn scale_picker(&mut self, ui: &mut Ui, session: &Session) -> bool {
        let channel = session.channel();
        if !matches!(
            channel_family(&channel.name, channel.unit.as_deref()),
            ChannelFamily::Resistivity | ChannelFamily::Porosity | ChannelFamily::Neutron
        ) {
            return false;
        }
        let key = (session.frame_id(), session.channel_id());
        let current = self.scale(key.0, key.1);
        let mut chosen = current;
        ui.horizontal_wrapped(|ui| {
            ui.label(format!("Escala de {}", channel.name));
            ComboBox::from_id_salt(("track_scale", key))
                .selected_text(chosen.label())
                .show_ui(ui, |ui| {
                    for mode in track::ScaleMode::OPTIONS {
                        ui.selectable_value(&mut chosen, mode, mode.label());
                    }
                });
            if chosen == track::ScaleMode::Logarithmic {
                quiet(
                    ui,
                    "Ceros y negativos quedan fuera del eje; sus lecturas siguen en el inspector.",
                );
            }
        });
        if chosen == current {
            return false;
        }
        self.scales.insert(key, chosen);
        true
    }
}

impl Desktop {
    pub fn new(ctx: &Context, file: Option<PathBuf>) -> Self {
        set_appearance(ctx);

        let mut picker = FileDialog::new()
            .labels(FileDialogLabels {
                title_select_file: "Abrir archivo DLIS".into(),
                open_button: "Abrir".into(),
                cancel_button: "Cancelar".into(),
                selected_file: "Archivo seleccionado:".into(),
                heading_places: "Lugares".into(),
                home_dir: "Inicio".into(),
                file_filter_all_files: "Todos los archivos".into(),
                ..Default::default()
            })
            .add_file_filter(
                "Archivos DLIS",
                Filter::new(|path: &Path| {
                    path.extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("dlis"))
                }),
            )
            .default_file_filter("Archivos DLIS");
        picker.config_mut().show_new_folder_button = false;
        picker.config_mut().show_search = false;
        if let Ok(directory) = std::env::current_dir() {
            let corpus = directory.join("archivos_dlis");
            picker = picker.initial_directory(if corpus.is_dir() { corpus } else { directory });
        }
        let mut audit_picker = FileDialog::new()
            .labels(FileDialogLabels {
                title_save_file: "Guardar auditoría de la sesión".into(),
                save_button: "Guardar CSV".into(),
                cancel_button: "Cancelar".into(),
                file_name: "Nombre del archivo:".into(),
                err_empty_file_name: "Escribe un nombre para la auditoría.".into(),
                err_file_exists: "El destino ya existe. Elige otro nombre.".into(),
                heading_places: "Lugares".into(),
                home_dir: "Inicio".into(),
                ..Default::default()
            })
            .id(eframe::egui::Id::unique("audit_save"))
            .allow_file_overwrite(false)
            .default_file_name("auditoria.csv")
            .add_file_filter(
                "CSV",
                Filter::new(|path: &Path| {
                    path.extension()
                        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
                }),
            )
            .default_file_filter("CSV");
        audit_picker.config_mut().show_new_folder_button = false;
        audit_picker.config_mut().show_search = false;
        let mut desktop = Self {
            picker,
            session: None,
            loading: None,
            error: None,
            track: TrackControls::new(1),
            show_help: false,
            verification: verification::VerificationDialog::default(),
            comparison: comparison::ComparisonDialog::default(),
            crossplot: crossplot::CrossplotDialog::default(),
            derived: derived::DerivedCurves::default(),
            export: export::ExportDialog::new(),
            audit_picker,
            audit_status: None,
            copied: None,
        };
        if let Some(path) = file {
            desktop.open(path, ctx);
        }
        desktop
    }

    fn guide(&mut self, ctx: &Context) {
        if !self.show_help {
            return;
        }
        let mut open = true;
        egui::Window::new("Cómo leer esta pantalla")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
            .show(ctx, |ui| {
                ui.set_max_width(470.0);
                ui.label(
                    RichText::new(
                        "El eje vertical (profundidad o tiempo) crece hacia abajo. Cada pista muestra el código de la curva, su nombre largo y la unidad declarada.",
                    )
                    .size(15.0),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "Usa Comparar curvas para ponerlas lado a lado. Haz clic en una muestra para ver sus bytes. La línea horizontal y los valores de arriba indican la misma fila en todas las pistas.",
                    )
                    .size(15.0),
                );
                ui.add_space(6.0);
                ui.label(
                    "Perfil completo muestra los extremos por franja del eje. Haz clic para abrir el tramo alrededor de una de esas muestras.",
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(
                        "«Posible hueco» es una interpretación ligada a esta huella y a esta curva; no es una regla universal de DLIS. El valor y los bytes siempre se conservan.",
                    )
                    .size(15.0),
                );
                ui.add_space(10.0);
                ui.separator();
                ui.label(RichText::new("Glosario rápido").strong());
                for (term, definition) in [
                    (
                        "DLIS / RP66",
                        "Archivo de registros de pozo y su norma de estructura. El visor abre DLIS v1 en solo lectura.",
                    ),
                    (
                        "FRAME / CHANNEL",
                        "Grupo de curvas que comparten eje y una curva individual dentro de ese grupo.",
                    ),
                    (
                        "SOURCE",
                        "Referencia que declara de qué objeto o proceso proviene un canal; no prueba por sí sola el origen físico.",
                    ),
                    (
                        "HNGS / Th–K",
                        "Espectrometría gamma natural: torio, uranio y potasio. K se compara en %; Th/K orienta, no identifica la arcilla.",
                    ),
                    (
                        "%LS",
                        "Unidad de neutrón leída en caliza. El visor la muestra tal como está declarada.",
                    ),
                    (
                        "v/v",
                        "Fracción de volumen. Vsh y φD se conservan fuera de 0–1 cuando el cálculo lo produce.",
                    ),
                ] {
                    ui.horizontal_wrapped(|ui| {
                        ui.strong(term);
                        ui.label(definition);
                    });
                }
                ui.add_space(10.0);
                ui.label(RichText::new("Dato observado").strong());
                ui.label("El valor decodificado y sus bytes.");
                ui.label(RichText::new("Interpretación").strong());
                ui.label("La marca o la escala elegida para la vista.");
                ui.add_space(10.0);
                quiet(ui, "Atajos: Ctrl/Cmd+O abre un archivo. Las flechas recorren el tramo.");
            });
        self.show_help = open;
    }

    fn pick_file(&mut self, ctx: &Context) {
        self.verification.close();
        self.comparison.close();
        self.crossplot.close();
        self.derived.close();
        let dialog_size = vec2(700.0, 460.0);
        let centered = ctx.content_rect().center() - dialog_size * 0.5;
        self.picker.config_mut().default_size = dialog_size;
        self.picker.config_mut().default_pos =
            Some(pos2(centered.x.max(12.0), centered.y.max(12.0)));
        self.picker.pick_file();
    }

    fn open_audit_picker(&mut self, ctx: &Context) {
        let size = vec2(700.0, 460.0);
        let centered = ctx.content_rect().center() - size * 0.5;
        self.audit_picker.config_mut().default_size = size;
        self.audit_picker.config_mut().default_pos =
            Some(pos2(centered.x.max(12.0), centered.y.max(12.0)));
        self.audit_picker.save_file();
    }

    fn show_audit_status(&mut self, ui: &mut Ui) {
        if let Some(status) = &self.audit_status {
            let close = ui
                .horizontal_wrapped(|ui| {
                    match status {
                        Ok((path, rows)) => ui.colored_label(
                            TEAL,
                            format!(
                                "Auditoría guardada: {} filas en {}",
                                integer(*rows),
                                path.display()
                            ),
                        ),
                        Err(error) => ui.colored_label(AMBER, error),
                    };
                    ui.small_button("Cerrar aviso").clicked()
                })
                .inner;
            if close {
                self.audit_status = None;
            }
        }
    }

    fn open(&mut self, path: PathBuf, ctx: &Context) {
        let (send, receive) = channel();
        let ctx = ctx.clone();
        self.error = None;
        match std::thread::Builder::new()
            .name("lector-dlis".into())
            .spawn(move || {
                let result = open_dlis(&path).and_then(Session::new);
                let _ = send.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => self.loading = Some(receive),
            Err(error) => self.error = Some(format!("No se pudo iniciar la lectura: {error}")),
        }
    }

    fn finish_open(&mut self) {
        let Some(loading) = &self.loading else { return };
        let result = match loading.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Se interrumpió la lectura del archivo.".into()),
        };
        self.loading = None;
        match result {
            Ok(session) => {
                self.track = TrackControls::new(session.selected().row);
                self.session = Some(session);
                self.error = None;
                self.copied = None;
                self.verification.clear_result();
                self.comparison.close();
                self.crossplot.close();
                self.derived = derived::DerivedCurves::default();
            }
            Err(error) => self.error = Some(error),
        }
    }
}

impl eframe::App for Desktop {
    fn logic(&mut self, _ctx: &Context, _frame: &mut eframe::Frame) {
        self.finish_open();
        self.export.finish();
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let busy = self.loading.is_some();
        let export_busy = self.export.busy();
        self.track.vsh.export_available = !busy && !export_busy;
        let shortcut = ui.input_mut(|input| input.consume_shortcut(&OPEN_SHORTCUT));
        let action = header(ui, busy || export_busy, self.session.is_some());
        if (action == Some(HeaderAction::Open) || shortcut) && !busy && !export_busy {
            self.pick_file(&ctx);
        } else if action == Some(HeaderAction::Verify) {
            self.show_help = false;
            self.comparison.close();
            self.crossplot.close();
            self.derived.close();
            self.verification.open();
        } else if action == Some(HeaderAction::Guide) {
            self.verification.close();
            self.comparison.close();
            self.crossplot.close();
            self.derived.close();
            self.show_help = true;
        } else if action == Some(HeaderAction::Derived) {
            self.verification.close();
            self.comparison.close();
            self.crossplot.close();
            self.show_help = false;
            self.derived.open();
        }

        egui::CentralPanel::default()
            .frame(Frame::new().fill(PAPER).inner_margin(16))
            .show(ui, |ui| {
                if busy {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label("Leyendo registros e indexando las muestras…");
                    });
                    ui.add_space(8.0);
                }
                self.export.show_status(ui);
                self.show_audit_status(ui);
                if let Some(error) = &self.error {
                    Frame::new()
                        .fill(PALE_AMBER)
                        .corner_radius(6)
                        .inner_margin(9)
                        .show(ui, |ui| {
                            ui.label(RichText::new(error).color(AMBER));
                        });
                    ui.add_space(8.0);
                }
                if let Some(session) = &mut self.session {
                    match workspace(ui, session, &mut self.track, &mut self.copied) {
                        Ok(true) => {
                            self.verification.close();
                            self.crossplot.close();
                            self.derived.close();
                            self.show_help = false;
                            self.comparison.open(session);
                        }
                        Ok(false) => {}
                        Err(error) => {
                            self.error = Some(error);
                            ctx.request_repaint();
                        }
                    }
                    if let Some(kind) = self.track.open_crossplot.take() {
                        self.verification.close();
                        self.comparison.close();
                        self.derived.close();
                        self.show_help = false;
                        self.crossplot.open_dialog(session, kind);
                    }
                    if let Some(parameters) = self.track.vsh.export_requested.take() {
                        self.export.choose(session.vsh_export(parameters), &ctx);
                    } else if std::mem::take(&mut self.track.export_reading) {
                        self.export.choose(Ok(session.reading_export()), &ctx);
                    }
                    if let Some(parameters) = self.track.vsh.stage_derived.take() {
                        self.derived.stage_vsh(session, parameters);
                    }
                } else if welcome(ui, busy) {
                    self.pick_file(&ctx);
                }
            });

        if std::mem::take(&mut self.track.audit_requested) {
            self.open_audit_picker(&ctx);
        }
        self.picker.update(&ctx);
        self.audit_picker.update(&ctx);
        if let Some(mut path) = self.audit_picker.take_picked()
            && let Some(session) = &self.session
        {
            if path.extension().is_none() {
                path.set_extension("csv");
            }
            self.audit_status = Some(session.save_audit(&path).map(|rows| (path, rows)));
        }
        if let Some(path) = self.picker.take_picked() {
            self.open(path, &ctx);
        }
        self.guide(&ctx);
        if let Some(session) = &mut self.session {
            self.verification.show(&ctx, session);
            if let Some((location, row)) = self.comparison.show(&ctx, session.catalog()) {
                match session.show(location.frame, location.channel, row) {
                    Ok(()) => {
                        self.track.reset_view(row);
                        self.copied = None;
                    }
                    Err(error) => self.error = Some(error),
                }
                ctx.request_repaint();
            }
            if let Some((channels, row)) = self.crossplot.show(&ctx, session, &mut self.export) {
                match session.show_tracks(session.frame_id(), &channels, 0, row) {
                    Ok(()) => {
                        self.track.reset_view(row);
                        self.copied = None;
                    }
                    Err(error) => self.error = Some(error),
                }
                ctx.request_repaint();
            }
            if let Some((row, parameters)) = self.crossplot.take_derived() {
                self.derived.stage_density(session, row, parameters);
            }
            self.derived
                .set_export_available(!busy && !self.export.busy());
            self.derived.show(&ctx, session);
            if let Some(export) = self.derived.take_export() {
                self.export.choose(export, &ctx);
            }
        }
        self.export.update(&ctx);
    }
}

#[derive(PartialEq)]
enum HeaderAction {
    Open,
    Verify,
    Guide,
    Derived,
}

fn set_appearance(ctx: &Context) {
    ctx.set_theme(egui::Theme::Light);
    let mut visuals = egui::Visuals::light();
    visuals.override_text_color = Some(INK);
    visuals.weak_text_color = Some(MUTE);
    visuals.panel_fill = PAPER;
    visuals.selection.bg_fill = PALE_TEAL;
    visuals.selection.stroke.color = TEAL;
    visuals.widgets.inactive.weak_bg_fill = PAPER;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, GRID);
    visuals.widgets.hovered.weak_bg_fill = PALE_TEAL;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, TEAL);
    ctx.set_visuals(visuals);
}

fn header(ui: &mut Ui, busy: bool, has_file: bool) -> Option<HeaderAction> {
    egui::Panel::top("header")
        .exact_size(58.0)
        .frame(
            Frame::new()
                .fill(Color32::WHITE)
                .stroke(Stroke::new(1.0, GRID))
                .inner_margin(Margin::symmetric(16, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                log_mark(ui);
                ui.add_space(3.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new("Visor DLIS").size(20.0).strong());
                    ui.label(RichText::new("Registros de pozo").size(12.0).color(MUTE));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let shortcut = ui.ctx().format_shortcut(&OPEN_SHORTCUT);
                    let open = ui
                        .add_enabled(!busy, primary("Abrir DLIS"))
                        .on_hover_text(format!("Abrir archivo DLIS ({shortcut})"))
                        .clicked();
                    ui.add_space(4.0);
                    let verify = ui
                        .add_enabled(
                            has_file && !busy,
                            Button::new("Verificar ficha").frame_when_inactive(false),
                        )
                        .on_disabled_hover_text("Abre el DLIS correspondiente a la ficha.")
                        .clicked();
                    let derived = has_file
                        && ui
                            .add_enabled(
                                !busy,
                                Button::new("Curvas derivadas").frame_when_inactive(false),
                            )
                            .clicked();
                    let guide = ui
                        .add(Button::new("Guía").frame_when_inactive(false))
                        .clicked();
                    if open {
                        Some(HeaderAction::Open)
                    } else if verify {
                        Some(HeaderAction::Verify)
                    } else if guide {
                        Some(HeaderAction::Guide)
                    } else if derived {
                        Some(HeaderAction::Derived)
                    } else {
                        None
                    }
                })
                .inner
            })
            .inner
        })
        .inner
}

fn log_mark(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(34.0, 34.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 8, PALE_TEAL);
    let point = |x, y| rect.min + vec2(x, y);
    let ruler = Stroke::new(1.0, TEAL);
    painter.line_segment([point(9.0, 7.0), point(9.0, 27.0)], ruler);
    for y in [8.0, 14.0, 20.0, 26.0] {
        painter.line_segment([point(9.0, y), point(12.0, y)], ruler);
    }
    painter.add(egui::Shape::line(
        vec![
            point(18.0, 7.0),
            point(23.0, 11.0),
            point(16.0, 16.0),
            point(26.0, 21.0),
            point(19.0, 27.0),
        ],
        Stroke::new(1.8, TEAL),
    ));
}

fn welcome(ui: &mut Ui, busy: bool) -> bool {
    ui.add_space((ui.available_height() * 0.19).clamp(0.0, 118.0));
    ui.vertical_centered(|ui| {
        let width = ui.available_width().min(510.0);
        ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
            card()
                .inner_margin(26)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new("Explora un registro de pozo").size(28.0).strong());
                    ui.add_space(7.0);
                    ui.label(
                        RichText::new(
                            "Elige una curva y haz clic en una muestra para ver su valor y sus bytes originales.",
                        )
                        .size(16.0),
                    );
                    ui.add_space(17.0);
                    let click = ui
                        .add_enabled(!busy, primary("Elegir archivo DLIS"))
                        .clicked();
                    ui.add_space(8.0);
                    quiet(ui, "DLIS v1 · Lectura local, sin modificar el archivo");
                    click
                })
                .inner
        })
        .inner
    })
    .inner
}

fn workspace(
    ui: &mut Ui,
    session: &mut Session,
    track: &mut TrackControls,
    copied: &mut Option<(Instant, usize)>,
) -> ReadResult<bool> {
    let catalog = session.catalog();
    ui.add(Label::new(RichText::new(&catalog.name).size(20.0).strong()).truncate())
        .on_hover_text(&catalog.name);
    ui.horizontal_wrapped(|ui| {
        quiet(
            ui,
            format!(
                "{} archivos lógicos  ·  {} grupos graficables  ·  {} filas",
                integer(catalog.logical_files),
                integer(catalog.frames.len()),
                integer(catalog.frames.iter().map(|frame| frame.row_count).sum()),
            ),
        );
        if !catalog.skipped_frames.is_empty() {
            ui.label(
                RichText::new(format!(
                    "{} sin gráfica",
                    integer(catalog.skipped_frames.len()),
                ))
                .color(AMBER),
            )
            .on_hover_text("Abre «Grupos sin gráfica» al final del inspector.");
        }
        if catalog.skipped_private_records != 0 {
            ui.label(
                RichText::new(format!(
                    "{} registros privados omitidos",
                    integer(catalog.skipped_private_records),
                ))
                .color(AMBER),
            )
            .on_hover_text("El DLIS los marca como cifrados; las curvas públicas siguen visibles.");
        }
    });
    ui.add_space(4.0);
    ui.separator();
    ui.add_space(3.0);
    choose_tracks(ui, session, track)?;
    ui.add_space(9.0);

    let content_height = ui.available_height() - 34.0;
    let right_width = 348.0;
    let left_width = ui.available_width() - right_width - ui.spacing().item_spacing.x - 4.0;
    let panel = card();
    let inset = panel.total_margin().sum();
    let compare = ui
        .horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                vec2(left_width, content_height),
                Layout::top_down(Align::Min),
                |ui| {
                    panel
                        .show(ui, |ui| {
                            ui.set_width(left_width - inset.x);
                            track_panel(ui, session, track)
                        })
                        .inner
                },
            )
            .inner?;
            let compare = ui
                .allocate_ui_with_layout(
                    vec2(right_width, content_height),
                    Layout::top_down(Align::Min),
                    |ui| {
                        panel
                            .show(ui, |ui| {
                                let height = content_height - inset.y;
                                ui.set_width(right_width - inset.x);
                                ui.set_min_height(height);
                                ScrollArea::vertical()
                                    .max_height(height)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| inspector(ui, session, copied, track))
                                    .inner
                            })
                            .inner
                    },
                )
                .inner;
            Ok::<_, String>(compare)
        })
        .inner?;
    ui.add_space(7.0);
    let checksums = &session.catalog().checksums;
    if checksums.mismatched > 0 {
        ui.label(
            RichText::new(format!(
                "Integridad: {} de {} sumas de control no coinciden. Ver detalle en el inspector.",
                integer(checksums.mismatched),
                integer(checksums.present),
            ))
            .color(AMBER),
        );
    } else {
        quiet(ui, "El archivo se abre en modo de solo lectura.");
    }
    Ok(compare)
}

fn choose_tracks(ui: &mut Ui, session: &mut Session, track: &mut TrackControls) -> ReadResult<()> {
    let catalog = session.catalog();
    let mut frame = session.frame_id();
    let mut active = session.channel_id();
    let mut row = session.selected().row;
    let previous: Vec<_> = session
        .tracks()
        .iter()
        .map(|window| window.channel)
        .collect();
    let mut channels = previous.clone();
    let mut shortcut = false;
    ui.horizontal_wrapped(|ui| {
        frame = frame_picker(ui, catalog, frame);
        if frame != session.frame_id() {
            channels = vec![0];
            active = 0;
            row = 1;
            track.channel_filter.clear();
            track.open_crossplot = None;
        }
        let spec = &catalog.frames[frame];
        let single = (channels.len() == 1).then_some(active);
        if let Some(curve) = single_curve_picker(ui, spec, single, &mut track.channel_filter) {
            channels = vec![curve];
            active = curve;
        }
        compare_picker(ui, spec, &mut channels);
        if let Some(tracks) = spec.triple_combo_tracks()
            && ui
                .button("Triple combo")
                .on_hover_text("Abre GR, RHOB y NPHI del mismo grupo en tres pistas.")
                .clicked()
        {
            channels = tracks.to_vec();
            active = tracks[0];
            row = 1;
            shortcut = true;
        }
        let spectral = spec.spectral_tracks();
        if spectral.len() >= 2
            && ui
                .button("Espectro HNGS")
                .on_hover_text("Abre las curvas HNGS del grupo con unidades reconocidas.")
                .clicked()
        {
            channels.clone_from(&spectral);
            active = channels[0];
            row = 1;
            shortcut = true;
        }
        if spectral.len() >= 2
            && let Some(corrected) = spec.spectral_corrected_gamma()
            && corrected != spectral[0]
            && ui
                .button("HNGS con HCGR")
                .on_hover_text("Usa la gamma corregida HCGR en la primera pista, junto con Th, U y K disponibles.")
                .clicked()
        {
            channels = spectral;
            channels[0] = corrected;
            active = corrected;
            shortcut = true;
        }
        if let Some((example, tracks)) = session.colab_example()
            && ui
                .button("Ejemplo de Colab")
                .on_hover_text(
                    "Abre COMCEN.001 / lógico 1 en la fila 1, con GR, CALI, CAL2 y DEVI.",
                )
                .clicked()
        {
            frame = example;
            channels = tracks.to_vec();
            active = tracks[0];
            row = 1;
            shortcut = true;
        }
        if let Some((example, tracks)) = session.density_example()
            && ui
                .button("Caso densidad–neutrón")
                .on_hover_text(
                    "Abre COMCEN.010 en la fila 1 con RHOB y NPHI, y el cruce densidad–neutrón.",
                )
                .clicked()
        {
            frame = example;
            channels = tracks.to_vec();
            active = tracks[0];
            row = 1;
            shortcut = true;
            track.open_crossplot = Some(CrossplotKind::DensityNeutron);
            track
                .scales
                .entry((example, tracks[1]))
                .or_insert(track::ScaleMode::Inverted);
        }
        if let Some(study) = session.case_study()
            && ui.button("Ir al caso de GR").clicked()
        {
            (frame, active, row) = (study.frame, study.channel, study.row);
            channels = vec![active];
            shortcut = true;
        }
    });
    if shortcut
        || frame != session.frame_id()
        || active != session.channel_id()
        || channels != previous
    {
        let active_track = channels
            .iter()
            .position(|&channel| channel == active)
            .unwrap_or(0);
        session.show_tracks(frame, &channels, active_track, row)?;
        track.row_input = session.selected().row.to_string();
        track.profile = None;
        track.qc = None;
        track.unit_copied = None;
        if shortcut {
            track.show_raw = false;
        }
    }
    Ok(())
}

fn frame_picker(ui: &mut Ui, catalog: &Catalog, mut selected: usize) -> usize {
    let label = |frame: &FrameInfo| format!("{} / lógico {}", frame.label, frame.logical_file);
    ui.vertical(|ui| {
        quiet(ui, "Grupo de curvas");
        ComboBox::from_id_salt("frame")
            .width(210.0)
            .truncate()
            .selected_text(label(&catalog.frames[selected]))
            .show_ui(ui, |ui| {
                for (id, frame) in catalog.frames.iter().enumerate() {
                    ui.selectable_value(
                        &mut selected,
                        id,
                        format!(
                            "{} · {} ({})",
                            label(frame),
                            frame.axis.label(),
                            frame.depth.name,
                        ),
                    )
                    .on_hover_text(&frame.name);
                }
            });
    });
    selected
}

fn single_curve_picker(
    ui: &mut Ui,
    frame: &FrameInfo,
    single: Option<usize>,
    filter: &mut String,
) -> Option<usize> {
    let selected_text = single.map_or_else(
        || "Elegir una…".to_owned(),
        |id| {
            let channel = &frame.channels[id];
            format!("{}{}", channel.name, unit_suffix(channel.unit.as_deref()))
        },
    );
    ui.vertical(|ui| {
        quiet(ui, "Ver una curva");
        ComboBox::from_id_salt("channel")
            .width(128.0)
            .height(340.0)
            .truncate()
            .selected_text(selected_text)
            .show_ui(ui, |ui| {
                ui.add(
                    TextEdit::singleline(filter)
                        .hint_text("Filtrar nombre, unidad o familia")
                        .desired_width(320.0),
                );
                let needle = filter.trim().to_lowercase();
                let mut selected = None;
                for (id, channel) in frame.channels.iter().enumerate() {
                    let family = channel_family(&channel.name, channel.unit.as_deref());
                    let searchable = format!(
                        "{} {} {} {}",
                        channel.name,
                        channel.description.as_deref().unwrap_or(""),
                        channel.unit.as_deref().unwrap_or(""),
                        family.label(),
                    )
                    .to_lowercase();
                    if !needle.is_empty() && !searchable.contains(&needle) {
                        continue;
                    }
                    if ui
                        .selectable_label(single == Some(id), channel_label(channel))
                        .on_hover_text(format!(
                            "Origen {} · copia {}",
                            channel.origin, channel.copy
                        ))
                        .clicked()
                    {
                        selected = Some(id);
                    }
                }
                selected
            })
            .inner
            .flatten()
    })
    .inner
}

fn channel_label(channel: &ChannelInfo) -> String {
    let unit = unit_suffix(channel.unit.as_deref());
    let tag = match channel_family(&channel.name, channel.unit.as_deref()) {
        ChannelFamily::SpectralGamma => "[HNGS] ",
        ChannelFamily::Thorium => "[Th] ",
        ChannelFamily::Uranium => "[U] ",
        ChannelFamily::Potassium => "[K] ",
        _ => "",
    };
    match &channel.description {
        Some(description) => format!("{tag}{}{unit} — {description}", channel.name),
        None => format!("{tag}{}{unit}", channel.name),
    }
}

fn compare_picker(ui: &mut Ui, spec: &FrameInfo, channels: &mut Vec<usize>) {
    if spec.channels.len() < 2 {
        return;
    }
    ComboBox::from_id_salt("compare")
        .height(310.0)
        .selected_text(if channels.len() == 1 {
            "Comparar curvas".to_owned()
        } else {
            format!("Comparar curvas ({})", channels.len())
        })
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show_ui(ui, |ui| {
            quiet(ui, "Elige hasta cuatro pistas.");
            for (channel, metadata) in spec.channels.iter().enumerate() {
                let mut visible = channels.contains(&channel);
                let can_change = if visible {
                    channels.len() > 1
                } else {
                    channels.len() < track::MAX_TRACKS
                };
                if ui
                    .add_enabled(
                        can_change,
                        egui::Checkbox::new(&mut visible, channel_label(metadata)),
                    )
                    .on_hover_text(format!(
                        "Origen {} · copia {}",
                        metadata.origin, metadata.copy
                    ))
                    .changed()
                {
                    if visible {
                        channels.push(channel);
                    } else {
                        channels.retain(|&id| id != channel);
                    }
                }
            }
        });
}

fn track_panel(ui: &mut Ui, session: &mut Session, track: &mut TrackControls) -> ReadResult<()> {
    let mut full_profile = track.profile.is_some();
    let frame = session.frame();
    ui.horizontal_wrapped(|ui| {
        let title = match (frame.axis, session.tracks().len() == 1) {
            (AxisKind::MeasuredDepth, true) => "Pista de profundidad",
            (AxisKind::MeasuredDepth, false) => "Curvas por profundidad",
            (AxisKind::Time, true) => "Pista de tiempo",
            (AxisKind::Time, false) => "Curvas por tiempo",
        };
        ui.label(RichText::new(title).size(19.0).strong());
        ui.add_space(6.0);
        ui.selectable_value(&mut full_profile, false, "Tramo");
        ui.selectable_value(&mut full_profile, true, "Perfil completo");
        if frame.spectral_pair().is_some()
            && ui
                .button("Th–K")
                .on_hover_text("Compara torio y potasio y consulta sus lecturas originales.")
                .clicked()
        {
            track.open_crossplot = Some(CrossplotKind::ThoriumPotassium);
        }
        if frame.density_neutron_pair().is_some()
            && ui
                .button("Densidad–neutrón")
                .on_hover_text("Compara densidad y neutrón y consulta sus lecturas originales.")
                .clicked()
        {
            track.open_crossplot = Some(CrossplotKind::DensityNeutron);
        }
    });
    quiet(
        ui,
        format!(
            "Intervalo del grupo: {}–{}{}",
            decimal(frame.min_depth, 3),
            decimal(frame.max_depth, 3),
            unit_suffix(frame.depth.unit.as_deref()),
        ),
    );
    let mut show_raw = track.show_raw;
    if session
        .tracks()
        .iter()
        .any(|window| session.is_study_channel(window.channel))
    {
        ui.checkbox(&mut show_raw, "Dibujar −999,25 en la escala")
            .on_hover_text("Si se oculta, aparece un hueco. El valor y los bytes se conservan.");
    }
    let scale_changed = track.scale_picker(ui, session);
    if show_raw != track.show_raw || scale_changed {
        track.profile = None;
    }
    if full_profile {
        if track.profile.is_none() {
            track.profile = Some(track::Profile::read(session, track, show_raw)?);
        }
        quiet(
            ui,
            "Mínimo y máximo por franja del eje. Haz clic para acercarte a una muestra.",
        );
    } else {
        track.profile = None;
        navigate(ui, session, &mut track.row_input)?;
    }
    track.show_raw = show_raw;
    ui.add_space(8.0);
    let plot_height = (ui.available_height() - 34.0).max(154.0);
    if let Some(pick) = track::plot(ui, session, track, plot_height) {
        if let Some(row) = pick.row {
            if full_profile {
                session.go_to(pick.track, row)?;
                track.profile = None;
            } else {
                session.select_visible_on(pick.track, row - session.samples()[0].row);
            }
        } else {
            session.select_visible_on(pick.track, session.selected_index());
        }
        track.row_input = session.selected().row.to_string();
        ui.ctx().request_repaint();
    }
    if !full_profile {
        quiet(
            ui,
            "Haz clic en una muestra para ver sus bytes. Las flechas recorren el tramo.",
        );
    }
    Ok(())
}

fn navigate(ui: &mut Ui, session: &mut Session, row_input: &mut String) -> ReadResult<()> {
    let samples = session.samples();
    let first = samples[0].row;
    let last = first + samples.len() - 1;
    let half = samples.len().div_ceil(2);
    let total = session.frame().row_count;
    quiet(
        ui,
        format!(
            "Filas {}–{} de {}",
            integer(first),
            integer(last),
            integer(total)
        ),
    );
    let target = ui
        .horizontal_wrapped(|ui| {
            let prev = ui.add_enabled(first > 1, Button::new("Tramo anterior"));
            let next = ui.add_enabled(last < total, Button::new("Tramo siguiente"));
            ui.add_space(4.0);
            ui.label("Fila");
            let input = ui.add(
                TextEdit::singleline(row_input)
                    .desired_width(66.0)
                    .background_color(PAPER)
                    .char_limit(16),
            );
            let row = row_input
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|row| (1..=total).contains(row));
            let jump = ui
                .add_enabled(row.is_some(), Button::new("Ir"))
                .on_disabled_hover_text(format!("Escribe una fila entre 1 y {total}, sin puntos."));
            if prev.clicked() {
                Some(first.saturating_sub(half))
            } else if next.clicked() {
                Some(last + half)
            } else if jump.clicked()
                || (input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)))
            {
                row
            } else {
                None
            }
        })
        .inner;
    if let Some(row) = target {
        session.go_to(session.active_track(), row)?;
        *row_input = session.selected().row.to_string();
    }
    Ok(())
}

fn inspector(
    ui: &mut Ui,
    session: &Session,
    copied: &mut Option<(Instant, usize)>,
    track: &mut TrackControls,
) -> bool {
    let show_raw = track.show_raw;
    let sample = session.selected();
    let source = &sample.evidence;
    let frame = session.frame();
    let curve = session.channel();
    ui.label(RichText::new("Evidencia de la muestra").size(19.0).strong());
    quiet(
        ui,
        format!(
            "Fila {}  ·  {} / {}",
            integer(sample.row),
            frame.label,
            curve.name
        ),
    );
    ui.add_space(10.0);
    let depth = format!(
        "{}{}",
        decimal(sample.depth, 6),
        unit_suffix(frame.depth.unit.as_deref())
    );
    let value = format!(
        "{}{}",
        decimal(sample.value, 6),
        unit_suffix(curve.unit.as_deref())
    );
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            quiet(ui, format!("{} ({})", frame.axis.label(), frame.depth.name));
            ui.label(RichText::new(depth).size(20.0).strong())
                .on_hover_text(sample.depth.to_string());
        });
        ui.add_space(9.0);
        ui.vertical(|ui| {
            quiet(ui, format!("Valor leído ({})", curve.name));
            ui.label(RichText::new(value).size(20.0).strong())
                .on_hover_text(sample.value.to_string());
        });
    });
    if ui
        .small_button("Copiar ficha de unidad")
        .on_hover_text("Copia el valor, la unidad, la conversión y su factor sin alterar el dato.")
        .clicked()
    {
        ui.ctx()
            .copy_text(session.unit_card(session.channel_id(), sample));
        track.unit_copied = Some((Instant::now(), source.value_offset));
    }
    if track.unit_copied.is_some_and(|(at, offset)| {
        offset == source.value_offset && at.elapsed() < Duration::from_secs(2)
    }) {
        ui.label(RichText::new("Ficha de unidad copiada al portapapeles.").color(TEAL));
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
    ui.add_space(8.0);
    if session.possible_gap(sample) {
        Frame::new()
            .fill(PALE_AMBER)
            .corner_radius(6)
            .inner_margin(9)
            .show(ui, |ui| {
                ui.label(RichText::new("Posible hueco").strong().color(AMBER));
                ui.label(if show_raw {
                    "La pista dibuja el valor en la escala; los bytes se conservan."
                } else {
                    "La pista omite el valor de la escala; los bytes se conservan."
                });
            });
        ui.add_space(8.0);
    } else if !sample.value.is_finite() {
        quiet(
            ui,
            "Valor no finito. Se conserva en la evidencia y se omite de la escala.",
        );
    }
    if let Some((channel, unit)) = frame.spectral_potassium()
        && channel == session.channel_id()
    {
        show_potassium_reading(ui, unit, sample.value);
    }
    if frame.spectral_uranium() == Some(session.channel_id())
        && sample.value.is_finite()
        && sample.value < 0.0
    {
        Frame::new()
            .fill(PALE_AMBER)
            .corner_radius(6)
            .inner_margin(9)
            .show(ui, |ui| {
                ui.label(RichText::new("Uranio negativo").strong().color(AMBER));
                ui.label(
                    "El visor conserva el valor guardado. Para explicar el signo \
                     hace falta revisar la medición y su procesamiento.",
                );
            });
        ui.add_space(8.0);
    }
    let mut copied_now = false;
    Frame::new()
        .fill(PALE_TEAL)
        .corner_radius(8)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Bytes originales").strong());
            let hex = hex_bytes(&source.value_bytes);
            ui.label(RichText::new(&hex).monospace().size(21.0).strong());
            ui.horizontal_wrapped(|ui| {
                let location = physical_location(source.value_offset, &source.value_parts);
                ui.label(RichText::new(location).monospace());
                if ui.small_button("Copiar bytes").clicked() {
                    ui.ctx().copy_text(hex.clone());
                }
                if ui.small_button("Copiar ficha").clicked() {
                    ui.ctx().copy_text(session.evidence_card(show_raw));
                    copied_now = true;
                }
            });
            quiet(
                ui,
                if source.value_parts.is_empty() {
                    "El offset cuenta bytes desde el inicio del archivo."
                } else {
                    "El valor cruza segmentos. Los intervalos excluyen su extremo final."
                },
            );
        });
    if copied_now {
        *copied = Some((Instant::now(), source.value_offset));
    }
    if copied.is_some_and(|(at, offset)| {
        offset == source.value_offset && at.elapsed() < Duration::from_secs(2)
    }) {
        ui.label(RichText::new("Ficha copiada al portapapeles.").color(TEAL));
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
    if track
        .audit_copied
        .is_some_and(|at| at.elapsed() < Duration::from_secs(2))
    {
        ui.label(RichText::new("Auditoría copiada al portapapeles.").color(TEAL));
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
    let compare = ui
        .horizontal_wrapped(|ui| {
            let compare = ui
                .button("Buscar coincidencias")
                .on_hover_text("Coteja toda esta curva con otras del DLIS, byte a byte.")
                .clicked();
            if ui
                .add_enabled(
                    track.vsh.export_available,
                    Button::new("Exportar curva original"),
                )
                .on_hover_text(
                    "Guarda un CSV con todas las lecturas, incluso las omitidas por la escala.",
                )
                .clicked()
            {
                track.export_reading = true;
            }
            if ui
                .small_button("Copiar auditoría")
                .on_hover_text("Copia las acciones de la sesión con archivo, hash y hora Unix.")
                .clicked()
            {
                ui.ctx().copy_text(session.audit_csv());
                track.audit_copied = Some(Instant::now());
            }
            if ui
                .small_button("Guardar auditoría")
                .on_hover_text("Guarda el registro en un CSV nuevo.")
                .clicked()
            {
                track.audit_requested = true;
            }
            compare
        })
        .inner;
    vsh_section(ui, session, &mut track.vsh);
    qc_section(ui, session, track);
    ui.add_space(8.0);
    egui::CollapsingHeader::new("Cómo se leyó")
        .default_open(true)
        .show(ui, |ui| {
            detail(ui, "Registro visible", offset(source.visible_record_offset));
            detail(ui, "Segmento de FRAMENO", offset(source.segment_offset));
            detail(
                ui,
                "Número grabado",
                format!(
                    "{} · empieza en {}",
                    sample.frame_number,
                    offset(source.frame_number_offset)
                ),
            );
            detail(
                ui,
                "Bytes del eje en",
                physical_location(source.depth_offset, &source.depth_parts),
            );
            detail(
                ui,
                "Posición en fila",
                format!("+{} bytes", curve.position_in_row),
            );
            detail(
                ui,
                "Dimensión",
                if curve.scalar {
                    "escalar".to_string()
                } else if curve.dimension.is_empty() {
                    "sin declarar (no escalar)".to_string()
                } else {
                    format!(
                        "{:?} · {} elementos",
                        curve.dimension,
                        curve.dimension.iter().product::<usize>()
                    )
                },
            );
            detail(
                ui,
                "Representación",
                format!(
                    "{} ({:02X})",
                    curve.representation, curve.representation_code
                ),
            );
            detail(ui, "Offset del código", offset(curve.code_offset));
            if let Some(position) = curve.unit_offset {
                detail(ui, "Offset de la unidad", offset(position));
            }
            show_channel_metadata(ui, curve);
        });
    egui::CollapsingHeader::new("Bits e identidad del grupo").show(ui, |ui| {
        quiet(
            ui,
            "Cada bloque de 8 bits representa un byte, en el orden del archivo.",
        );
        for part in source.value_bytes.chunks(4) {
            let bits = part
                .iter()
                .map(|byte| format!("{byte:08b}"))
                .collect::<Vec<_>>()
                .join(" ");
            ui.monospace(bits);
        }
        ui.label(format!(
            "Archivo lógico {} · origen {} · copia {}",
            frame.logical_file, frame.origin, frame.copy
        ));
        ui.monospace(&frame.name);
        ui.label(format!(
            "{}: {} · {}",
            frame.axis.label(),
            frame.depth.name,
            frame.depth.representation
        ));
        ui.monospace(hex_bytes(&source.depth_bytes));
        ui.label(format!(
            "Canal: origen {} · copia {}",
            curve.origin, curve.copy
        ));
    });
    show_vector_channels(ui, frame);
    if frame.unplotted_channels != 0 {
        quiet(
            ui,
            format!(
                "{} canales de este grupo ocupan bytes y quedan fuera de la gráfica.",
                integer(frame.unplotted_channels),
            ),
        );
    }
    let skipped = &session.catalog().skipped_frames;
    if !skipped.is_empty() {
        egui::CollapsingHeader::new("Grupos sin gráfica").show(ui, |ui| {
            for frame in skipped {
                ui.label(format!(
                    "{} / lógico {}: {}",
                    frame.label, frame.logical_file, frame.reason
                ));
            }
        });
    }
    integrity(ui, session.catalog(), session.case_study().is_some());
    compare
}

fn show_channel_metadata(ui: &mut Ui, curve: &ChannelInfo) {
    detail(
        ui,
        "Unidad declarada",
        curve
            .unit
            .as_deref()
            .filter(|unit| !unit.is_empty())
            .unwrap_or("Sin declarar"),
    );
    if let Some(description) = &curve.description {
        detail(ui, "Descripción del canal", description);
    }
    let source = curve.source.as_ref().map_or_else(
        || "Sin referencia declarada".into(),
        |reference| {
            format!(
                "{} {} [{},{}] en {}",
                reference.kind,
                reference.name,
                reference.origin,
                reference.copy,
                offset(reference.offset),
            )
        },
    );
    detail(ui, "Fuente declarada (SOURCE)", source);
}

fn qc_section(ui: &mut Ui, session: &Session, track: &mut TrackControls) {
    egui::CollapsingHeader::new("QC de la curva").show(ui, |ui| {
        let key = (session.frame_id(), session.channel_id());
        if track
            .qc
            .as_ref()
            .is_none_or(|(frame, channel, _)| (*frame, *channel) != key)
        {
            track.qc = Some((key.0, key.1, session.curve_qc()));
        }
        let Some((_, _, result)) = &track.qc else {
            return;
        };
        let qc = match result {
            Ok(qc) => qc,
            Err(error) => {
                ui.colored_label(AMBER, error);
                return;
            }
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(format!(
                "{} filas · {} finitas · {} no finitas · {} ceros · {} negativos",
                integer(qc.rows),
                integer(qc.finite),
                integer(qc.non_finite),
                integer(qc.zeros),
                integer(qc.negatives),
            ));
            if ui
                .small_button("Copiar QC")
                .on_hover_text("Copia conteos y primeras señales con bytes y offsets.")
                .clicked()
            {
                match qc_report(session, qc) {
                    Ok(text) => {
                        ui.ctx().copy_text(text);
                        track.qc_copied = Some(Instant::now());
                    }
                    Err(error) => {
                        ui.colored_label(AMBER, error);
                    }
                }
            }
        });
        if let Some(reference) = qc.reference {
            quiet(
                ui,
                format!("Referencia: {reference}. No es una regla universal."),
            );
        }
        if qc.unit_missing {
            ui.colored_label(
                AMBER,
                "La curva no declara unidad. La comparación es solo numérica.",
            );
        }
        if let (Some(minimum), Some(maximum)) = (qc.minimum, qc.maximum) {
            quiet(
                ui,
                format!(
                    "Rango observado: {}{} .. {}{}",
                    decimal(minimum, 6),
                    unit_suffix(session.channel().unit.as_deref()),
                    decimal(maximum, 6),
                    unit_suffix(session.channel().unit.as_deref()),
                ),
            );
        }
        if qc.flags.is_empty() {
            ui.colored_label(TEAL, "Sin señales de QC en esta curva.");
        } else {
            quiet(
                ui,
                format!(
                    "{} filas marcadas; se muestran las primeras {}.",
                    integer(qc.flagged),
                    qc.flags.len().min(8)
                ),
            );
            for flag in qc.flags.iter().take(8) {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(format!(
                        "fila {} · {} · {}",
                        integer(flag.row),
                        decimal(flag.value, 6),
                        flag.kind.label()
                    ));
                    match session.read_sample(session.channel_id(), flag.row) {
                        Ok(sample) => {
                            ui.monospace(hex_bytes(&sample.evidence.value_bytes));
                            if ui.small_button("Ficha").clicked() {
                                match session.evidence_card_at(session.channel_id(), flag.row) {
                                    Ok(card) => ui.ctx().copy_text(card),
                                    Err(error) => {
                                        ui.colored_label(AMBER, error);
                                    }
                                }
                            }
                        }
                        Err(error) => {
                            ui.colored_label(AMBER, error);
                        }
                    }
                });
            }
        }
        if track
            .qc_copied
            .is_some_and(|at| at.elapsed() < Duration::from_secs(2))
        {
            ui.label(RichText::new("QC copiado al portapapeles.").color(TEAL));
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
    });
}

fn qc_report(session: &Session, qc: &CurveQc) -> ReadResult<String> {
    let frame = session.frame();
    let curve = session.channel();
    let mut text = format!(
        "\
QC de la curva · Visor DLIS
Versión: 1
Archivo: {}
SHA-256: {}
Grupo: {} / lógico {} (origen {}, copia {})
Curva: {}{} (origen {}, copia {})
Referencia: {}
Unidad declarada: {}
Filas: {}
Finitas: {}
No finitas: {}
Ceros: {}
Negativos: {}
Fuera de referencia: {}
Filas marcadas: {}
Rango observado: {}
Nota: informe de sesión; no sustituye el CSV ni el pasaporte verificable.
Primeras señales:
",
        session.catalog().name,
        session.catalog().sha256,
        frame.label,
        frame.logical_file,
        frame.origin,
        frame.copy,
        curve.name,
        unit_suffix(curve.unit.as_deref()),
        curve.origin,
        curve.copy,
        qc.reference.unwrap_or("sin referencia"),
        curve.unit.as_deref().unwrap_or("sin declarar"),
        integer(qc.rows),
        integer(qc.finite),
        integer(qc.non_finite),
        integer(qc.zeros),
        integer(qc.negatives),
        integer(qc.outside_reference),
        integer(qc.flagged),
        qc.minimum.zip(qc.maximum).map_or_else(
            || "sin datos finitos".into(),
            |(minimum, maximum)| format!(
                "{}{} .. {}{}",
                decimal(minimum, 6),
                unit_suffix(curve.unit.as_deref()),
                decimal(maximum, 6),
                unit_suffix(curve.unit.as_deref())
            )
        ),
    );
    for flag in qc.flags.iter().take(20) {
        let sample = session.read_sample(session.channel_id(), flag.row)?;
        text.push_str(&format!(
            "fila {} · {} · {} · {} en {}\n",
            integer(flag.row),
            decimal(flag.value, 6),
            flag.kind.label(),
            hex_bytes(&sample.evidence.value_bytes),
            physical_location(sample.evidence.value_offset, &sample.evidence.value_parts),
        ));
    }
    Ok(text)
}

fn show_vector_channels(ui: &mut Ui, frame: &FrameInfo) {
    if frame.vector_channels.is_empty() {
        return;
    }
    egui::CollapsingHeader::new(format!(
        "Canales vectoriales ({})",
        frame.vector_channels.len()
    ))
    .show(ui, |ui| {
        quiet(
            ui,
            "Ocupan bytes en la fila, pero no se grafican como una curva escalar.",
        );
        for channel in &frame.vector_channels {
            let elements = if channel.dimension.is_empty() {
                "sin dimensión".to_string()
            } else {
                format!(
                    "dimensión {:?} · {} elementos",
                    channel.dimension,
                    channel.dimension.iter().product::<usize>()
                )
            };
            ui.horizontal_wrapped(|ui| {
                ui.monospace(&channel.name);
                ui.label(format!("{elements} · {}", channel.representation));
            });
            let source = channel
                .source
                .as_ref()
                .map_or("sin SOURCE", |source| source.name.as_str());
            quiet(
                ui,
                format!(
                    "código {} en {} · unidad {} · origen {} · copia {} · +{} bytes · SOURCE {}",
                    channel.representation_code,
                    offset(channel.code_offset),
                    channel.unit.as_deref().unwrap_or("sin declarar"),
                    channel.origin,
                    channel.copy,
                    channel.position_in_row,
                    source,
                ),
            );
        }
    });
}

fn show_potassium_reading(ui: &mut Ui, unit: PotassiumUnit, value: f64) {
    if !value.is_finite() {
        return;
    }
    let percent = unit.to_percent(value);
    match unit {
        PotassiumUnit::Fraction if percent.is_finite() => quiet(
            ui,
            format!(
                "K (%) = HFK × 100 = {} %. La pista conserva la fracción.",
                decimal(percent, 6)
            ),
        ),
        PotassiumUnit::Fraction => {
            quiet(ui, "La conversión a porcentaje desborda el rango numérico.")
        }
        PotassiumUnit::Percent => quiet(ui, "HFK ya está en %; se usa el valor leído."),
    };
    if !(0.0..=100.0).contains(&percent) {
        ui.colored_label(
            AMBER,
            "Potasio fuera de 0–100 %. La lectura original se conserva.",
        );
    }
}

fn vsh_section(ui: &mut Ui, session: &Session, vsh: &mut VshControls) {
    let frame = session.frame();
    let channel = session.channel_id();
    let curve = session.channel();
    let key = (session.frame_id(), channel);
    if vsh.history_key != Some(key) {
        vsh.history.clear();
        vsh.history_key = Some(key);
    }
    if !frame.is_gamma_ray_for_vsh(channel) {
        let family = channel_family(&curve.name, curve.unit.as_deref());
        if family == ChannelFamily::GammaRay
            || curve.name.eq_ignore_ascii_case("HSGR")
            || curve.name.eq_ignore_ascii_case("HCGR")
        {
            ui.add_space(6.0);
            quiet(
                ui,
                "Vsh no disponible: esta curva GR no declara unidad gAPI o API.",
            );
        }
        return;
    }

    ui.add_space(8.0);
    Frame::new()
        .fill(PAPER)
        .corner_radius(6)
        .inner_margin(10)
        .show(ui, |ui| {
            ui.label(RichText::new("Cálculo Vsh (índice lineal)").strong());
            quiet(ui, "Vsh = (GR − GRmin) / (GRmax − GRmin)");
            quiet(ui, "Parámetros elegidos por ti; no vienen del DLIS.");
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("GRmin");
                let min_edit = ui.add(
                    TextEdit::singleline(&mut vsh.gr_min_input)
                        .id_salt("vsh_gr_min")
                        .desired_width(64.0)
                        .hint_text("ej. 20")
                        .background_color(Color32::WHITE)
                        .char_limit(16),
                );
                ui.label("GRmax");
                let max_edit = ui.add(
                    TextEdit::singleline(&mut vsh.gr_max_input)
                        .id_salt("vsh_gr_max")
                        .desired_width(64.0)
                        .hint_text("ej. 150")
                        .background_color(Color32::WHITE)
                        .char_limit(16),
                );
                ui.label(curve.unit.as_deref().unwrap_or("gAPI"));
                if min_edit.changed() || max_edit.changed() {
                    vsh.passport_error = None;
                }
            });
            if ui
                .checkbox(&mut vsh.clip_to_unit, "Recortar resultado a 0–1 v/v")
                .on_hover_text(
                    "Desactivado por defecto: conserva valores fuera de 0–1 para detectar extremos.",
                )
                .changed()
            {
                vsh.passport_error = None;
            }
            vsh_result_ui(ui, session, vsh);
        });
}

fn vsh_history_ui(ui: &mut Ui, vsh: &mut VshControls) {
    if vsh.history.is_empty() {
        return;
    }
    let mut restore = None;
    egui::CollapsingHeader::new(format!("Historial de Vsh ({})", vsh.history.len())).show(
        ui,
        |ui| {
            for (index, snapshot) in vsh.history.iter().enumerate().rev() {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(snapshot.summary());
                    if ui.small_button("Restaurar").clicked() {
                        restore = Some(index);
                    }
                });
            }
        },
    );
    if let Some(index) = restore
        && let Some(snapshot) = vsh.history.get(index)
    {
        vsh.gr_min_input = snapshot.gr_min.to_string();
        vsh.gr_max_input = snapshot.gr_max.to_string();
        vsh.clip_to_unit = snapshot.clip_to_unit;
        vsh.passport_error = None;
    }
}

fn parse_vsh_parameters(vsh: &VshControls) -> Option<ReadResult<VshParameters>> {
    let min_text = vsh.gr_min_input.trim();
    let max_text = vsh.gr_max_input.trim();
    if min_text.is_empty() || max_text.is_empty() {
        return None;
    }
    let gr_min = min_text.replace(',', ".").parse::<f64>();
    let gr_max = max_text.replace(',', ".").parse::<f64>();
    let (Ok(gr_min), Ok(gr_max)) = (gr_min, gr_max) else {
        return Some(Err("Escribe GRmin y GRmax como números válidos.".into()));
    };
    Some(VshParameters::new(gr_min, gr_max, vsh.clip_to_unit))
}

fn vsh_result_ui(ui: &mut Ui, session: &Session, vsh: &mut VshControls) {
    let parameters = match parse_vsh_parameters(vsh) {
        None => {
            quiet(ui, "Ingresa GRmin y GRmax para calcular Vsh.");
            return;
        }
        Some(Err(error)) => {
            ui.colored_label(AMBER, error);
            return;
        }
        Some(Ok(parameters)) => parameters,
    };

    let sample = session.selected();
    if !sample.value.is_finite() {
        ui.colored_label(AMBER, "La lectura de GR no es finita; no se calcula Vsh.");
    } else {
        let eval = parameters.evaluate(sample.value);
        ui.horizontal_wrapped(|ui| {
            ui.strong("Vsh");
            ui.label(format!(
                "= {} v/v · {} %",
                decimal(eval.value, 6),
                decimal(eval.value * 100.0, 3)
            ));
        });
        if eval.out_of_range {
            let note = if parameters.clip_to_unit {
                format!(
                    "Recortado a 0–1 v/v (sin recorte: {} v/v).",
                    decimal(eval.raw, 6)
                )
            } else {
                "Fuera de 0–1 v/v; se conserva sin recortar.".to_string()
            };
            ui.colored_label(AMBER, note);
        }
        if ui
            .small_button("Copiar pasaporte Vsh")
            .on_hover_text(
                "Copia la fórmula, GRmin, GRmax, recorte y lectura de GR para cotejarlos.",
            )
            .clicked()
        {
            match session.vsh_card_at(session.channel_id(), sample.row, parameters) {
                Ok(card) => {
                    ui.ctx().copy_text(card);
                    vsh.copied_at = Some((Instant::now(), session.channel_id(), sample.row));
                    vsh.passport_error = None;
                }
                Err(error) => vsh.passport_error = Some(error),
            }
        }
        if ui
            .small_button("Guardar en historial")
            .on_hover_text("Conserva este cálculo aunque cambies GRmin o GRmax.")
            .clicked()
        {
            vsh.remember(VshSnapshot {
                gr_min: parameters.gr_min,
                gr_max: parameters.gr_max,
                clip_to_unit: parameters.clip_to_unit,
                row: sample.row,
                raw: eval.raw,
                value: eval.value,
            });
        }
        vsh_history_ui(ui, vsh);
        if vsh.copied_at.is_some_and(|(at, channel, row)| {
            channel == session.channel_id()
                && row == sample.row
                && at.elapsed() < Duration::from_secs(2)
        }) {
            ui.label(RichText::new("Pasaporte Vsh copiado al portapapeles.").color(TEAL));
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
        if let Some(error) = &vsh.passport_error {
            ui.colored_label(AMBER, error);
        }
    }

    if ui
        .add_enabled(
            vsh.export_available,
            Button::new("Exportar Vsh a CSV").small(),
        )
        .on_hover_text(
            "Guarda todas las filas de esta curva del grupo, con sus datos y procedencia.",
        )
        .clicked()
    {
        vsh.export_requested = Some(parameters);
    }
    if ui
        .small_button("Guardar configuración Vsh")
        .on_hover_text("Abre Curvas derivadas para nombrar y comparar estos parámetros.")
        .clicked()
    {
        vsh.stage_derived = Some(parameters);
    }

    let key = (
        session.frame_id(),
        session.channel_id(),
        parameters.gr_min.to_bits(),
        parameters.gr_max.to_bits(),
    );
    if vsh
        .summary
        .as_ref()
        .is_none_or(|(f, c, min, max, _)| (*f, *c, *min, *max) != key)
    {
        let computed = session.vsh_summary(session.channel_id(), parameters);
        vsh.summary = Some((key.0, key.1, key.2, key.3, computed));
    }
    if let Some((_, _, _, _, Ok(summary))) = &vsh.summary {
        quiet(
            ui,
            format!(
                "Grupo: {} filas · {} no finitas · {} < 0 · {} > 1 (conservadas en la pista).",
                integer(summary.total_rows),
                integer(summary.non_finite),
                integer(summary.below_zero),
                integer(summary.above_one),
            ),
        );
    }
    quiet(
        ui,
        "No identifica litología ni tipo de arcilla; depende de GRmin y GRmax elegidos.",
    );
}

fn integrity(ui: &mut Ui, catalog: &Catalog, matches_rea: bool) {
    egui::CollapsingHeader::new("Identidad e integridad del archivo").show(ui, |ui| {
        let checksums = &catalog.checksums;
        ui.label(format!("{} bytes · SHA-256", integer(catalog.bytes)));
        ui.monospace(&catalog.sha256);
        ui.label(format!(
            "Comparación de segmentos (RP66): {} sumas presentes, {} discrepancias.",
            integer(checksums.present),
            integer(checksums.mismatched),
        ));
        if catalog.skipped_private_records != 0 {
            quiet(
                ui,
                format!(
                    "Registros privados cifrados omitidos: {}.",
                    integer(catalog.skipped_private_records),
                ),
            );
        }
        if matches_rea {
            quiet(ui, "La huella coincide con la inspección de REA.");
            ui.add(Label::new(RichText::new(REA_EVIDENCE).monospace()).wrap());
        }
    });
}

fn detail(ui: &mut Ui, label: &str, value: impl Into<RichText>) {
    ui.horizontal_wrapped(|ui| {
        quiet(ui, label);
        ui.monospace(value);
    });
}

fn card() -> Frame {
    Frame::new()
        .fill(Color32::WHITE)
        .stroke(Stroke::new(1.0, GRID))
        .corner_radius(10)
        .inner_margin(14)
}

fn primary(text: &str) -> Button<'_> {
    Button::new(RichText::new(text).strong().color(Color32::WHITE))
        .fill(TEAL)
        .corner_radius(7)
        .min_size(vec2(104.0, 32.0))
}

fn quiet(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(MUTE));
}
