//! Dibujo de pistas y perfiles completos: escalas, muestras, selección y
//! navegación. La evidencia y los valores vienen de `Session`.
use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Key, Painter, Pos2, Rect, Response, ScrollArea, Sense,
    Shape, Stroke, Ui, Vec2, pos2, scroll_area::ScrollBarVisibility, style::ScrollStyle,
    text::LayoutJob, vec2,
};
use visor_dlis::model::{ChannelInfo, FrameInfo, Sample};
use visor_dlis::session::Session;

use super::theme::{
    AMBER, EDGE, GRID, GRID_MAJOR, INK, MUTE, PALE_TEAL, PAPER, SURFACE, axis_labels, heading_font,
    track_color,
};
use super::{TrackControls, decimal, integer, unit_suffix};

pub(super) const MAX_TRACKS: usize = 4;
const RULER_WIDTH: f32 = 118.0;
const MIN_TRACK_WIDTH: f32 = 126.0;
const PLOT_TOP: f32 = 107.0;
const HEADER_HEIGHT: f32 = 79.0;
const BANDS: usize = 480;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(super) enum ScaleMode {
    #[default]
    Linear,
    Logarithmic,
    Inverted,
}

impl ScaleMode {
    pub(super) const OPTIONS: [Self; 3] = [Self::Linear, Self::Logarithmic, Self::Inverted];

    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Linear => "Lineal",
            Self::Logarithmic => "Logarítmica (base 10)",
            Self::Inverted => "Invertida",
        }
    }

    fn accepts(self, value: f64) -> bool {
        value.is_finite() && (self != Self::Logarithmic || value > 0.0)
    }

    fn transform(self, value: f64) -> f64 {
        match self {
            Self::Logarithmic => value.log10(),
            _ => value,
        }
    }

    fn orient(self, fraction: f32) -> f32 {
        match self {
            Self::Inverted => 1.0 - fraction,
            _ => fraction,
        }
    }
}

#[derive(Clone, Copy)]
struct ValueScale {
    raw: Scale,
    transformed: Scale,
    mode: ScaleMode,
}

impl ValueScale {
    fn read(values: impl Iterator<Item = f64>, mode: ScaleMode) -> Option<Self> {
        let raw = Scale::from_values(values.filter(|value| mode.accepts(*value)))?;
        Some(Self {
            raw,
            transformed: Scale {
                low: mode.transform(raw.low),
                high: mode.transform(raw.high),
            },
            mode,
        })
    }

    fn fraction(self, value: f64) -> f32 {
        self.mode
            .orient(self.transformed.fraction(self.mode.transform(value)))
    }

    fn ticks(self, intervals: u32) -> impl Iterator<Item = (f32, f64)> {
        self.transformed
            .ticks(intervals)
            .map(move |(fraction, tick)| {
                let reading = match (self.mode, fraction) {
                    // En los límites se conserva el original: 10^log10(f64::MAX) puede desbordar.
                    (ScaleMode::Logarithmic, 0.0) => self.raw.low,
                    (ScaleMode::Logarithmic, 1.0) => self.raw.high,
                    (ScaleMode::Logarithmic, _)
                        if self.transformed.low == self.transformed.high =>
                    {
                        self.raw.low
                    }
                    (ScaleMode::Logarithmic, _) => {
                        10.0_f64.powf(tick).clamp(self.raw.low, self.raw.high)
                    }
                    _ => tick,
                };
                (self.mode.orient(fraction), reading)
            })
    }
}

#[cfg(test)]
mod scale_tests {
    use super::*;

    #[test]
    fn la_escala_log_usa_distancia_por_factor_y_excluye_lecturas_no_positivas() {
        let mode = ScaleMode::Logarithmic;
        let scale =
            ValueScale::read([-1.0, 0.0, 1.0, 10.0, 100.0, f64::NAN].into_iter(), mode).unwrap();
        assert_eq!(scale.fraction(10.0), 0.5);
        assert_eq!(
            scale.ticks(2).collect::<Vec<_>>(),
            [(0.0, 1.0), (0.5, 10.0), (1.0, 100.0)]
        );
        assert!(ValueScale::read([-1.0, 0.0, f64::NAN].into_iter(), mode).is_none());
        let extremes = ValueScale::read([f64::from_bits(1), f64::MAX].into_iter(), mode).unwrap();
        assert_eq!(extremes.ticks(2).last(), Some((1.0, f64::MAX)));
    }

