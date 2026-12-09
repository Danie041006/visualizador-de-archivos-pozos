//! Cruces Th–K y densidad–neutrón. Cada punto vuelve a una fila; el cruce no
//! sustituye la evidencia ni interpreta gas o arcillas por sí solo.
use eframe::egui::{
    self, Align2, Button, Color32, ComboBox, Context, CursorIcon, DragValue, FontId, Key, Painter,
    Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, pos2, vec2,
};
use visor_dlis::format::{decimal, hex_bytes, integer, physical_location, unit_suffix};
use visor_dlis::model::{
    ChannelInfo, CrossplotKind, DensityNeutronPair, FrameInfo, NeutronUnit, PotassiumUnit,
    ReadResult, Sample, SpectralPair,
};
use visor_dlis::petrophysics::{
    DensityPorosityParameters, FORMULA, HTPR_FORMULA, HTPR_TOLERANCE, ThoriumPotassiumCheck,
};
use visor_dlis::session::Session;

use super::export::ExportDialog;
use super::theme::{self, AMBER, EDGE, GRID, INK, MUTE, PAPER, SKY, TEAL, axis_labels, quiet};

const WINDOW_WIDTH: f32 = 760.0;
const MAX_POINTS: usize = 200_000;
const DENSITY_RANGE: (f64, f64) = (1.0, 3.5);
const NEUTRON_RANGE: (f64, f64) = (-15.0, 100.0);
const SHALLOW: Color32 = TEAL;
const DEEP: Color32 = SKY;
const DENSITY_PRESETS: [(&str, f64, f64); 3] = [
    ("Caliza", 2.71, 1.00),
    ("Arenisca", 2.65, 1.00),
    ("Dolomía", 2.87, 1.00),
];
const CUSTOM_PRESET: usize = DENSITY_PRESETS.len();

struct PlotPoint {
    row: usize,
    depth: f64,
    x: f64,
    y: f64,
    uranium: Option<f64>,
}

#[derive(Clone, Copy)]
enum PlotBinding {
    ThoriumPotassium(SpectralPair),
    DensityNeutron(DensityNeutronPair),
}

impl PlotBinding {
    fn display_channels(self) -> [usize; 2] {
        match self {
            Self::ThoriumPotassium(pair) => [pair.thorium, pair.potassium],
            Self::DensityNeutron(pair) => [pair.density, pair.neutron],
        }
    }

    fn x_label(self) -> &'static str {
        match self {
            Self::ThoriumPotassium(_) => "K (%)",
            Self::DensityNeutron(_) => "RHOB (g/cm³)",
        }
    }

    fn y_label(self) -> &'static str {
        match self {
            Self::ThoriumPotassium(_) => "Th (ppm)",
            Self::DensityNeutron(_) => "NPHI (%)",
        }
    }

    fn y_inverted(self) -> bool {
        matches!(self, Self::DensityNeutron(_))
    }

    fn row_missing_note(self) -> &'static str {
        match self {
            Self::ThoriumPotassium(_) => "La fila no tiene un par Th–K que se pueda dibujar.",
            Self::DensityNeutron(_) => {
                "La fila no tiene un par densidad–neutrón dentro del rango de la gráfica."
            }
        }
    }

    fn open_hover(self) -> &'static str {
        match self {
            Self::ThoriumPotassium(_) => {
                "Abre torio y potasio en esa misma fila con el inspector de muestras."
            }
            Self::DensityNeutron(_) => {
                "Abre densidad y neutrón en esa misma fila con el inspector de muestras."
            }
        }
    }
}

struct Plot {
    binding: PlotBinding,
    points: Vec<PlotPoint>,
    x_range: (f64, f64),
    y_range: (f64, f64),
    omitted: usize,
    total_rows: usize,
    depth_range: Option<(f64, f64)>,
    depth_unit: Option<String>,
}

struct Selection {
    index: usize,
    readings: ReadResult<[Sample; 2]>,
    htpr: Option<(usize, ReadResult<Sample>)>,
    copy_status: Option<ReadResult<String>>,
    passport_status: Option<ReadResult<String>>,
}

#[derive(Clone)]
struct DensitySnapshot {
    matrix: f64,
    fluid: f64,
    row: usize,
    result: f64,
}

impl DensitySnapshot {
    fn same_as(&self, other: &Self) -> bool {
        self.matrix == other.matrix
            && self.fluid == other.fluid
            && self.row == other.row
            && self.result == other.result
    }

    fn summary(&self) -> String {
        format!(
            "ρma {} · ρf {} · fila {} → {} v/v",
            decimal(self.matrix, 2),
            decimal(self.fluid, 2),
            integer(self.row),
            decimal(self.result, 6),
        )
    }
}

struct DensityPorosityControls {
    matrix: f64,
    fluid: f64,
    preset: usize,
    show_line: bool,
    show_zone: bool,
    history: Vec<DensitySnapshot>,
    stage_derived: Option<(usize, DensityPorosityParameters)>,
}

