//! Window chrome and the first-run experience.
use eframe::egui::{
    self, Align, Button, Color32, Layout, Margin, Mesh, Rect, RichText, Sense, Shape, Stroke, Ui,
    pos2, vec2,
};

use super::OPEN_SHORTCUT;
use super::theme::{self, EDGE, GRID, INK, MUTE, PAPER, SURFACE, TEAL, heading, primary, quiet};

#[derive(PartialEq)]
pub(super) enum HeaderAction {
    Open,
    Verify,
    Guide,
    Derived,
}

pub(super) fn header(ui: &mut Ui, busy: bool, has_file: bool) -> Option<HeaderAction> {
    egui::Panel::top("header")
        .exact_size(61.0)
        .show_separator_line(false)
        .frame(
            theme::card()
                .corner_radius(0)
                .inner_margin(Margin::symmetric(20, 8)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                mark(ui);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(heading("Visor DLIS", 18.0));
                    ui.label(RichText::new("REGISTROS DE POZO").size(10.0).color(MUTE));
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let shortcut = ui.ctx().format_shortcut(&OPEN_SHORTCUT);
                    let open = ui
                        .add_enabled(!busy, primary("Abrir DLIS"))
                        .on_hover_text(format!("Abrir archivo DLIS ({shortcut})"))
                        .clicked();
                    let guide = ui
                        .add(Button::new("Guía").frame_when_inactive(false))
                        .clicked();
                    let tools = has_file
                        .then(|| {
                            ui.add_enabled_ui(!busy, |ui| {
                                ui.menu_button("Herramientas", |ui| {
                                    for (label, action) in [
                                        ("Curvas derivadas", HeaderAction::Derived),
                                        ("Verificar ficha", HeaderAction::Verify),
                                    ] {
                                        if ui.button(label).clicked() {
                                            ui.close();
                                            return Some(action);
                                        }
                                    }
                                    None
                                })
                                .inner
                                .flatten()
                            })
                            .inner
                        })
                        .flatten();
                    if open {
                        Some(HeaderAction::Open)
                    } else if guide {
                        Some(HeaderAction::Guide)
                    } else {
                        tools
                    }
                })
                .inner
            })
            .inner
        })
        .inner
}

fn mark(ui: &mut Ui) {
    let (response, painter) = ui.allocate_painter(vec2(38.0, 38.0), Sense::hover());
    let rect = response.rect;
    painter.rect_filled(rect, 11, theme::PALE_TEAL);
    let point = |x, y| rect.min + vec2(x, y);
    painter.line_segment(
        [point(10.0, 9.0), point(10.0, 29.0)],
        Stroke::new(1.0, MUTE),
    );
    for y in [10.0, 16.0, 22.0, 28.0] {
        painter.line_segment([point(10.0, y), point(13.0, y)], Stroke::new(1.0, MUTE));
    }
    painter.add(Shape::line(
        [
            point(21.0, 8.0),
            point(28.0, 14.0),
            point(19.0, 20.0),
            point(26.0, 30.0),
        ]
        .into(),
        Stroke::new(2.0, TEAL),
    ));
}

pub(super) fn backdrop(ui: &Ui) {
    // A single color mesh gives the translucent surfaces depth at any DPI.
    let rect = ui.max_rect().intersect(ui.clip_rect());
    let mut mesh = Mesh::default();
    for (position, color) in [
        (rect.left_top(), Color32::from_rgb(18, 48, 54)),
        (rect.right_top(), Color32::from_rgb(32, 47, 75)),
        (rect.left_bottom(), PAPER),
        (rect.right_bottom(), Color32::from_rgb(17, 24, 40)),
    ] {
        mesh.colored_vertex(position, color);
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 1, 3);
    ui.painter().add(mesh);
}