    #[test]
    fn invertir_la_escala_conserva_los_valores_y_cambia_solo_su_posicion() {
        let scale = ValueScale::read([-10.0, 10.0, 30.0].into_iter(), ScaleMode::Inverted).unwrap();
        assert_eq!(scale.fraction(-10.0), 1.0);
        assert_eq!(scale.fraction(30.0), 0.0);
        assert_eq!(
            scale.ticks(2).collect::<Vec<_>>(),
            [(1.0, -10.0), (0.5, 10.0), (0.0, 30.0)]
        );
    }
}

#[derive(Clone, Copy)]
struct Scale {
    low: f64,
    high: f64,
}

impl Scale {
    fn from_values(values: impl Iterator<Item = f64>) -> Option<Self> {
        let scale = values.fold(
            Self {
                low: f64::INFINITY,
                high: f64::NEG_INFINITY,
            },
            |acc, value| Self {
                low: acc.low.min(value),
                high: acc.high.max(value),
            },
        );
        (scale.low <= scale.high).then_some(scale)
    }

    fn fraction(self, value: f64) -> f32 {
        if self.low == self.high {
            return 0.5;
        }
        let span = self.high - self.low;
        if span.is_finite() {
            ((value - self.low) / span) as f32
        } else {
            ((value * 0.5 - self.low * 0.5) / (self.high * 0.5 - self.low * 0.5)) as f32
        }
    }

    fn ticks(self, intervals: u32) -> impl Iterator<Item = (f32, f64)> {
        (0..=intervals).filter_map(move |index| {
            if self.low == self.high {
                return (index == 0).then_some((0.5, self.low));
            }
            let fraction = f64::from(index) / f64::from(intervals);
            Some((
                fraction as f32,
                self.low * (1.0 - fraction) + self.high * fraction,
            ))
        })
    }
}

#[derive(Clone, Copy)]
struct Reading {
    row: usize,
    depth: f64,
    value: f64,
}

impl From<&Sample> for Reading {
    fn from(sample: &Sample) -> Self {
        Self {
            row: sample.row,
            depth: sample.depth,
            value: sample.value,
        }
    }
}

struct DeclaredVariants {
    minus_channel: usize,
    plus_channel: usize,
    minus_value: f64,
    plus_value: f64,
}

pub(super) struct Profile {
    depth: Scale,
    tracks: Vec<Vec<[Reading; 2]>>,
}

impl Profile {
    pub(super) fn read(
        session: &Session,
        controls: &TrackControls,
        show_raw: bool,
    ) -> Result<Self, String> {
        let frame = session.frame();
        let depth = Scale {
            low: frame.min_depth,
            high: frame.max_depth,
        };
        let mut tracks = Vec::with_capacity(session.tracks().len());
        for track in session.tracks() {
            let mode = controls.scale(session.frame_id(), track.channel);
            let mut bands: Vec<Option<[Reading; 2]>> = vec![None; BANDS];
            session.visit_values(track.channel, 0..frame.row_count, |row, index, value| {
                if !mode.accepts(value)
                    || (!show_raw && session.possible_gap_on(track.channel, value))
                {
                    return;
                }
                let band = ((depth.fraction(index) * BANDS as f32) as usize).min(BANDS - 1);
                let reading = Reading {
                    row,
                    depth: index,
                    value,
                };
                let [low, high] = bands[band].get_or_insert([reading; 2]);
                if value < low.value {
                    *low = reading;
                }
                if value > high.value {
                    *high = reading;
                }
            })?;
            tracks.push(bands.into_iter().flatten().collect());
        }
        Ok(Self { depth, tracks })
    }
}

pub(super) struct Pick {
    pub track: usize,
    pub row: Option<usize>,
}