impl Default for DensityPorosityControls {
    fn default() -> Self {
        let (_, matrix, fluid) = DENSITY_PRESETS[0];
        Self {
            matrix,
            fluid,
            preset: 0,
            show_line: false,
            show_zone: false,
            history: Vec::new(),
            stage_derived: None,
        }
    }
}

impl DensityPorosityControls {
    fn parameters(&self) -> ReadResult<DensityPorosityParameters> {
        DensityPorosityParameters::new(self.matrix, self.fluid)
    }

    fn remember(&mut self, snapshot: DensitySnapshot) {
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

    fn show(&mut self, ui: &mut Ui, session: &Session, export: &mut ExportDialog) {
        self.show_parameters(ui, session, export);
        self.show_toggles(ui);
    }

    fn show_parameters(&mut self, ui: &mut Ui, session: &Session, export: &mut ExportDialog) {
        let mut preset = self.preset;
        let mut matrix = self.matrix;
        let mut fluid = self.fluid;
        ui.horizontal_wrapped(|ui| {
            ui.strong("φD");
            preset_combo(ui, &mut preset, &mut matrix, &mut fluid);
            ui.label("ρma");
            if ui
                .add(
                    DragValue::new(&mut matrix)
                        .speed(0.01)
                        .range(1.0..=4.0)
                        .fixed_decimals(2),
                )
                .changed()
            {
                preset = CUSTOM_PRESET;
            }
            ui.label("g/cm³");
            ui.label("ρf");
            if ui
                .add(
                    DragValue::new(&mut fluid)
                        .speed(0.01)
                        .range(0.5..=1.5)
                        .fixed_decimals(2),
                )
                .changed()
            {
                preset = CUSTOM_PRESET;
            }
            ui.label("g/cm³");
            let parameters = DensityPorosityParameters::new(matrix, fluid);
            density_export_button(ui, session, parameters, export);
        });
        self.preset = preset;
        self.matrix = matrix;
        self.fluid = fluid;
    }

    fn show_toggles(&mut self, ui: &mut Ui) {
        let mut show_line = self.show_line;
        let mut show_zone = self.show_zone;
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut show_line, "Línea de matriz")
                .on_hover_text("Dibuja φD = φN con la matriz y el fluido elegidos.");
            ui.checkbox(&mut show_zone, "Zona de separación")
                .on_hover_text("Sombrea donde NPHI < φD. No prueba gas por sí sola.");
            match self.parameters() {
                Ok(_) => quiet(ui, "Parámetros elegidos por ti; no vienen del DLIS."),
                Err(error) => {
                    ui.colored_label(AMBER, error);
                }
            }
        });
        self.show_line = show_line;
        self.show_zone = show_zone;
    }
}

fn density_export_button(
    ui: &mut Ui,
    session: &Session,
    parameters: ReadResult<DensityPorosityParameters>,
    export: &mut ExportDialog,
) {
    if ui
        .add_enabled(
            !export.busy() && parameters.is_ok(),
            Button::new("Exportar φD a CSV").small(),
        )
        .on_hover_text("Guarda todo el grupo, incluso las filas fuera del cruce.")
        .clicked()
    {
        export.choose(
            parameters.and_then(|parameters| session.density_export(parameters)),
            ui.ctx(),
        );
    }
}

fn preset_combo(ui: &mut Ui, preset: &mut usize, matrix: &mut f64, fluid: &mut f64) {
    ComboBox::from_id_salt("density_preset")
        .width(104.0)
        .selected_text(preset_name(*preset))
        .show_ui(ui, |ui| {
            for (index, (name, preset_matrix, preset_fluid)) in DENSITY_PRESETS.iter().enumerate() {
                if ui.selectable_value(preset, index, *name).clicked() {
                    *matrix = *preset_matrix;
                    *fluid = *preset_fluid;
                }
            }
            ui.selectable_value(preset, CUSTOM_PRESET, "Otro");
        });
}

fn preset_name(preset: usize) -> &'static str {
    DENSITY_PRESETS
        .get(preset)
        .map_or("Otro", |(name, _, _)| *name)
}

struct CrossplotWindow {
    frame: usize,
    kind: CrossplotKind,
    plot: ReadResult<Plot>,
    row_input: String,
    selected: Option<Selection>,
    density: DensityPorosityControls,
}

#[derive(Default)]
pub(super) struct CrossplotDialog {
    window: Option<CrossplotWindow>,
}

impl CrossplotDialog {
    pub(super) fn open_dialog(&mut self, session: &Session, kind: CrossplotKind) {
        let row = session.selected().row;
        let plot = Plot::read(session, kind);
        let selected = plot.as_ref().ok().and_then(|plot| {
            plot.index_of(row)
                .map(|index| plot.read_selection(session, index))
        });
        self.window = Some(CrossplotWindow {
            frame: session.frame_id(),
            kind,
            plot,
            row_input: row.to_string(),
            selected,
            density: DensityPorosityControls::default(),
        });
    }

    pub(super) fn close(&mut self) {
        self.window = None;
    }

    pub(super) fn take_derived(&mut self) -> Option<(usize, DensityPorosityParameters)> {
        self.window.as_mut()?.density.stage_derived.take()
    }

