//! Diálogo de guardado CSV y trabajo de escritura en segundo plano. El archivo
//! se publica con nombre nuevo; nunca reemplaza uno existente.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use eframe::egui::{Context, Ui, vec2};
use egui_file_dialog::{DialogState, FileDialog, FileDialogLabels, Filter};
use visor_dlis::bundle::BundleReport;
use visor_dlis::export::CurveExport;
use visor_dlis::format::integer;
use visor_dlis::model::ReadResult;

use super::{AMBER, TEAL};

pub(super) struct ExportDialog {
    picker: FileDialog,
    pending: Option<CurveExport>,
    worker: Option<Receiver<ReadResult<(PathBuf, usize)>>>,
    saved: Option<ReadResult<(PathBuf, usize)>>,
    last_export: Option<CurveExport>,
    last_csv: Option<PathBuf>,
    bundle_picker: FileDialog,
    bundle_source: Option<(CurveExport, PathBuf)>,
    bundle_worker: Option<Receiver<ReadResult<BundleReport>>>,
    bundle_status: Option<ReadResult<PathBuf>>,
}

impl ExportDialog {
    pub(super) fn new() -> Self {
        let picker = FileDialog::new()
            .labels(FileDialogLabels {
                title_save_file: "Exportar Vsh a CSV".into(),
                save_button: "Guardar CSV".into(),
                cancel_button: "Cancelar".into(),
                file_name: "Nombre del archivo:".into(),
                err_empty_file_name: "Escribe un nombre para el CSV.".into(),
                err_file_exists: "El destino ya existe. Elige otro nombre.".into(),
                heading_places: "Lugares".into(),
                home_dir: "Inicio".into(),
                ..Default::default()
            })
            .id(eframe::egui::Id::unique("export_curve"))
            .allow_file_overwrite(false)
            .default_file_name("vsh.csv")
            .add_file_filter(
                "CSV",
                Filter::new(|path: &Path| {
                    path.extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("csv"))
                }),
            )
            .default_file_filter("CSV");
        let bundle_picker = FileDialog::new()
            .labels(FileDialogLabels {
                title_select_directory: "Elegir carpeta del paquete de evidencia".into(),
                cancel_button: "Cancelar".into(),
                heading_places: "Lugares".into(),
                home_dir: "Inicio".into(),
                ..Default::default()
            })
            .id(eframe::egui::Id::unique("bundle_directory"));
        Self {
            picker,
            pending: None,
            worker: None,
            saved: None,
            last_export: None,
            last_csv: None,
            bundle_picker,
            bundle_source: None,
            bundle_worker: None,
            bundle_status: None,
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.pending.is_some() || self.worker.is_some() || self.bundle_worker.is_some()
    }

    pub(super) fn choose(&mut self, export: ReadResult<CurveExport>, ctx: &Context) {
        self.saved = None;
        self.last_export = None;
        self.last_csv = None;
        self.bundle_status = None;
        let export = match export {
            Ok(export) => export,
            Err(error) => {
                self.saved = Some(Err(error));
                return;
            }
        };
        let size = vec2(700.0, 460.0);
        self.picker.config_mut().default_size = size;
        self.picker.config_mut().default_pos = Some(ctx.content_rect().center() - size * 0.5);
        self.picker.config_mut().default_file_name = export.default_filename().into();
        self.picker.config_mut().labels.title_save_file =
            format!("Exportar {} a CSV", export.name());
        self.pending = Some(export);
        self.picker.save_file();
    }

    pub(super) fn update(&mut self, ctx: &Context) {
        if self.pending.is_some() {
            self.picker.update(ctx);
            if let Some(path) = self.picker.take_picked() {
                if let Some(export) = self.pending.take() {
                    self.start(export, path, ctx.clone());
                }
            } else if *self.picker.state() == DialogState::Cancelled {
                self.pending = None;
            }
        }
        if self.bundle_source.is_some() {
            self.bundle_picker.update(ctx);
            if let Some(directory) = self.bundle_picker.take_picked() {
                if let Some((export, csv)) = self.bundle_source.take() {
                    self.start_bundle(export, csv, directory, ctx.clone());
                }
            } else if *self.bundle_picker.state() == DialogState::Cancelled {
                self.bundle_source = None;
            }
        }
    }