struct Point {
    reading: Reading,
    position: Pos2,
    plotted: bool,
    possible_gap: bool,
}

struct Axes {
    bounds: Rect,
    depth: Scale,
    values: Option<ValueScale>,
}

impl Axes {
    fn point(&self, reading: Reading, plotted: bool, possible_gap: bool) -> Point {
        let x = self
            .values
            .filter(|_| plotted)
            .map_or(self.bounds.left() + 8.0, |scale| {
                self.bounds.left() + self.bounds.width() * scale.fraction(reading.value)
            });
        let y = self.bounds.top() + self.bounds.height() * self.depth.fraction(reading.depth);
        Point {
            reading,
            position: pos2(x, y),
            plotted,
            possible_gap,
        }
    }
}

pub(super) fn plot(
    ui: &mut Ui,
    session: &Session,
    controls: &TrackControls,
    height: f32,
) -> Option<Pick> {
    let profile = controls.profile.as_ref();
    let depth = if let Some(profile) = profile {
        profile.depth
    } else {
        Scale::from_values(session.samples().iter().map(|sample| sample.depth))?
    };
    let count = session.tracks().len() as f32;
    let fit_width = (ui.available_width() - RULER_WIDTH) / count - ui.spacing().item_spacing.x;
    let scroll = fit_width < MIN_TRACK_WIDTH;
    let height = height - if scroll { 12.0 } else { 0.0 };
    let plot_rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), height));
    let guide_rect = graph_bounds(plot_rect);
    let hover_y = ui
        .ctx()
        .pointer_hover_pos()
        .filter(|&pos| guide_rect.contains(pos) && ui.rect_contains_pointer(guide_rect))
        .map(|pos| pos.y);
    ui.horizontal_top(|ui| {
        ruler(
            ui,
            height,
            depth,
            session.frame(),
            session.selected(),
            hover_y,
        );
        let draw_tracks = |ui: &mut Ui| {
            ui.horizontal_top(|ui| {
                let mut picked = None;
                for track in 0..session.tracks().len() {
                    let plot = TrackPlot {
                        session,
                        track,
                        depth,
                        show_raw: controls.show_raw,
                        mode: controls.scale(session.frame_id(), session.tracks()[track].channel),
                        bands: profile.map(|profile| profile.tracks[track].as_slice()),
                    };
                    picked = plot
                        .show(ui, vec2(fit_width.max(MIN_TRACK_WIDTH), height), hover_y)
                        .or(picked);
                }
                picked
            })
            .inner
        };
        if scroll {
            ui.scope(|ui| {
                ui.spacing_mut().scroll = ScrollStyle::solid();
                ScrollArea::horizontal()
                    .id_salt("compare_tracks")
                    .auto_shrink([false, true])
                    .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
                    .show(ui, draw_tracks)
                    .inner
            })
            .inner
        } else {
            draw_tracks(ui)
        }
    })
    .inner
}

fn ruler(
    ui: &mut Ui,
    height: f32,
    depth: Scale,
    frame: &FrameInfo,
    sample: &Sample,
    hover_y: Option<f32>,
) {
    let (response, painter) = ui.allocate_painter(vec2(RULER_WIDTH, height), Sense::hover());
    let rect = response.rect;
    let bounds = graph_bounds(rect);
    painter.rect_filled(bounds, 5, PAPER);
    let index = &frame.depth;
    let index_label = format!(
        "{} ({})",
        index.name,
        index.unit.as_deref().unwrap_or("unidad sin declarar")
    );
    header_line(
        &painter,
        rect,
        5.0,
        frame.axis.label(),
        heading_font(14.0),
        INK,
    );
    header_line(
        &painter,
        rect,
        28.0,
        &index_label,
        FontId::proportional(12.0),
        MUTE,
    );
    header_line(
        &painter,
        rect,
        52.0,
        &decimal(sample.depth, 6),
        FontId::monospace(12.5),
        INK,
    );
    let ticks = depth_ticks(depth, bounds.height());
    for ((fraction, _), label) in ticks.iter().zip(axis_labels(&ticks)) {
        let y = bounds.top() + bounds.height() * fraction;
        painter.text(
            pos2(rect.right() - 9.0, y),
            Align2::RIGHT_CENTER,
            label,
            FontId::monospace(11.0),
            MUTE,
        );
        painter.line_segment(
            [pos2(rect.right() - 5.0, y), pos2(rect.right(), y)],
            Stroke::new(1.0, GRID_MAJOR),
        );
    }
    if let Some(y) = hover_y {
        painter.hline(rect.right() - 7.0..=rect.right(), y, Stroke::new(1.0, MUTE));
    }
    let selected_y = bounds.top() + bounds.height() * depth.fraction(sample.depth);
    painter.hline(
        rect.right() - 7.0..=rect.right(),
        selected_y,
        Stroke::new(2.0, INK),
    );
    response.on_hover_text(index_label);
}