    pub(super) fn show(
        &mut self,
        ctx: &Context,
        session: &Session,
        export: &mut ExportDialog,
    ) -> Option<([usize; 2], usize)> {
        let window = self.window.as_mut()?;
        if window.frame != session.frame_id() {
            self.close();
            return None;
        }

        let mut open = true;
        let available = ctx.content_rect().size();
        let plot_height = (available.y * 0.40).clamp(218.0, 410.0);
        let jump = theme::dialog(title(window.kind), ctx, WINDOW_WIDTH)
            .open(&mut open)
            .default_height((available.y - 104.0).clamp(430.0, 720.0))
            .show(ctx, |ui| {
                ui.set_min_width(ui.available_width());
                window.show(ui, session, export, plot_height)
            })
            .and_then(|shown| shown.inner)
            .flatten();
        if !open || jump.is_some() {
            self.close();
        }
        jump
    }
}

fn title(kind: CrossplotKind) -> &'static str {
    match kind {
        CrossplotKind::ThoriumPotassium => "Cruce torio–potasio (Th–K)",
        CrossplotKind::DensityNeutron => "Cruce densidad–neutrón (RHOB–NPHI)",
    }
}

fn intro(kind: CrossplotKind) -> &'static str {
    match kind {
        CrossplotKind::ThoriumPotassium => {
            "Cada punto reúne dos lecturas de la misma fila: potasio (K) en % en el eje horizontal \
             y torio (Th) en ppm en el vertical. El cruce ayuda a explorar tendencias de la roca."
        }
        CrossplotKind::DensityNeutron => {
            "Cada punto reúne densidad (RHOB) y neutrón (NPHI) de la misma fila. El eje vertical \
             está invertido: la porosidad aumenta hacia abajo. La separación orienta; no prueba gas \
             por sí sola."
        }
    }
}

impl CrossplotWindow {
    fn show(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        export: &mut ExportDialog,
        plot_height: f32,
    ) -> Option<([usize; 2], usize)> {
        theme::eyebrow(ui, "GRÁFICO DE CRUCE");
        quiet(ui, intro(self.kind));
        let plot = match &self.plot {
            Ok(plot) => plot,
            Err(error) => {
                ui.colored_label(AMBER, error);
                return None;
            }
        };
        let typed = row_picker(ui, &mut self.row_input, plot);
        if self.kind == CrossplotKind::DensityNeutron {
            egui::CollapsingHeader::new("Modelo de porosidad · φD").show(ui, |ui| {
                self.density.show(ui, session, export);
                if let Some(selection) = &mut self.selected {
                    let row = plot.points[selection.index].row;
                    selection.show_density_result(ui, session, row, &mut self.density);
                }
            });
        }
        let highlighted = typed.or(self.selected.as_ref().map(|selection| selection.index));
        let picked = theme::inset()
            .show(ui, |ui| {
                draw_plot(ui, plot, highlighted, plot_height, &self.density)
            })
            .inner;
        if let Some(index) = picked.or(typed) {
            self.row_input = plot.points[index].row.to_string();
            self.selected = Some(plot.read_selection(session, index));
            ui.ctx().request_repaint();
        }
        legend(ui, plot, &self.density);
        if let Some(selection) = &mut self.selected {
            selection.show(ui, session, plot)
        } else {
            quiet(
                ui,
                "Haz clic en un punto o escribe una fila para ver sus dos lecturas.",
            );
            None
        }
    }
}

impl Plot {
    fn read(session: &Session, kind: CrossplotKind) -> ReadResult<Self> {
        let frame = session.frame();
        if frame.row_count > MAX_POINTS {
            return Err(format!(
                "Este grupo supera el límite de {} filas para el cruce interactivo. \
                 Puedes consultar sus curvas en las pistas.",
                integer(MAX_POINTS)
            ));
        }
        match kind {
            CrossplotKind::ThoriumPotassium => Self::thorium_potassium(session, frame),
            CrossplotKind::DensityNeutron => Self::density_neutron(session, frame),
        }
    }

    fn thorium_potassium(session: &Session, frame: &FrameInfo) -> ReadResult<Self> {
        let pair = frame
            .spectral_pair()
            .ok_or("El cruce requiere HTHO en ppm y HFK en fracción o % en el mismo grupo.")?;
        let mut points = blank_points(frame.row_count);
        let rows = 0..frame.row_count;
        session.visit_values(pair.thorium, rows.clone(), |row, depth, value| {
            let point = &mut points[row - 1];
            point.depth = depth;
            point.y = value;
        })?;
        session.visit_values(pair.potassium, rows.clone(), |row, _, value| {
            points[row - 1].x = pair.potassium_unit.to_percent(value);
        })?;
        if let Some(uranium) = frame.spectral_uranium() {
            session.visit_values(uranium, rows, |row, _, value| {
                points[row - 1].uranium = value.is_finite().then_some(value);
            })?;
        }
        let omitted = points
            .iter()
            .filter(|point| !point.x.is_finite() || !point.y.is_finite())
            .count();
        points.retain(|point| point.x.is_finite() && point.y.is_finite());
        if points.is_empty() {
            return Err("No hay pares Th–K finitos en este grupo.".into());
        }
        Ok(Self {
            binding: PlotBinding::ThoriumPotassium(pair),
            x_range: axis_range(points.iter().map(|point| point.x)),
            y_range: axis_range(points.iter().map(|point| point.y)),
            points,
            omitted,
            total_rows: frame.row_count,
            depth_range: None,
            depth_unit: None,
        })
    }

