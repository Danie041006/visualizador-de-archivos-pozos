#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

//! Arranque de la aplicación de escritorio. El lector y los cálculos viven en
//! la biblioteca; aquí solo se configura la ventana y se delega en `desktop`.

mod desktop;

use std::path::PathBuf;

use eframe::egui;

fn main() -> eframe::Result {
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Glow,
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 805.0])
            .with_min_inner_size([810.0, 610.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Visor DLIS",
        options,
        Box::new(move |cc| Ok(Box::new(desktop::Desktop::new(&cc.egui_ctx, file)))),
    )
}