fn depth_ticks(depth: Scale, height: f32) -> Vec<(f32, f64)> {
    depth
        .ticks((height / 55.0).clamp(2.0, 10.0) as u32)
        .collect()
}

struct TrackPlot<'a> {
    session: &'a Session,
    track: usize,
    depth: Scale,
    show_raw: bool,
    mode: ScaleMode,
    bands: Option<&'a [[Reading; 2]]>,
}

impl TrackPlot<'_> {
    fn channel_id(&self) -> usize {
        self.session.tracks()[self.track].channel
    }

    fn channel(&self) -> &ChannelInfo {
        &self.session.frame().channels[self.channel_id()]
    }

    /// Variantes estadísticas declaradas para la curva central de esta pista.
    /// Devuelve `None` si el grupo no las declara con unidades compatibles o
    /// si la fila seleccionada no tiene ambas lecturas.
    fn declared_variants(&self, row: usize) -> Option<DeclaredVariants> {
        let pair = self
            .session
            .frame()
            .spectral_uncertainty()?
            .for_central(self.channel_id())?;
        let read = |channel: usize| {
            self.session
                .read_sample(channel, row)
                .ok()
                .map(|sample| sample.value)
                .filter(|value| value.is_finite())
        };
        Some(DeclaredVariants {
            minus_channel: pair.minus,
            plus_channel: pair.plus,
            minus_value: read(pair.minus)?,
            plus_value: read(pair.plus)?,
        })
    }

    fn show(&self, ui: &mut Ui, size: Vec2, hover_y: Option<f32>) -> Option<Pick> {
        let (response, painter) = ui.allocate_painter(size, Sense::click());
        let rect = response.rect;
        let window = &self.session.tracks()[self.track];
        let selected = &window.samples[self.session.selected_index()];
        let active = self.track == self.session.active_track();
        let color = track_color(self.track);
        let axes = Axes {
            bounds: graph_bounds(rect),
            depth: self.depth,
            values: self.value_scale(&window.samples),
        };
        let selected_point = self.detail_point(&axes, selected);
        let points = self.points(&axes, &window.samples);

        paint_header(&painter, rect, self, selected);
        paint_grid(&painter, &axes);
        let traces = painter.with_clip_rect(axes.bounds.expand(6.0));
        let selection_y = selected_point.position.y;
        let highlight = Rect::from_min_max(
            pos2(axes.bounds.left(), selection_y - 4.0),
            pos2(axes.bounds.right(), selection_y + 4.0),
        )
        .intersect(axes.bounds);
        traces.rect_filled(highlight, 0, color.gamma_multiply(0.10));
        traces.hline(
            axes.bounds.x_range(),
            selection_y,
            Stroke::new(1.0, color.gamma_multiply(0.60)),
        );
        if let Some(y) = hover_y.filter(|y| (y - selection_y).abs() > 3.0) {
            traces.hline(
                axes.bounds.x_range(),
                y,
                Stroke::new(1.0, MUTE.gamma_multiply(0.7)),
            );
        }
        if self.bands.is_some() {
            paint_profile(&traces, &points, color);
        } else {
            paint_traces(&traces, axes.bounds, &points, color);
        }
        if self.bands.is_none() || selected_point.plotted {
            paint_selection(&traces, &selected_point, color, active);
        }
        self.pick(ui, response, &points)
    }

    fn value_scale(&self, samples: &[Sample]) -> Option<ValueScale> {
        if let Some(bands) = self.bands {
            ValueScale::read(
                bands.iter().flatten().map(|reading| reading.value),
                self.mode,
            )
        } else {
            ValueScale::read(
                samples
                    .iter()
                    .filter(|sample| self.show_raw || !self.possible_gap(sample))
                    .map(|sample| sample.value),
                self.mode,
            )
        }
    }

    fn points(&self, axes: &Axes, samples: &[Sample]) -> Vec<Point> {
        if let Some(bands) = self.bands {
            bands
                .iter()
                .flatten()
                .map(|reading| axes.point(*reading, true, false))
                .collect()
        } else {
            samples
                .iter()
                .map(|sample| self.detail_point(axes, sample))
                .collect()
        }
    }

    fn possible_gap(&self, sample: &Sample) -> bool {
        self.session
            .possible_gap_on(self.session.tracks()[self.track].channel, sample.value)
    }

    fn detail_point(&self, axes: &Axes, sample: &Sample) -> Point {
        let possible_gap = self.possible_gap(sample);
        let plotted = self.mode.accepts(sample.value) && (self.show_raw || !possible_gap);
        axes.point(Reading::from(sample), plotted, possible_gap)
    }

    fn pick(&self, ui: &Ui, response: Response, points: &[Point]) -> Option<Pick> {
        let bounds = graph_bounds(response.rect);
        if response.clicked() {
            response.request_focus();
            let row = response
                .interact_pointer_pos()
                .filter(|pos| bounds.y_range().expand(6.0).contains(pos.y))
                .and_then(|pos| pick_sample(points, pos))
                .map(|point| point.reading.row);
            return Some(Pick {
                track: self.track,
                row,
            });
        }
        if self.bands.is_none()
            && response.has_focus()
            && let Some(index) = adjacent_sample(ui, self.session.selected_index(), points.len())
        {
            return Some(Pick {
                track: self.track,
                row: Some(points[index].reading.row),
            });
        }
        self.hover(response, points);
        None
    }

    fn hover(&self, response: Response, points: &[Point]) {
        let Some(pos) = response.hover_pos() else {
            return;
        };
        let channel = self.channel();
        if pos.y < graph_bounds(response.rect).top() - 8.0 {
            let mut text = format!(
                "{}\n{}",
                channel.description.as_deref().unwrap_or(&channel.name),
                channel.unit.as_deref().unwrap_or("Unidad sin declarar"),
            );
            let row = self.session.tracks()[self.track].samples[self.session.selected_index()].row;
            if let Some(variants) = self.declared_variants(row) {
                let channels = &self.session.frame().channels;
                text.push_str(&format!(
                    "\nVariantes declaradas {} / {}: curvas del archivo, no un error absoluto.",
                    channels[variants.minus_channel].name, channels[variants.plus_channel].name,
                ));
            }
            text.push_str("\nClic para ver su evidencia.");
            response
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(text);
        } else if graph_bounds(response.rect).contains(pos) {
            let response = response.on_hover_cursor(CursorIcon::Crosshair);
            if let Some(point) = pick_sample(points, pos) {
                let depth = &self.session.frame().depth;
                response.on_hover_text(format!(
                    "{}: {}{}\n{}: {}{}\nFila {}",
                    channel.name,
                    decimal(point.reading.value, 6),
                    unit_suffix(channel.unit.as_deref()),
                    depth.name,
                    decimal(point.reading.depth, 6),
                    unit_suffix(depth.unit.as_deref()),
                    integer(point.reading.row),
                ));
            }
        }
    }
}