    fn density_neutron(session: &Session, frame: &FrameInfo) -> ReadResult<Self> {
        let pair = frame
            .density_neutron_pair()
            .ok_or("El cruce requiere RHOB en g/cm³ y NPHI con unidad de porosidad.")?;
        let mut points = blank_points(frame.row_count);
        let rows = 0..frame.row_count;
        session.visit_values(pair.density, rows.clone(), |row, depth, value| {
            let point = &mut points[row - 1];
            point.depth = depth;
            point.x = value;
        })?;
        session.visit_values(pair.neutron, rows, |row, _, value| {
            points[row - 1].y = pair.neutron_unit.to_percent(value);
        })?;
        let omitted = points
            .iter()
            .filter(|point| !density_plottable(point))
            .count();
        points.retain(density_plottable);
        if points.is_empty() {
            return Err("No hay pares densidad–neutrón dentro del rango de la gráfica.".into());
        }
        Ok(Self {
            binding: PlotBinding::DensityNeutron(pair),
            x_range: DENSITY_RANGE,
            y_range: NEUTRON_RANGE,
            points,
            omitted,
            total_rows: frame.row_count,
            depth_range: Some((frame.min_depth, frame.max_depth)),
            depth_unit: frame.depth.unit.clone(),
        })
    }

    fn index_of(&self, row: usize) -> Option<usize> {
        self.points
            .binary_search_by_key(&row, |point| point.row)
            .ok()
    }

    fn read_selection(&self, session: &Session, index: usize) -> Selection {
        let row = self.points[index].row;
        let [first, second] = self.binding.display_channels();
        let readings = session.read_sample(first, row).and_then(|first| {
            let second = session.read_sample(second, row)?;
            Ok([first, second])
        });
        let htpr = match self.binding {
            PlotBinding::ThoriumPotassium(_) => session
                .frame()
                .spectral_thorium_potassium_ratio()
                .map(|channel| (channel, session.read_sample(channel, row))),
            PlotBinding::DensityNeutron(_) => None,
        };
        Selection {
            index,
            readings,
            htpr,
            copy_status: None,
            passport_status: None,
        }
    }
}

fn blank_points(count: usize) -> Vec<PlotPoint> {
    (1..=count)
        .map(|row| PlotPoint {
            row,
            depth: f64::NAN,
            x: f64::NAN,
            y: f64::NAN,
            uranium: None,
        })
        .collect()
}

fn density_plottable(point: &PlotPoint) -> bool {
    point.x.is_finite()
        && point.y.is_finite()
        && (DENSITY_RANGE.0..=DENSITY_RANGE.1).contains(&point.x)
        && (NEUTRON_RANGE.0..=NEUTRON_RANGE.1).contains(&point.y)
}

fn row_picker(ui: &mut Ui, input: &mut String, plot: &Plot) -> Option<usize> {
    ui.horizontal_wrapped(|ui| {
        ui.label("Fila");
        let field = ui.add(
            TextEdit::singleline(input)
                .id_salt("crossplot_row")
                .desired_width(70.0)
                .char_limit(12),
        );
        let row = input
            .trim()
            .parse::<usize>()
            .ok()
            .filter(|row| (1..=plot.total_rows).contains(row));
        let index = row.and_then(|row| plot.index_of(row));
        let jump = ui
            .add_enabled(index.is_some(), Button::new("Ir a fila"))
            .on_disabled_hover_text(format!(
                "Escribe una fila graficada entre 1 y {}.",
                plot.total_rows
            ));
        if row.is_some() && index.is_none() {
            quiet(ui, plot.binding.row_missing_note());
        }
        if jump.clicked() || (field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter)))
        {
            index
        } else {
            None
        }
    })
    .inner
}