pub(super) fn welcome(ui: &mut Ui, busy: bool) -> bool {
    egui::ScrollArea::vertical()
        .show(ui, |ui| {
            ui.add_space((ui.available_height() * 0.10).clamp(12.0, 72.0));
            ui.vertical_centered(|ui| {
                let width = ui.available_width().min(1020.0);
                ui.allocate_ui_with_layout(vec2(width, 0.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_width(width);
                    let open = theme::hero_card()
                        .inner_margin(24)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.columns(2, |columns| {
                                let open = welcome_intro(&mut columns[0], busy);
                                preview(&mut columns[1]);
                                open
                            })
                        })
                        .inner;
                    ui.add_space(10.0);
                    ui.columns(3, |columns| {
                        for (column, (step, title, text)) in columns.iter_mut().zip([
                            (
                                "01",
                                "Abre un registro",
                                "Selecciona un archivo DLIS de tu equipo.",
                            ),
                            (
                                "02",
                                "Explora las curvas",
                                "Compara hasta cuatro pistas en el mismo eje.",
                            ),
                            (
                                "03",
                                "Verifica la lectura",
                                "Selecciona una muestra para ver sus bytes.",
                            ),
                        ]) {
                            theme::card().show(column, |ui| {
                                ui.set_min_size(vec2(ui.available_width(), 94.0));
                                theme::eyebrow(ui, step);
                                ui.label(heading(title, 15.0));
                                quiet(ui, text);
                            });
                        }
                    });
                    open
                })
                .inner
            })
            .inner
        })
        .inner
}

fn welcome_intro(ui: &mut Ui, busy: bool) -> bool {
    theme::eyebrow(ui, "BITÁCORA DIGITAL  /  DLIS V1");
    ui.add_space(6.0);
    ui.label(heading("Del registro\na la muestra", 38.0));
    ui.add_space(4.0);
    ui.label(
        RichText::new("Explora registros de pozo y comprueba de dónde sale cada lectura.")
            .color(INK)
            .size(15.0),
    );
    ui.add_space(12.0);
    let open = ui
        .horizontal(|ui| {
            ui.add_enabled(!busy, primary("Elegir archivo DLIS"))
                .clicked()
        })
        .inner;
    let shortcut = ui.ctx().format_shortcut(&OPEN_SHORTCUT);
    quiet(ui, format!("Solo lectura · {shortcut}"));
    #[cfg(target_pointer_width = "32")]
    quiet(ui, "Compilación de 32 bits · archivos hasta 128 MiB");
    open
}

fn preview(ui: &mut Ui) {
    theme::inset().show(ui, |ui| {
        theme::eyebrow(ui, "VISTA ILUSTRATIVA");
        let (response, painter) =
            ui.allocate_painter(vec2(ui.available_width(), 190.0), Sense::hover());
        let rect = response.rect;
        let traces = [
            (
                "GR",
                [
                    0.22, 0.40, 0.34, 0.68, 0.77, 0.50, 0.57, 0.43, 0.22, 0.33, 0.44,
                ],
            ),
            (
                "RHOB",
                [
                    0.78, 0.67, 0.48, 0.49, 0.24, 0.29, 0.55, 0.69, 0.63, 0.76, 0.84,
                ],
            ),
            (
                "NPHI",
                [
                    0.57, 0.43, 0.57, 0.63, 0.80, 0.64, 0.39, 0.31, 0.49, 0.34, 0.39,
                ],
            ),
        ];
        let width = rect.width() / traces.len() as f32;
        for (index, (name, values)) in traces.into_iter().enumerate() {
            let x = rect.left() + index as f32 * width;
            let lane = Rect::from_min_max(
                pos2(x + 2.0, rect.top() + 23.0),
                pos2(x + width - 4.0, rect.bottom() - 2.0),
            );
            let color = theme::track_color(index);
            painter.rect_filled(lane, 4, SURFACE);
            painter.text(
                pos2(lane.left() + 4.0, rect.top() + 2.0),
                egui::Align2::LEFT_TOP,
                name,
                theme::heading_font(11.0),
                color,
            );
            for step in 1..10 {
                let y = lane.top() + lane.height() * step as f32 / 10.0;
                painter.hline(lane.x_range(), y, Stroke::new(1.0, GRID));
            }
            let points: Vec<_> = values
                .into_iter()
                .enumerate()
                .map(|(row, value)| {
                    lane.left_top() + vec2(lane.width() * value, lane.height() * row as f32 / 10.0)
                })
                .collect();
            let selected = points[6];
            painter.hline(lane.x_range(), selected.y, Stroke::new(1.0, EDGE));
            painter.add(Shape::line(points, Stroke::new(1.8, color)));
            painter.circle(selected, 4.0, PAPER, Stroke::new(1.5, color));
        }
    });
}