fn adjacent_sample(ui: &Ui, index: usize, count: usize) -> Option<usize> {
    ui.input(|input| {
        if input.key_pressed(Key::ArrowUp) {
            Some(index.saturating_sub(1))
        } else if input.key_pressed(Key::ArrowDown) {
            Some((index + 1).min(count - 1))
        } else {
            None
        }
    })
}

fn paint_profile(painter: &Painter, points: &[Point], color: Color32) {
    for [low, high] in points.as_chunks::<2>().0 {
        painter.line_segment(
            [low.position, high.position],
            Stroke::new(1.2, color.gamma_multiply(0.85)),
        );
        painter.circle_filled(low.position, 0.9, color);
    }
}

fn paint_selection(painter: &Painter, point: &Point, color: Color32, active: bool) {
    let highlight = if point.possible_gap { AMBER } else { color };
    painter.circle(
        point.position,
        if active { 5.8 } else { 4.6 },
        PAPER,
        Stroke::new(if active { 2.0 } else { 1.25 }, highlight),
    );
    if active {
        painter.circle_filled(point.position, 1.7, highlight);
    }
}

fn graph_bounds(rect: Rect) -> Rect {
    Rect::from_min_max(
        rect.left_top() + vec2(8.0, PLOT_TOP),
        rect.right_bottom() - vec2(8.0, 10.0),
    )
}

