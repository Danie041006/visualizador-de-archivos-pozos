//! Shared visual language for the desktop, dialogs and scientific plots.
use eframe::egui::{
    self, Align2, Button, Color32, Context, FontData, FontDefinitions, FontFamily, FontId, Frame,
    RichText, Stroke, TextStyle, Ui, Window, vec2,
};

pub(super) const INK: Color32 = Color32::from_rgb(232, 241, 247);
pub(super) const MUTE: Color32 = Color32::from_rgb(162, 183, 197);
pub(super) const TEAL: Color32 = Color32::from_rgb(111, 230, 200);
pub(super) const AMBER: Color32 = Color32::from_rgb(255, 203, 131);
pub(super) const PALE_AMBER: Color32 = Color32::from_rgb(59, 43, 30);
pub(super) const PALE_TEAL: Color32 = Color32::from_rgb(24, 53, 58);
pub(super) const PAPER: Color32 = Color32::from_rgb(12, 23, 34);
pub(super) const GRID: Color32 = Color32::from_rgb(33, 52, 67);
pub(super) const GRID_MAJOR: Color32 = Color32::from_rgb(53, 76, 92);
pub(super) const EDGE: Color32 = Color32::from_rgb(56, 80, 97);
pub(super) const SURFACE: Color32 = Color32::from_rgb(22, 36, 50);
pub(super) const SKY: Color32 = Color32::from_rgb(128, 190, 255);
const PINK: Color32 = Color32::from_rgb(250, 165, 190);
const LILAC: Color32 = Color32::from_rgb(200, 176, 255);
const GLASS: Color32 = Color32::from_rgba_premultiplied(18, 30, 43, 222);
const SHADE: egui::epaint::Shadow = egui::epaint::Shadow {
    offset: [0, 8],
    blur: 24,
    spread: 1,
    color: Color32::from_black_alpha(100),
};

pub(super) fn track_color(index: usize) -> Color32 {
    [TEAL, SKY, PINK, LILAC][index]
}

pub(super) fn apply(ctx: &Context) {
    ctx.set_fonts(fonts());
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals());
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = vec2(8.0, 6.0);
        style.spacing.button_padding = vec2(10.0, 5.0);
        style.spacing.interact_size = vec2(34.0, 26.0);
        style.spacing.menu_margin = 10.into();
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Button, heading_font(12.5));
        style
            .text_styles
            .insert(TextStyle::Heading, heading_font(18.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.0));
    });
}

fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "inter".into(),
        FontData::from_static(include_bytes!("../../assets/fonts/Inter-Regular.otf")).into(),
    );
    fonts.font_data.insert(
        "inter-semibold".into(),
        FontData::from_static(include_bytes!("../../assets/fonts/Inter-SemiBold.otf")).into(),
    );
    let proportional = fonts.families.entry(FontFamily::Proportional).or_default();
    proportional.insert(0, "inter".into());
    let mut headings = proportional.clone();
    headings.insert(0, "inter-semibold".into());
    fonts.families.insert(heading_font(15.0).family, headings);
    fonts
}

fn visuals() -> egui::Visuals {
    let mut visuals = egui::Visuals::dark();
    visuals.weak_text_color = Some(MUTE);
    visuals.panel_fill = PAPER;
    visuals.extreme_bg_color = PAPER;
    visuals.faint_bg_color = SURFACE;
    visuals.window_fill = SURFACE;
    visuals.window_stroke = Stroke::new(1.0, EDGE);
    visuals.window_corner_radius = 14.into();
    visuals.window_shadow = SHADE;
    visuals.popup_shadow = SHADE;
    visuals.menu_corner_radius = 10.into();
    visuals.hyperlink_color = SKY;
    visuals.selection.bg_fill = PALE_TEAL;
    visuals.selection.stroke = Stroke::new(1.0, TEAL);
    visuals.warn_fg_color = AMBER;
    visuals.error_fg_color = PINK;
    let widgets = &mut visuals.widgets;
    widgets.noninteractive.fg_stroke.color = INK;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, GRID);
    for (widget, fill, border) in [
        (&mut widgets.inactive, SURFACE, EDGE),
        (&mut widgets.hovered, PALE_TEAL, SKY),
        (&mut widgets.active, PALE_TEAL, TEAL),
        (&mut widgets.open, PALE_TEAL, TEAL),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = Stroke::new(1.0, border);
        widget.fg_stroke.color = INK;
        widget.corner_radius = 8.into();
        widget.expansion = 0.0;
    }
    visuals
}

pub(super) fn heading_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("inter-heading".into()))
}

pub(super) fn heading(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(heading_font(size)).color(INK)
}

pub(super) fn eyebrow(ui: &mut Ui, text: &str) {
    ui.label(heading(text, 11.0).color(TEAL));
}