    fn start(&mut self, export: CurveExport, mut path: PathBuf, ctx: Context) {
        if path.extension().is_none() {
            path.set_extension("csv");
        }
        self.last_export = Some(export.clone());
        self.last_csv = None;
        let (send, receive) = channel();
        match std::thread::Builder::new()
            .name("exportar-curva".into())
            .spawn(move || {
                let result = export.save(&path).map(|rows| (path, rows));
                let _ = send.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => self.worker = Some(receive),
            Err(error) => {
                self.last_export = None;
                self.saved = Some(Err(format!("No se pudo iniciar la exportación: {error}")))
            }
        }
    }

    fn start_bundle(
        &mut self,
        export: CurveExport,
        csv: PathBuf,
        directory: PathBuf,
        ctx: Context,
    ) {
        let (send, receive) = channel();
        match std::thread::Builder::new()
            .name("empaquetar-evidencia".into())
            .spawn(move || {
                let result = export.bundle(&csv, &directory);
                let _ = send.send(result);
                ctx.request_repaint();
            }) {
            Ok(_) => {
                self.bundle_status = None;
                self.bundle_worker = Some(receive);
            }
            Err(error) => {
                self.bundle_status = Some(Err(format!(
                    "No se pudo iniciar el paquete de evidencia: {error}"
                )));
            }
        }
    }

    fn open_bundle_picker(&mut self, ctx: &Context) {
        let (Some(export), Some(csv)) = (self.last_export.clone(), self.last_csv.clone()) else {
            return;
        };
        self.bundle_source = Some((export, csv.clone()));
        let size = vec2(700.0, 460.0);
        self.bundle_picker.config_mut().default_size = size;
        self.bundle_picker.config_mut().default_pos =
            Some(ctx.content_rect().center() - size * 0.5);
        if let Some(parent) = csv.parent() {
            self.bundle_picker.config_mut().initial_directory = parent.to_path_buf();
        }
        self.bundle_status = None;
        self.bundle_picker.pick_directory();
    }

    pub(super) fn finish(&mut self) {
        if let Some(worker) = &self.worker {
            match worker.try_recv() {
                Ok(result) => {
                    if let Ok((path, _)) = &result {
                        self.last_csv = Some(path.clone());
                    } else {
                        self.last_export = None;
                    }
                    self.worker = None;
                    self.saved = Some(result);
                }
                Err(TryRecvError::Empty) => {}
                Err(TryRecvError::Disconnected) => {
                    self.worker = None;
                    self.last_export = None;
                    self.saved = Some(Err("Se interrumpió la exportación de la curva.".into()));
                }
            }
        }
        if let Some(worker) = &self.bundle_worker {
            let result = match worker.try_recv() {
                Ok(result) => result,
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    Err("Se interrumpió la creación del paquete de evidencia.".into())
                }
            };
            self.bundle_worker = None;
            self.bundle_status = Some(result.map(|report| report.directory));
        }
    }

    pub(super) fn show_status(&mut self, ui: &mut Ui) {
        if self.worker.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Exportando curva…");
            });
        }
        if self.bundle_worker.is_some() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Creando paquete de evidencia…");
            });
        }
        let mut request_bundle = false;
        if let Some(saved) = &self.saved {
            let close = ui
                .horizontal_wrapped(|ui| {
                    match saved {
                        Ok((path, rows)) => {
                            ui.colored_label(
                                TEAL,
                                format!(
                                    "CSV guardado: {} filas en {}",
                                    integer(*rows),
                                    path.display()
                                ),
                            );
                            if self.last_csv.as_deref() == Some(path.as_path())
                                && ui
                                    .small_button("Crear paquete de evidencia")
                                    .on_hover_text(
                                        "Copia el CSV a una carpeta nueva o vacía con manifiesto y LEEME.",
                                    )
                                    .clicked()
                            {
                                request_bundle = true;
                            }
                        }
                        Err(error) => {
                            ui.colored_label(AMBER, error);
                        }
                    }
                    ui.small_button("Cerrar aviso").clicked()
                })
                .inner;
            if close {
                self.saved = None;
            }
        }
        if request_bundle {
            self.open_bundle_picker(ui.ctx());
        }
        if let Some(status) = &self.bundle_status {
            let close = ui
                .horizontal_wrapped(|ui| {
                    match status {
                        Ok(directory) => ui.colored_label(
                            TEAL,
                            format!("Paquete guardado en {}", directory.display()),
                        ),
                        Err(error) => ui.colored_label(AMBER, error),
                    };
                    ui.small_button("Cerrar aviso").clicked()
                })
                .inner;
            if close {
                self.bundle_status = None;
            }
        }
    }
}