fn draw_plot(
    ui: &mut Ui,
    plot: &Plot,
    selected: Option<usize>,
    height: f32,
    density: &DensityPorosityControls,
) -> Option<usize> {
    let (response, painter) =
        ui.allocate_painter(vec2(ui.available_width(), height), Sense::click());
    let rect = response.rect;
    let plot_rect = Rect::from_min_max(rect.min + vec2(72.0, 25.0), rect.max - vec2(36.0, 46.0));
    draw_axes(&painter, rect, plot_rect, plot);
    draw_density_reference(&painter, plot_rect, plot, density);

    let data = painter.with_clip_rect(plot_rect.expand(3.0));
    let position = |point: &PlotPoint| data_position(plot_rect, plot, point.x, point.y);
    let dense = plot.points.len() > 10_000;
    for point in &plot.points {
        let color = point_color(plot, point);
        if dense {
            data.rect_filled(
                Rect::from_center_size(position(point), vec2(1.7, 1.7)),
                0,
                color.gamma_multiply(0.65),
            );
        } else {
            data.circle_filled(position(point), 2.4, color.gamma_multiply(0.82));
        }
    }
    if let Some(index) = selected {
        let point = position(&plot.points[index]);
        data.hline(
            plot_rect.x_range(),
            point.y,
            Stroke::new(1.0, MUTE.gamma_multiply(0.65)),
        );
        data.vline(
            point.x,
            plot_rect.y_range(),
            Stroke::new(1.0, MUTE.gamma_multiply(0.65)),
        );
        data.circle(point, 6.0, PAPER, Stroke::new(1.6, INK));
        data.circle_filled(point, 2.3, point_color(plot, &plot.points[index]));
    }

    let pointer = response
        .interact_pointer_pos()
        .or_else(|| response.hover_pos())
        .filter(|pointer| plot_rect.contains(*pointer))?;
    let response = response.on_hover_cursor(CursorIcon::Crosshair);
    let index = closest(plot, pointer, position)?;
    if response.clicked() {
        return Some(index);
    }
    let point = &plot.points[index];
    data.circle_stroke(position(point), 4.5, Stroke::new(1.0, INK));
    response.on_hover_text(format!(
        "Fila {}\n{}: {}\n{}: {}",
        integer(point.row),
        plot.binding.x_label(),
        decimal(point.x, 6),
        plot.binding.y_label(),
        decimal(point.y, 6),
    ));
    None
}

fn draw_density_reference(
    painter: &Painter,
    plot_rect: Rect,
    plot: &Plot,
    controls: &DensityPorosityControls,
) {
    if !matches!(plot.binding, PlotBinding::DensityNeutron(_))
        || (!controls.show_line && !controls.show_zone)
    {
        return;
    }
    let Ok(parameters) = controls.parameters() else {
        return;
    };
    let painter = painter.with_clip_rect(plot_rect);
    let at = |x: f64, y: f64| data_position(plot_rect, plot, x, y);
    if controls.show_zone {
        painter.add(Shape::convex_polygon(
            vec![
                at(parameters.fluid, 0.0),
                at(parameters.matrix, 0.0),
                at(parameters.fluid, 100.0),
            ],
            AMBER.gamma_multiply(0.14),
            Stroke::NONE,
        ));
    }
    painter.line_segment(
        [at(parameters.matrix, 0.0), at(parameters.fluid, 100.0)],
        Stroke::new(1.6, AMBER),
    );
    painter.text(
        at(parameters.matrix, 0.0) + vec2(5.0, 5.0),
        Align2::LEFT_TOP,
        "φD = φN",
        FontId::proportional(11.0),
        AMBER,
    );
}

fn data_position(plot_rect: Rect, plot: &Plot, x: f64, y: f64) -> Pos2 {
    let x = plot_rect.left() + plot_rect.width() * fraction(x, plot.x_range);
    let y = if plot.binding.y_inverted() {
        plot_rect.top() + plot_rect.height() * fraction(y, plot.y_range)
    } else {
        plot_rect.bottom() - plot_rect.height() * fraction(y, plot.y_range)
    };
    pos2(x, y)
}

fn draw_axes(painter: &Painter, rect: Rect, plot_rect: Rect, plot: &Plot) {
    let x_ticks: Vec<_> = ticks(plot.x_range).collect();
    for (&(fraction, _), label) in x_ticks.iter().zip(axis_labels(&x_ticks)) {
        let x = plot_rect.left() + plot_rect.width() * fraction;
        painter.vline(x, plot_rect.y_range(), Stroke::new(1.0, GRID));
        painter.text(
            pos2(x, plot_rect.bottom() + 6.0),
            Align2::CENTER_TOP,
            label,
            FontId::monospace(10.5),
            MUTE,
        );
    }
    let y_ticks = y_ticks(plot);
    for (&(position, _), label) in y_ticks.iter().zip(axis_labels(&y_ticks)) {
        let y = if plot.binding.y_inverted() {
            plot_rect.top() + plot_rect.height() * position
        } else {
            plot_rect.bottom() - plot_rect.height() * position
        };
        painter.hline(plot_rect.x_range(), y, Stroke::new(1.0, GRID));
        painter.text(
            pos2(plot_rect.left() - 6.0, y),
            Align2::RIGHT_CENTER,
            label,
            FontId::monospace(10.5),
            MUTE,
        );
    }
    painter.rect_stroke(plot_rect, 5, Stroke::new(1.0, EDGE), StrokeKind::Inside);
    painter.text(
        pos2(plot_rect.center().x, rect.bottom() - 16.0),
        Align2::CENTER_CENTER,
        plot.binding.x_label(),
        theme::heading_font(12.0),
        INK,
    );
    painter.text(
        pos2(rect.left() + 8.0, plot_rect.top() - 6.0),
        Align2::LEFT_BOTTOM,
        plot.binding.y_label(),
        theme::heading_font(12.0),
        INK,
    );
    if plot.binding.y_inverted() {
        painter.text(
            pos2(plot_rect.right(), plot_rect.top() - 6.0),
            Align2::RIGHT_BOTTOM,
            "eje invertido",
            FontId::proportional(10.5),
            MUTE,
        );
    }
}