pub(super) fn quiet(ui: &mut Ui, text: impl Into<String>) {
    ui.label(RichText::new(text).color(MUTE));
}

pub(super) fn card() -> Frame {
    Frame::new()
        .fill(GLASS)
        .stroke(Stroke::new(1.0, EDGE))
        .corner_radius(15)
        .inner_margin(14)
}

pub(super) fn hero_card() -> Frame {
    card().shadow(SHADE)
}

pub(super) fn inset() -> Frame {
    Frame::new()
        .fill(PAPER)
        .stroke(Stroke::new(1.0, GRID_MAJOR))
        .corner_radius(10)
        .inner_margin(10)
}

pub(super) fn primary(text: &str) -> Button<'_> {
    Button::new(heading(text, 13.0).color(PAPER))
        .fill(TEAL)
        .stroke(Stroke::new(1.0, TEAL))
        .corner_radius(9)
        .min_size(vec2(106.0, 36.0))
}

pub(super) fn dialog<'a>(title: &'a str, ctx: &Context, width: f32) -> Window<'a> {
    let available = ctx.content_rect();
    Window::new(title)
        .frame(Frame::window(&ctx.style_of(egui::Theme::Dark)).inner_margin(16))
        .default_width((available.width() - 48.0).min(width))
        .max_width((available.width() - 48.0).max(160.0))
        .max_height((available.height() - 84.0).max(120.0))
        .anchor(Align2::CENTER_TOP, vec2(0.0, 44.0))
        .collapsible(false)
        .resizable(false)
        .vscroll(true)
}

/// Keep neighboring ticks distinct when a channel varies in a very narrow range.
pub(super) fn axis_labels(ticks: &[(f32, f64)]) -> Vec<String> {
    let precise = |labels: &[String]| {
        labels
            .windows(2)
            .zip(ticks.windows(2))
            .all(|(label, tick)| label[0] != label[1] || tick[0].1 == tick[1].1)
    };
    for precision in 3..=12 {
        let labels: Vec<_> = ticks
            .iter()
            .map(|&(_, value)| visor_dlis::format::decimal(value, precision))
            .collect();
        if precise(&labels) {
            return labels;
        }
    }
    ticks
        .iter()
        .map(|&(_, value)| format!("{value:e}").replace('.', ","))
        .collect()
}

pub(super) fn picker_labels() -> egui_file_dialog::FileDialogLabels {
    egui_file_dialog::FileDialogLabels {
        reload: "Actualizar".into(),
        working_directory: "Carpeta de trabajo".into(),
        select_all: "Seleccionar todo".into(),
        show_hidden: "Mostrar archivos ocultos".into(),
        show_system_files: "Mostrar archivos del sistema".into(),
        heading_pinned: "Favoritos".into(),
        heading_places: "Lugares".into(),
        heading_devices: "Dispositivos".into(),
        heading_removable_devices: "Dispositivos extraíbles".into(),
        home_dir: "Inicio".into(),
        desktop_dir: "Escritorio".into(),
        documents_dir: "Documentos".into(),
        downloads_dir: "Descargas".into(),
        audio_dir: "Música".into(),
        pictures_dir: "Imágenes".into(),
        videos_dir: "Vídeos".into(),
        pin_folder: "Añadir a favoritos".into(),
        unpin_folder: "Quitar de favoritos".into(),
        rename_pinned_folder: "Renombrar favorito".into(),
        selected_directory: "Carpeta seleccionada:".into(),
        selected_file: "Archivo seleccionado:".into(),
        file_name: "Nombre del archivo:".into(),
        file_filter_all_files: "Todos los archivos".into(),
        open_button: "Abrir".into(),
        save_button: "Guardar".into(),
        cancel_button: "Cancelar".into(),
        cancel: "Cancelar".into(),
        overwrite: "Sobrescribir".into(),
        ..Default::default()
    }
}

pub(super) fn center_picker(picker: &mut egui_file_dialog::FileDialog, ctx: &Context) {
    let rect = ctx.content_rect().shrink(20.0);
    let size = vec2(700.0, 460.0).min(rect.size());
    let config = picker.config_mut();
    config.default_size = size;
    config.default_pos = Some(rect.center() - size * 0.5);
}

#[cfg(test)]
mod tests {
    use super::axis_labels;

    #[test]
    fn conserva_etiquetas_distintas_en_rangos_estrechos() {
        let ticks = [(0.0, 34.263_615), (1.0, 34.263_619)];
        assert_eq!(axis_labels(&ticks), ["34,263615", "34,263619"]);
        let ticks = [(0.0, 1.234_5e-9), (1.0, 1.234_6e-9)];
        assert_ne!(axis_labels(&ticks)[0], axis_labels(&ticks)[1]);
    }
}