fn paint_header(painter: &Painter, rect: Rect, track: &TrackPlot<'_>, selected: &Sample) {
    let channel = track.channel();
    let color = track_color(track.track);
    let active = track.track == track.session.active_track();
    let unit = channel.unit.as_deref().unwrap_or("Unidad sin declarar");
    let display_unit = match track.mode {
        ScaleMode::Linear => unit.into(),
        ScaleMode::Logarithmic => format!("{unit} · log₁₀"),
        ScaleMode::Inverted => format!("{unit} · invertida"),
    };
    let header = Rect::from_min_size(rect.min, vec2(rect.width(), HEADER_HEIGHT));
    painter.rect_filled(header, 8, if active { PALE_TEAL } else { SURFACE });
    painter.rect_stroke(
        header,
        8,
        Stroke::new(
            1.0,
            if active {
                color.gamma_multiply(0.6)
            } else {
                EDGE
            },
        ),
        eframe::egui::StrokeKind::Inside,
    );
    header_line(painter, rect, 6.0, &channel.name, heading_font(16.0), color);
    header_line(
        painter,
        rect,
        23.0,
        channel.description.as_deref().unwrap_or("Sin nombre largo"),
        FontId::proportional(12.0),
        INK,
    );
    header_line(
        painter,
        rect,
        36.0,
        &display_unit,
        FontId::proportional(11.5),
        MUTE,
    );
    header_line(
        painter,
        rect,
        49.0,
        &decimal(selected.value, 6),
        FontId::monospace(13.0),
        INK,
    );
    if let Some(variants) = track.declared_variants(selected.row) {
        let channels = &track.session.frame().channels;
        let declared = format!(
            "{} {} · {} {}",
            channels[variants.minus_channel].name,
            decimal(variants.minus_value, 2),
            channels[variants.plus_channel].name,
            decimal(variants.plus_value, 2),
        );
        header_line(
            painter,
            rect,
            64.0,
            &declared,
            FontId::proportional(10.0),
            MUTE,
        );
    }
}