fn y_ticks(plot: &Plot) -> Vec<(f32, f64)> {
    match plot.binding {
        PlotBinding::DensityNeutron(_) => [-15.0, 0.0, 20.0, 40.0, 60.0, 80.0, 100.0]
            .into_iter()
            .map(|value| (fraction(value, plot.y_range), value))
            .collect(),
        PlotBinding::ThoriumPotassium(_) => ticks(plot.y_range).collect(),
    }
}

fn legend(ui: &mut Ui, plot: &Plot, density: &DensityPorosityControls) {
    match plot.binding {
        PlotBinding::ThoriumPotassium(_) => {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(AMBER, "Uranio negativo");
                ui.colored_label(TEAL, "Uranio no negativo");
                ui.colored_label(MUTE, "Uranio sin dato compatible");
                ui.label(format!(
                    "{} de {} filas dibujadas",
                    integer(plot.points.len()),
                    integer(plot.total_rows)
                ));
            });
            if plot.omitted > 0 {
                quiet(
                    ui,
                    format!(
                        "{} filas se omiten por no tener un par Th–K finito. Sus lecturas siguen en las pistas.",
                        integer(plot.omitted)
                    ),
                );
            }
        }
        PlotBinding::DensityNeutron(_) => {
            ui.horizontal_wrapped(|ui| {
                ui.label("Color por profundidad:");
                ui.colored_label(SHALLOW, "somero");
                ui.colored_label(DEEP, "profundo");
                if let Some((low, high)) = plot.depth_range {
                    ui.label(format!(
                        "Profundidad: {}–{}{}",
                        decimal(low, 3),
                        decimal(high, 3),
                        unit_suffix(plot.depth_unit.as_deref())
                    ));
                }
                ui.label(format!(
                    "{} de {} filas dibujadas",
                    integer(plot.points.len()),
                    integer(plot.total_rows)
                ));
            });
            if let Ok(parameters) = density.parameters()
                && (density.show_line || density.show_zone)
            {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(AMBER, "Línea de matriz φD = φN");
                    ui.label(format!(
                        "ρma {} g/cm³ · ρf {} g/cm³ (parámetros del usuario)",
                        decimal(parameters.matrix, 2),
                        decimal(parameters.fluid, 2)
                    ));
                });
                if density.show_zone {
                    quiet(
                        ui,
                        "Zona NPHI < φD: posible separación; no prueba gas por sí sola.",
                    );
                }
            }
            if plot.omitted > 0 {
                quiet(
                    ui,
                    format!(
                        "{} filas quedan fuera de los rangos de la gráfica (RHOB 1,0–3,5 g/cm³; \
                         NPHI −15–100 %). Se conservan en las pistas.",
                        integer(plot.omitted)
                    ),
                );
            }
        }
    }
}

impl Selection {
    fn show(&mut self, ui: &mut Ui, session: &Session, plot: &Plot) -> Option<([usize; 2], usize)> {
        let frame = session.frame();
        let point = &plot.points[self.index];
        ui.separator();
        let readings = match &self.readings {
            Ok(readings) => readings,
            Err(error) => {
                ui.colored_label(AMBER, error);
                return None;
            }
        };
        show_row(ui, frame, &readings[0]);
        show_plot_reading(ui, plot, point);
        let channels = plot.binding.display_channels();
        let selected_card = show_readings(ui, frame, channels, readings);
        let htpr_card = if matches!(plot.binding, PlotBinding::ThoriumPotassium(_)) {
            self.show_htpr(ui, frame, point)
        } else {
            None
        };
        if let Some(channel) = selected_card.or(htpr_card) {
            self.copy_status = Some(session.evidence_card_at(channel, point.row).map(|card| {
                ui.ctx().copy_text(card);
                format!(
                    "Ficha de {} copiada. Pégala en «Verificar ficha».",
                    frame.channels[channel].name
                )
            }));
        }
        self.show_actions(ui, channels, point.row, plot.binding)
    }

    fn show_htpr(&self, ui: &mut Ui, frame: &FrameInfo, point: &PlotPoint) -> Option<usize> {
        egui::CollapsingHeader::new("Cotejo HTPR: torio / potasio")
            .show(ui, |ui| {
                let Some((channel, sample)) = &self.htpr else {
                    quiet(ui, "El grupo no tiene un HTPR único con unidad compatible o sin unidad declarada.");
                    return None;
                };
                let sample = match sample {
                    Ok(sample) => sample,
                    Err(error) => {
                        ui.colored_label(AMBER, error);
                        return None;
                    }
                };
                let curve = &frame.channels[*channel];
                let copy = reading(ui, curve, sample);
                if curve.unit.as_deref().is_none_or(str::is_empty) {
                    quiet(ui, "HTPR no declara unidad. El cotejo prueba la convención ppm/%.");
                }
                show_htpr_check(ui, point, sample.value);
                copy.then_some(*channel)
            })
            .body_returned
            .flatten()
    }