fn header_line(painter: &Painter, rect: Rect, y: f32, text: &str, font: FontId, color: Color32) {
    let mut job = LayoutJob::simple(text.to_owned(), font, color, rect.width() - 16.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    painter.galley(
        rect.left_top() + vec2(8.0, y),
        painter.layout_job(job),
        color,
    );
}

fn paint_grid(painter: &Painter, axes: &Axes) {
    let plot = axes.bounds;
    painter.rect_filled(plot, 5, PAPER);
    let depth = depth_ticks(axes.depth, plot.height());
    for ((fraction, _), (next, _)) in depth.iter().zip(depth.iter().skip(1)) {
        let midpoint = plot.top() + plot.height() * (fraction + next) * 0.5;
        painter.hline(plot.x_range(), midpoint, Stroke::new(1.0, GRID));
    }
    for (fraction, _) in depth {
        let y = plot.top() + plot.height() * fraction;
        painter.hline(plot.x_range(), y, Stroke::new(1.0, GRID_MAJOR));
    }
    if let Some(values) = axes.values {
        let intervals = (plot.width() / 105.0).clamp(1.0, 5.0) as u32;
        let mut ticks: Vec<_> = values.ticks(intervals).collect();
        if values.mode == ScaleMode::Inverted {
            ticks.reverse();
        }
        for &(fraction, _) in &ticks {
            let x = plot.left() + plot.width() * fraction;
            painter.vline(x, plot.y_range(), Stroke::new(1.0, GRID));
        }
        paint_value_labels(painter, plot, &ticks);
    } else {
        painter.text(
            plot.center_top() - vec2(0.0, 4.0),
            Align2::CENTER_BOTTOM,
            "Sin valores en escala",
            FontId::proportional(11.0),
            MUTE,
        );
    }
    for x in [plot.left(), plot.right()] {
        painter.vline(x, plot.y_range(), Stroke::new(1.0, GRID));
    }
}

fn paint_value_labels(painter: &Painter, plot: Rect, ticks: &[(f32, f64)]) {
    let mut row_edges = [f32::NEG_INFINITY; 2];
    for (&(fraction, _), label) in ticks.iter().zip(axis_labels(ticks)) {
        let font_size = (plot.width() / (label.chars().count() as f32 * 0.62)).clamp(8.0, 11.0);
        let galley = painter.layout_no_wrap(label, FontId::monospace(font_size), MUTE);
        let width = galley.size().x;
        let x = (plot.left() + plot.width() * fraction - width * 0.5)
            .clamp(plot.left(), (plot.right() - width).max(plot.left()));
        if let Some(row) = row_edges.iter().position(|edge| x >= *edge + 4.0) {
            row_edges[row] = x + width;
            let y = plot.top() - galley.size().y - 3.0 - row as f32 * 12.0;
            painter.galley(pos2(x, y), galley, MUTE);
        }
    }
}

fn paint_traces(painter: &Painter, plot: Rect, points: &[Point], color: Color32) {
    for segment in points.split(|point| !point.plotted) {
        if segment.len() > 1 {
            painter.add(Shape::line(
                segment.iter().map(|point| point.position).collect(),
                Stroke::new(1.8, color),
            ));
        } else if let [point] = segment {
            painter.circle_filled(point.position, 2.3, color);
        }
    }
    let show_samples = plot.height() / points.len().max(1) as f32 > 13.0;
    for point in points {
        if point.plotted {
            if show_samples || point.possible_gap {
                let point_color = if point.possible_gap { AMBER } else { color };
                painter.circle_filled(point.position, 2.0, point_color);
            }
        } else {
            let stroke = Stroke::new(1.25, if point.possible_gap { AMBER } else { MUTE });
            painter.extend(Shape::dashed_line(
                &[
                    pos2(plot.left(), point.position.y),
                    pos2(plot.right(), point.position.y),
                ],
                stroke,
                6.0,
                5.0,
            ));
            painter.circle(point.position, 4.3, PAPER, stroke);
            if point.possible_gap {
                let label = painter.layout_no_wrap(
                    "Posible hueco".into(),
                    FontId::proportional(11.0),
                    AMBER,
                );
                let position = pos2(
                    plot.right() - label.size().x - 5.0,
                    (point.position.y - label.size().y - 2.0).max(plot.top()),
                );
                painter.rect_filled(
                    Rect::from_min_size(position, label.size()).expand(1.0),
                    2,
                    PAPER,
                );
                painter.galley(position, label, AMBER);
            }
        }
    }
}

fn closest_point(points: &[Point], pos: Pos2) -> Option<&Point> {
    points
        .iter()
        .filter(|point| point.position.distance_sq(pos) <= 100.0)
        .min_by(|left, right| {
            left.position
                .distance_sq(pos)
                .total_cmp(&right.position.distance_sq(pos))
        })
}

fn pick_sample(points: &[Point], pos: Pos2) -> Option<&Point> {
    closest_point(points, pos).or_else(|| {
        points.iter().min_by(|left, right| {
            (left.position.y - pos.y)
                .abs()
                .total_cmp(&(right.position.y - pos.y).abs())
                .then_with(|| {
                    (left.position.x - pos.x)
                        .abs()
                        .total_cmp(&(right.position.x - pos.x).abs())
                })
        })
    })
}