    fn show_density_result(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        row: usize,
        controls: &mut DensityPorosityControls,
    ) {
        let Ok(parameters) = controls.parameters() else {
            ui.colored_label(AMBER, "Revisa ρma y ρf para calcular φD.");
            return;
        };
        let Ok(readings) = &self.readings else {
            return;
        };
        let result = parameters.density_porosity(readings[0].value);
        if !result.is_finite() {
            ui.colored_label(AMBER, "La lectura de RHOB no es finita; no se calcula φD.");
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.strong("φD");
            ui.label(format!(
                "= {} v/v · {} %",
                decimal(result, 6),
                decimal(result * 100.0, 3)
            ))
            .on_hover_text(format!(
                "{FORMULA}. ρma {} g/cm³ · ρf {} g/cm³. Parámetros elegidos por ti.",
                decimal(parameters.matrix, 2),
                decimal(parameters.fluid, 2)
            ));
            if !(0.0..=1.0).contains(&result) {
                ui.colored_label(AMBER, "fuera de 0–1 v/v; se conserva");
            }
            if ui
                .button("Copiar pasaporte φD")
                .on_hover_text(
                    "Copia la fórmula, los parámetros y la lectura original para cotejarlos.",
                )
                .clicked()
            {
                self.passport_status = Some(session.density_porosity_card_at(row, parameters).map(
                    |card| {
                        ui.ctx().copy_text(card);
                        "Pasaporte φD copiado. Pégalo en «Verificar ficha».".to_string()
                    },
                ));
            }
            if let Some(status) = &self.passport_status {
                match status {
                    Ok(message) => {
                        ui.colored_label(TEAL, message);
                    }
                    Err(error) => {
                        ui.colored_label(AMBER, error);
                    }
                }
            }
            if ui
                .small_button("Guardar en historial")
                .on_hover_text("Conserva este cálculo aunque cambies ρma o ρf.")
                .clicked()
            {
                controls.remember(DensitySnapshot {
                    matrix: parameters.matrix,
                    fluid: parameters.fluid,
                    row,
                    result,
                });
            }
            if ui
                .small_button("Guardar configuración φD")
                .on_hover_text("Abre Curvas derivadas para nombrar y comparar estas densidades.")
                .clicked()
            {
                controls.stage_derived = Some((row, parameters));
            }
        });
        density_history_ui(ui, controls);
    }

    fn show_actions(
        &self,
        ui: &mut Ui,
        channels: [usize; 2],
        row: usize,
        binding: PlotBinding,
    ) -> Option<([usize; 2], usize)> {
        ui.horizontal_wrapped(|ui| {
            let jump = ui
                .button("Abrir fila en las pistas")
                .on_hover_text(binding.open_hover())
                .clicked();
            if let Some(status) = &self.copy_status {
                match status {
                    Ok(message) => {
                        ui.colored_label(TEAL, message);
                    }
                    Err(error) => {
                        ui.colored_label(AMBER, error);
                    }
                }
            }
            jump.then_some((channels, row))
        })
        .inner
    }
}

fn density_history_ui(ui: &mut Ui, controls: &mut DensityPorosityControls) {
    if controls.history.is_empty() {
        return;
    }
    let mut restore = None;
    egui::CollapsingHeader::new(format!("Historial de φD ({})", controls.history.len())).show(
        ui,
        |ui| {
            for (index, snapshot) in controls.history.iter().enumerate().rev() {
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
        && let Some(snapshot) = controls.history.get(index)
    {
        controls.matrix = snapshot.matrix;
        controls.fluid = snapshot.fluid;
        controls.preset = CUSTOM_PRESET;
    }
}

fn show_row(ui: &mut Ui, frame: &FrameInfo, reading: &Sample) {
    ui.strong(format!(
        "Fila {} · {} {}{} · {} / lógico {}",
        integer(reading.row),
        frame.axis.label(),
        decimal(reading.depth, 6),
        unit_suffix(frame.depth.unit.as_deref()),
        frame.label,
        frame.logical_file,
    ));
}

fn show_plot_reading(ui: &mut Ui, plot: &Plot, point: &PlotPoint) {
    match plot.binding {
        PlotBinding::ThoriumPotassium(pair) => {
            let conversion = match pair.potassium_unit {
                PotassiumUnit::Fraction => "K (%) = HFK × 100. El DLIS guarda la fracción.",
                PotassiumUnit::Percent => "HFK ya está en %; se usa el valor leído.",
            };
            ui.label(format!(
                "Potasio en el gráfico: {} %. {conversion}",
                decimal(point.x, 6),
            ));
            if let Some(uranium) = point.uranium.filter(|uranium| *uranium < 0.0) {
                ui.colored_label(
                    AMBER,
                    format!(
                        "Uranio negativo: {} ppm. Se conserva ese valor; la causa requiere revisar la medición.",
                        decimal(uranium, 6),
                    ),
                );
            }
        }
        PlotBinding::DensityNeutron(pair) => {
            let conversion = match pair.neutron_unit {
                NeutronUnit::Percent => {
                    "NPHI ya está en porcentaje (unidad declarada); se usa el valor leído."
                }
                NeutronUnit::Fraction => "NPHI (%) = NPHI × 100. El DLIS guarda la fracción.",
            };
            ui.label(format!(
                "Neutrón en el gráfico: {} %. {conversion}",
                decimal(point.y, 6),
            ));
            ui.colored_label(
                MUTE,
                "Densidad–neutrón: la separación puede orientar a gas, pero también refleja \
                 litología, arcilla o calidad. No es una identificación automática.",
            );
        }
    }
}

fn show_htpr_check(ui: &mut Ui, point: &PlotPoint, stored: f64) {
    match ThoriumPotassiumCheck::compare(point.y, point.x, stored) {
        Ok(check) => {
            let unit = HTPR_FORMULA.output_unit;
            quiet(
                ui,
                format!(
                    "Calculado: {} = {} {unit}. Diferencia absoluta: {} {unit}; tolerancia: {} {unit}.",
                    HTPR_FORMULA.expression,
                    decimal(check.calculated, 9),
                    decimal(check.absolute_difference, 9),
                    decimal(HTPR_TOLERANCE, 4),
                ),
            );
            if check.agrees() {
                ui.colored_label(TEAL, "HTPR coincide dentro de la tolerancia.");
            } else {
                ui.colored_label(AMBER, "HTPR difiere: revisa la unidad y el procesamiento. Se conserva el valor guardado.");
            }
        }
        Err(reason) => {
            ui.colored_label(AMBER, format!("Cotejo HTPR no calculable: {reason}"));
        }
    }
}

fn show_readings(
    ui: &mut Ui,
    frame: &FrameInfo,
    channels: [usize; 2],
    readings: &[Sample; 2],
) -> Option<usize> {
    ui.columns(2, |columns| {
        let first = reading(&mut columns[0], &frame.channels[channels[0]], &readings[0]);
        let second = reading(&mut columns[1], &frame.channels[channels[1]], &readings[1]);
        first
            .then_some(channels[0])
            .or(second.then_some(channels[1]))
    })
}

fn reading(ui: &mut Ui, channel: &ChannelInfo, sample: &Sample) -> bool {
    ui.strong(format!(
        "{} guardado: {}{}",
        channel.name,
        decimal(sample.value, 9),
        unit_suffix(channel.unit.as_deref()),
    ))
    .on_hover_text(sample.value.to_string());
    ui.monospace(format!(
        "{} en {}",
        hex_bytes(&sample.evidence.value_bytes),
        physical_location(sample.evidence.value_offset, &sample.evidence.value_parts),
    ))
    .on_hover_text("Posición de los bytes desde el inicio del archivo.");
    quiet(ui, format!("Representación: {}", channel.representation));
    ui.small_button(format!("Copiar ficha de {}", channel.name))
        .on_hover_text("Copia la ficha para cotejarla en «Verificar ficha».")
        .clicked()
}

fn point_color(plot: &Plot, point: &PlotPoint) -> Color32 {
    match plot.binding {
        PlotBinding::ThoriumPotassium(_) => match point.uranium {
            Some(uranium) if uranium < 0.0 => AMBER,
            Some(_) => TEAL,
            None => MUTE,
        },
        PlotBinding::DensityNeutron(_) => {
            let Some((low, high)) = plot.depth_range else {
                return TEAL;
            };
            let fraction = if high > low {
                ((point.depth - low) / (high - low)) as f32
            } else {
                0.5
            };
            blend(SHALLOW, DEEP, fraction)
        }
    }
}

fn blend(from: Color32, to: Color32, fraction: f32) -> Color32 {
    let fraction = fraction.clamp(0.0, 1.0);
    let channel =
        |from: u8, to: u8| (f32::from(from) + (f32::from(to) - f32::from(from)) * fraction) as u8;
    Color32::from_rgb(
        channel(from.r(), to.r()),
        channel(from.g(), to.g()),
        channel(from.b(), to.b()),
    )
}

fn axis_range(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let (low, high) = values.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), value| {
        (low.min(value), high.max(value))
    });
    let pad = if low == high {
        low.abs() * 0.08
    } else {
        high * 0.08 - low * 0.08
    }
    .max(0.5);
    ((low - pad).max(f64::MIN), (high + pad).min(f64::MAX))
}

fn fraction(value: f64, (low, high): (f64, f64)) -> f32 {
    // Escalar primero evita que el ancho desborde con extremos de signo opuesto.
    ((value * 0.5 - low * 0.5) / (high * 0.5 - low * 0.5)) as f32
}

fn ticks((low, high): (f64, f64)) -> impl Iterator<Item = (f32, f64)> {
    (0..=5).map(move |index| {
        let fraction = f64::from(index) / 5.0;
        (fraction as f32, low * (1.0 - fraction) + high * fraction)
    })
}

fn closest(plot: &Plot, pointer: Pos2, position: impl Fn(&PlotPoint) -> Pos2) -> Option<usize> {
    plot.points
        .iter()
        .enumerate()
        .map(|(index, point)| (index, position(point).distance_sq(pointer)))
        .filter(|(_, distance)| *distance <= 144.0)
        .min_by(|(_, left), (_, right)| left.total_cmp(right))
        .map(|(index, _)| index)
}
