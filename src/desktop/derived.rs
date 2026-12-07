//! Gestor en memoria de configuraciones Vsh y φD: nombres, versiones,
//! comparación en una misma fila, pasaportes y exportaciones.
use eframe::egui::{self, Button, ComboBox, Context, Grid, TextEdit, Ui};
use visor_dlis::export::CurveExport;
use visor_dlis::format::{decimal, hex_bytes, integer, physical_location, unit_suffix};
use visor_dlis::model::{Catalog, CurveLocation, ReadResult, Sample};
use visor_dlis::petrophysics::{
    DENSITY_FORMULA, DensityPorosityParameters, Formula, LINEAR_VSH_FORMULA, VshParameters,
};
use visor_dlis::session::Session;

use super::{AMBER, TEAL, quiet};

const CONFIG_SCHEMA: &str = "visor-dlis-derivadas-1";
const MAX_IMPORT_BYTES: usize = 1024 * 1024;
const CONFIG_COLUMNS: [&str; 15] = [
    "esquema",
    "sha256_dlis",
    "grupo",
    "archivo_logico",
    "origen_grupo",
    "copia_grupo",
    "curva",
    "origen_curva",
    "copia_curva",
    "tipo",
    "nombre",
    "version",
    "parametro_1",
    "parametro_2",
    "recorte",
];

#[derive(Clone, Copy, Eq, PartialEq)]
enum Kind {
    Vsh,
    Density,
}

impl Kind {
    fn label(self) -> &'static str {
        match self {
            Self::Vsh => "Vsh",
            Self::Density => "φD",
        }
    }

    fn formula(self) -> Formula {
        match self {
            Self::Vsh => LINEAR_VSH_FORMULA,
            Self::Density => DENSITY_FORMULA,
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Vsh => "vsh",
            Self::Density => "phi_d",
        }
    }

    fn from_key(key: &str) -> ReadResult<Self> {
        match key {
            "vsh" => Ok(Self::Vsh),
            "phi_d" => Ok(Self::Density),
            _ => Err(format!("El tipo de configuración «{key}» no se reconoce.")),
        }
    }

    fn source(self, session: &Session) -> ReadResult<Source> {
        let frame = session.frame();
        let channel = match self {
            Self::Vsh if frame.is_gamma_ray_for_vsh(session.channel_id()) => session.channel_id(),
            Self::Vsh => return Err("Activa una curva GR con unidad gAPI o API.".into()),
            Self::Density => {
                frame
                    .density_neutron_pair()
                    .ok_or("φD requiere RHOB en g/cm³ y NPHI con unidad de porosidad en el grupo.")?
                    .density
            }
        };
        Ok(Source {
            kind: self,
            location: CurveLocation {
                frame: session.frame_id(),
                channel,
            },
        })
    }
}

#[derive(Clone, Copy, Eq, PartialEq)]
struct Source {
    kind: Kind,
    location: CurveLocation,
}

impl Source {
    fn check(self, session: &Session) -> ReadResult<()> {
        if self.location.frame != session.frame_id() {
            return Err("Activa el grupo de esta configuración para calcular o exportar.".into());
        }
        if self.kind.source(session)? != self {
            return Err(
                "Activa la curva de entrada de esta configuración para calcular o exportar.".into(),
            );
        }
        Ok(())
    }

    fn label(self, catalog: &Catalog) -> String {
        let frame = &catalog.frames[self.location.frame];
        let curve = &frame.channels[self.location.channel];
        format!(
            "{} / lógico {} (origen {}, copia {}) · {}{} (origen {}, copia {})",
            frame.label,
            frame.logical_file,
            frame.origin,
            frame.copy,
            curve.name,
            unit_suffix(curve.unit.as_deref()),
            curve.origin,
            curve.copy,
        )
    }

    fn read(self, session: &Session, row: usize) -> ReadResult<Sample> {
        self.check(session)?;
        let sample = session.read_sample(self.location.channel, row)?;
        if sample.row != row {
            return Err("El lector no devolvió la fila solicitada.".into());
        }
        Ok(sample)
    }
}

#[derive(Clone, Copy)]
enum Calculation {
    Vsh(VshParameters),
    Density(DensityPorosityParameters),
}

impl Calculation {
    fn kind(self) -> Kind {
        match self {
            Self::Vsh(_) => Kind::Vsh,
            Self::Density(_) => Kind::Density,
        }
    }

    fn result(self, sample: f64) -> ReadResult<(f64, Option<String>)> {
        if !sample.is_finite() {
            return Err("Lectura no finita.".into());
        }
        let (value, raw) = match self {
            Self::Vsh(parameters) => {
                let evaluation = parameters.evaluate(sample);
                (evaluation.value, evaluation.raw)
            }
            Self::Density(_) if sample <= 0.0 => return Err("RHOB no positiva.".into()),
            Self::Density(parameters) => {
                let value = parameters.density_porosity(sample);
                (value, value)
            }
        };
        if !value.is_finite() {
            return Err("Resultado no finito.".into());
        }
        let note = if raw != value {
            Some(format!("Sin recorte: {} v/v", decimal(raw, 6)))
        } else if !(0.0..=1.0).contains(&value) {
            Some("Fuera de 0–1 v/v; se conserva.".into())
        } else {
            None
        };
        Ok((value, note))
    }

    fn label(self) -> String {
        match self {
            Self::Vsh(p) => format!(
                "GRmin {} · GRmax {}\n{}",
                p.gr_min,
                p.gr_max,
                p.clip_label()
            ),
            Self::Density(p) => format!("ρma {} · ρf {} g/cm³", p.matrix, p.fluid),
        }
    }

    fn passport(self, session: &Session, source: Source, row: usize) -> ReadResult<String> {
        source.check(session)?;
        match self {
            Self::Vsh(p) => session.vsh_card_at(source.location.channel, row, p),
            Self::Density(p) => session.density_porosity_card_at(row, p),
        }
    }

    fn export(self, session: &Session, source: Source) -> ReadResult<CurveExport> {
        source.check(session)?;
        match self {
            Self::Vsh(p) => session.vsh_export(p),
            Self::Density(p) => session.density_export(p),
        }
    }
}

#[derive(Default)]
struct ParameterFields {
    first: String,
    second: String,
    clip: bool,
}

impl ParameterFields {
    fn from_calculation(calculation: Calculation) -> Self {
        match calculation {
            Calculation::Vsh(p) => Self {
                first: p.gr_min.to_string(),
                second: p.gr_max.to_string(),
                clip: p.clip_to_unit,
            },
            Calculation::Density(p) => Self {
                first: p.matrix.to_string(),
                second: p.fluid.to_string(),
                clip: false,
            },
        }
    }

    fn calculation(&self, kind: Kind) -> ReadResult<Calculation> {
        let parse = |input: &str| {
            input
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .map_err(|_| "Introduce los dos parámetros como números.".to_owned())
        };
        let first = parse(&self.first)?;
        let second = parse(&self.second)?;
        match kind {
            Kind::Vsh => VshParameters::new(first, second, self.clip).map(Calculation::Vsh),
            Kind::Density => {
                DensityPorosityParameters::new(first, second).map(Calculation::Density)
            }
        }
    }

    fn show(&mut self, ui: &mut Ui, kind: Kind) {
        let (first, second, unit) = match kind {
            Kind::Vsh => ("GRmin", "GRmax", "gAPI"),
            Kind::Density => ("ρma", "ρf", "g/cm³"),
        };
        ui.horizontal_wrapped(|ui| {
            ui.label(first);
            ui.add(TextEdit::singleline(&mut self.first).desired_width(76.0));
            ui.label(second);
            ui.add(TextEdit::singleline(&mut self.second).desired_width(76.0));
            ui.label(unit);
        });
        if kind == Kind::Vsh {
            ui.checkbox(&mut self.clip, "Recortar resultado a 0–1 v/v");
        }
    }
}

struct Version {
    number: usize,
    calculation: Calculation,
}

struct Configuration {
    name: String,
    source: Source,
    versions: Vec<Version>,
    next_version: usize,
}

impl Configuration {
    fn new(name: String, source: Source, calculation: Calculation) -> Self {
        let mut configuration = Self {
            name,
            source,
            versions: Vec::new(),
            next_version: 1,
        };
        configuration.add_version(calculation);
        configuration
    }

    fn add_version(&mut self, calculation: Calculation) {
        self.versions.push(Version {
            number: self.next_version,
            calculation,
        });
        self.next_version += 1;
    }
}

enum Editor {
    Save {
        source: Source,
        name: String,
        fields: ParameterFields,
        existing: Option<usize>,
    },
    Rename(usize, String),
}

#[derive(Default)]
pub(super) struct DerivedCurves {
    visible: bool,
    raise_window: bool,
    fingerprint: String,
    configurations: Vec<Configuration>,
    selected: usize,
    editor: Option<Editor>,
    row_frame: Option<usize>,
    row_input: String,
    notice: Option<ReadResult<String>>,
    export_available: bool,
    export_requested: Option<ReadResult<CurveExport>>,
    import_text: String,
    import_open: bool,
}

impl DerivedCurves {
    pub(super) fn open(&mut self) {
        self.visible = true;
        self.raise_window = true;
    }

    pub(super) fn close(&mut self) {
        self.visible = false;
        self.raise_window = false;
    }

    /// Abre un borrador con los parámetros del inspector y sigue su fila activa.
    pub(super) fn stage_vsh(&mut self, session: &Session, parameters: VshParameters) {
        self.stage(session, None, Calculation::Vsh(parameters));
    }

    /// Abre un borrador con los parámetros y la fila seleccionada en el cruce.
    pub(super) fn stage_density(
        &mut self,
        session: &Session,
        row: usize,
        parameters: DensityPorosityParameters,
    ) {
        self.stage(session, Some(row), Calculation::Density(parameters));
    }

    pub(super) fn set_export_available(&mut self, available: bool) {
        self.export_available = available;
    }

    /// Pasa la exportación al diálogo CSV compartido de Desktop.
    pub(super) fn take_export(&mut self) -> Option<ReadResult<CurveExport>> {
        self.export_requested.take()
    }

    /// Serializa las configuraciones para que el usuario las guarde como texto.
    /// Serializa las configuraciones para que el usuario las guarde como texto.
    pub(super) fn configuration_text(&self, session: &Session) -> ReadResult<String> {
        if self.fingerprint != session.catalog().sha256 {
            return Err("Las configuraciones no pertenecen al DLIS abierto.".into());
        }
        if self.configurations.is_empty() {
            return Err("No hay configuraciones para copiar.".into());
        }
        let mut writer = csv::Writer::from_writer(Vec::new());
        writer.write_record(CONFIG_COLUMNS).map_err(config_error)?;
        for configuration in &self.configurations {
            write_configuration(&mut writer, session.catalog(), configuration)?;
        }
        let bytes = writer
            .into_inner()
            .map_err(|error| config_error(error.error()))?;
        String::from_utf8(bytes).map_err(|_| "Las configuraciones no son UTF-8.".into())
    }

    /// Añade configuraciones de un texto versionado; no reemplaza nombres existentes.
    pub(super) fn load_configurations(
        &mut self,
        session: &Session,
        text: &str,
    ) -> ReadResult<String> {
        if text.len() > MAX_IMPORT_BYTES {
            return Err("El texto de configuraciones supera 1 MiB.".into());
        }
        self.bind(session);
        let imported = parse_import(session, text)?;
        let count = imported.len();
        self.apply_import(imported)?;
        self.notice = None;
        Ok(format!("{count} configuraciones cargadas."))
    }

    /// Copia un resumen de la curva completa; el CSV sigue siendo la evidencia por fila.
    fn summary_text(
        session: &Session,
        configuration: &Configuration,
        version: &Version,
    ) -> ReadResult<String> {
        let source = configuration.source;
        source.check(session)?;
        let frame = session.frame();
        let curve = &frame.channels[source.location.channel];
        let formula = source.kind.formula();
        let mut summary = CurveSummary::default();
        session.visit_values(
            source.location.channel,
            0..frame.row_count,
            |_, _, value| {
                summary.visit(version.calculation, value);
            },
        )?;
        let first = source.read(session, 1)?;
        let last = source.read(session, frame.row_count)?;
        Ok(format!(
            "\
Resumen de curva derivada · Visor DLIS
Versión del texto: 1
Archivo: {}
SHA-256: {}
Grupo: {} / lógico {} (origen {}, copia {})
Curva de entrada: {}{} (origen {}, copia {})
Fuente declarada: {}
Fórmula: {} v{} · {}
Parámetros: {}
Filas del grupo: {}
Resultados finitos: {}
Sin cálculo: {}
Entradas no finitas: {}
Fuera de 0–1 v/v (o sin recorte): {}
Rango de resultados: {}
Primera fila: {}
Última fila: {}
Nota: resumen de sesión; el CSV completo es la evidencia por fila y el pasaporte verifica una muestra.",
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
            curve.source.as_ref().map_or_else(
                || "sin referencia declarada".into(),
                |source| format!("{} {} · origen {} · copia {}", source.kind, source.name, source.origin, source.copy)
            ),
            formula.id,
            formula.version,
            formula.expression,
            version.calculation.label().replace('\n', " · "),
            frame.row_count,
            summary.finite,
            summary.no_calculation,
            summary.non_finite,
            summary.outside,
            summary.range_text(),
            sample_summary(&first, version.calculation),
            sample_summary(&last, version.calculation),
        ))
    }

    fn apply_import(&mut self, imported: Vec<ImportedConfiguration>) -> ReadResult<()> {
        self.check_import_names(&imported)?;
        for mut configuration in imported {
            configuration.versions.sort_by_key(|version| version.number);
            let next_version = configuration
                .versions
                .last()
                .map_or(1, |version| version.number + 1);
            self.configurations.push(Configuration {
                name: configuration.name,
                source: configuration.source,
                versions: configuration.versions,
                next_version,
            });
        }
        self.selected = self.configurations.len() - 1;
        Ok(())
    }

    fn check_import_names(&self, imported: &[ImportedConfiguration]) -> ReadResult<()> {
        for configuration in imported {
            if self
                .configurations
                .iter()
                .any(|existing| existing.name.eq_ignore_ascii_case(&configuration.name))
            {
                return Err(format!(
                    "Ya existe una configuración llamada «{}». Renómbrala antes de cargar.",
                    configuration.name
                ));
            }
        }
        Ok(())
    }

    fn stage(&mut self, session: &Session, row: Option<usize>, calculation: Calculation) {
        self.open();
        self.bind(session);
        self.editor = None;
        self.row_input = row.map_or_else(String::new, |row| row.to_string());
        match calculation.kind().source(session) {
            Ok(source) => {
                self.edit_parameters(source, ParameterFields::from_calculation(calculation), None)
            }
            Err(error) => self.notice = Some(Err(error)),
        }
    }

    fn edit_parameters(
        &mut self,
        source: Source,
        fields: ParameterFields,
        existing: Option<usize>,
    ) {
        self.editor = Some(Editor::Save {
            source,
            name: String::new(),
            fields,
            existing,
        });
        self.notice = None;
    }

    fn bind(&mut self, session: &Session) {
        if self.fingerprint != session.catalog().sha256 {
            *self = Self {
                visible: self.visible,
                raise_window: self.raise_window,
                export_available: self.export_available,
                fingerprint: session.catalog().sha256.clone(),
                ..Self::default()
            };
        }
        if self.row_frame != Some(session.frame_id()) {
            self.row_frame = Some(session.frame_id());
            self.row_input.clear();
        }
    }

    pub(super) fn show(&mut self, ctx: &Context, session: &Session) {
        if !self.visible {
            return;
        }
        self.bind(session);
        let mut visible = self.visible;
        let shown = egui::Window::new("Curvas derivadas")
            .open(&mut visible)
            .collapsible(false)
            .default_width(680.0)
            .max_height((ctx.content_rect().height() - 48.0).max(120.0))
            .vscroll(true)
            .show(ctx, |ui| self.show_contents(ui, session));
        if std::mem::take(&mut self.raise_window)
            && let Some(shown) = shown
        {
            ctx.move_to_top(shown.response.layer_id);
        }
        self.visible = visible;
    }

    fn show_contents(&mut self, ui: &mut Ui, session: &Session) {
        ui.strong(&session.catalog().name);
        quiet(
            ui,
            "Las configuraciones se conservan mientras este DLIS esté abierto.",
        );
        ui.add_space(6.0);
        ui.add_enabled_ui(self.editor.is_none(), |ui| {
            self.creation_buttons(ui, session);
            self.configuration_picker(ui, session);
        });
        self.show_editor(ui, session);
        self.show_import(ui, session);
        if let Some(notice) = &self.notice {
            match notice {
                Ok(message) => ui.colored_label(TEAL, message),
                Err(error) => ui.colored_label(AMBER, error),
            };
        }
        if let Some(configuration) = self.configurations.get(self.selected) {
            let source = configuration.source;
            ui.separator();
            let formula = source.kind.formula();
            ui.strong(formula.expression);
            quiet(
                ui,
                format!(
                    "Fórmula {} v{} · Resultado en {}",
                    formula.id, formula.version, formula.output_unit
                ),
            );
            ui.label(source.label(session.catalog()));
            match source.check(session) {
                Ok(()) => self.show_comparison(ui, session, source),
                Err(error) => {
                    ui.colored_label(AMBER, error);
                }
            }
        } else if self.editor.is_none() {
            quiet(
                ui,
                "Crea una configuración para el grupo y la curva activos.",
            );
        }
    }

    fn show_import(&mut self, ui: &mut Ui, session: &Session) {
        let label = if self.import_open {
            "▾ Importar configuraciones"
        } else {
            "▸ Importar configuraciones"
        };
        if ui.selectable_label(self.import_open, label).clicked() {
            self.import_open = !self.import_open;
        }
        if !self.import_open {
            return;
        }
        quiet(
            ui,
            "Pega el texto copiado de otra sesión. Solo se acepta para este mismo DLIS.",
        );
        ui.add(
            TextEdit::multiline(&mut self.import_text)
                .id_salt("derived_import")
                .desired_rows(4)
                .desired_width(f32::INFINITY)
                .char_limit(MAX_IMPORT_BYTES),
        );
        if ui
            .add_enabled(
                !self.import_text.trim().is_empty(),
                Button::new("Cargar configuraciones"),
            )
            .clicked()
        {
            let text = std::mem::take(&mut self.import_text);
            let result = self.load_configurations(session, &text);
            if result.is_ok() {
                self.import_text.clear();
                self.import_open = false;
            } else {
                self.import_text = text;
            }
            self.notice = Some(result);
        }
    }

    fn creation_buttons(&mut self, ui: &mut Ui, session: &Session) {
        ui.horizontal_wrapped(|ui| {
            for kind in [Kind::Vsh, Kind::Density] {
                let source = kind.source(session);
                if ui
                    .add_enabled(
                        source.is_ok(),
                        Button::new(format!("Nueva {}", kind.label())),
                    )
                    .on_disabled_hover_text(source.as_ref().err().map_or("", String::as_str))
                    .clicked()
                    && let Ok(source) = source
                {
                    self.edit_parameters(source, ParameterFields::default(), None);
                }
            }
            if ui
                .add_enabled(
                    !self.configurations.is_empty(),
                    Button::new("Copiar configuraciones"),
                )
                .on_hover_text(
                    "Copia un texto versionado para guardarlo y volver a cargarlo en otra sesión.",
                )
                .clicked()
            {
                self.notice = Some(self.configuration_text(session).map(|text| {
                    ui.ctx().copy_text(text);
                    "Configuraciones copiadas. Guárdalas como texto UTF-8.".into()
                }));
            }
        });
    }

    fn configuration_picker(&mut self, ui: &mut Ui, session: &Session) {
        let Some(selected) = self.configurations.get(self.selected) else {
            return;
        };
        let selected_label = format!("{} · {}", selected.name, selected.source.kind.label());
        let previous = self.selected;
        ui.horizontal_wrapped(|ui| {
            ComboBox::from_id_salt("derived_configuration")
                .width(225.0)
                .truncate()
                .selected_text(selected_label)
                .show_ui(ui, |ui| {
                    for (index, configuration) in self.configurations.iter().enumerate() {
                        ui.selectable_value(
                            &mut self.selected,
                            index,
                            format!(
                                "{} · {}",
                                configuration.name,
                                configuration.source.kind.label()
                            ),
                        )
                        .on_hover_text(configuration.source.label(session.catalog()));
                    }
                });
            let selected = &self.configurations[self.selected];
            let applicability = selected.source.check(session);
            if ui
                .add_enabled(applicability.is_ok(), Button::new("Nueva versión"))
                .on_disabled_hover_text(applicability.as_ref().err().map_or("", String::as_str))
                .clicked()
                && let Some(latest) = selected.versions.last()
            {
                self.edit_parameters(
                    selected.source,
                    ParameterFields::from_calculation(latest.calculation),
                    Some(self.selected),
                );
                return;
            }
            if ui.button("Renombrar").clicked() {
                self.editor = Some(Editor::Rename(self.selected, selected.name.clone()));
                self.notice = None;
            }
            if ui.button("Quitar configuración").clicked() {
                self.configurations.remove(self.selected);
                self.selected = self
                    .selected
                    .min(self.configurations.len().saturating_sub(1));
                self.notice = Some(Ok("Configuración quitada.".into()));
            } else if self.selected != previous {
                self.notice = None;
            }
        });
    }

    fn show_editor(&mut self, ui: &mut Ui, session: &Session) {
        let Some(mut editor) = self.editor.take() else {
            return;
        };
        ui.separator();
        match &mut editor {
            Editor::Save {
                source,
                name,
                fields,
                existing,
            } => {
                ui.strong(format!("Guardar parámetros · {}", source.kind.label()));
                ui.label(source.label(session.catalog()));
                self.version_destination(ui, *source, existing);
                if existing.is_none() {
                    name_field(ui, name);
                }
                fields.show(ui, source.kind);
            }
            Editor::Rename(_, name) => {
                ui.strong("Renombrar configuración");
                name_field(ui, name);
            }
        }
        let (save, cancel) = ui
            .horizontal(|ui| {
                (
                    ui.button("Guardar").clicked(),
                    ui.button("Cancelar").clicked(),
                )
            })
            .inner;
        if cancel {
            self.notice = None;
            return;
        }
        if save {
            self.notice = Some(self.save_editor(session, &editor));
            if self.notice.as_ref().is_some_and(Result::is_ok) {
                return;
            }
        }
        self.editor = Some(editor);
    }

    fn version_destination(&self, ui: &mut Ui, source: Source, existing: &mut Option<usize>) {
        let mut compatible = self
            .configurations
            .iter()
            .enumerate()
            .filter(|(_, configuration)| configuration.source == source)
            .peekable();
        if compatible.peek().is_none() {
            return;
        }
        ComboBox::from_id_salt("derived_destination")
            .selected_text(existing.map_or_else(
                || "Nueva configuración".into(),
                |index| {
                    let configuration = &self.configurations[index];
                    format!(
                        "{} · versión {}",
                        configuration.name, configuration.next_version
                    )
                },
            ))
            .show_ui(ui, |ui| {
                ui.selectable_value(existing, None, "Nueva configuración");
                for (index, configuration) in compatible {
                    ui.selectable_value(
                        existing,
                        Some(index),
                        format!("Nueva versión de {}", configuration.name),
                    );
                }
            });
    }

    fn save_editor(&mut self, session: &Session, editor: &Editor) -> ReadResult<String> {
        match editor {
            Editor::Save {
                source,
                name,
                fields,
                existing,
            } => {
                source.check(session)?;
                let calculation = fields.calculation(source.kind)?;
                if let Some(index) = *existing {
                    let configuration = &mut self.configurations[index];
                    let number = configuration.next_version;
                    configuration.add_version(calculation);
                    self.selected = index;
                    return Ok(format!("Versión {number} guardada."));
                }
                let name = self.checked_name(name, None)?;
                self.selected = self.configurations.len();
                self.configurations
                    .push(Configuration::new(name, *source, calculation));
                Ok("Configuración guardada · versión 1.".into())
            }
            Editor::Rename(index, name) => {
                let name = self.checked_name(name, Some(*index))?;
                self.configurations[*index].name = name;
                Ok("Nombre actualizado.".into())
            }
        }
    }

    fn checked_name(&self, name: &str, except: Option<usize>) -> ReadResult<String> {
        let name = name.trim();
        if name.is_empty() {
            return Err("Escribe un nombre para la configuración.".into());
        }
        let key = name.to_lowercase();
        if self
            .configurations
            .iter()
            .enumerate()
            .any(|(index, other)| Some(index) != except && other.name.to_lowercase() == key)
        {
            return Err("Ya existe una configuración con ese nombre.".into());
        }
        Ok(name.into())
    }

    fn show_comparison(&mut self, ui: &mut Ui, session: &Session, source: Source) {
        ui.add_space(8.0);
        ui.strong("Resultados en la misma fila");
        ui.horizontal_wrapped(|ui| {
            ui.label("Fila");
            ui.add(
                TextEdit::singleline(&mut self.row_input)
                    .id_salt("derived_row")
                    .hint_text(session.selected().row.to_string())
                    .char_limit(20)
                    .desired_width(72.0),
            );
            if ui
                .add_enabled(
                    !self.row_input.is_empty(),
                    Button::new("Seguir fila activa"),
                )
                .clicked()
            {
                self.row_input.clear();
            }
        });
        quiet(
            ui,
            "Se comparan las versiones de todas las configuraciones de esta fórmula y curva.",
        );
        let reading =
            comparison_row(&self.row_input, session).and_then(|row| source.read(session, row));
        match &reading {
            Ok(sample) => show_reading(ui, session, source, sample),
            Err(error) => {
                ui.colored_label(AMBER, error);
            }
        }
        self.show_versions(ui, session, source, reading.as_ref().ok());
    }

    fn show_versions(
        &mut self,
        ui: &mut Ui,
        session: &Session,
        source: Source,
        sample: Option<&Sample>,
    ) {
        let mut remove = None;
        Grid::new("derived_versions")
            .striped(true)
            .max_col_width(190.0)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                ui.strong("Configuración");
                ui.strong("Parámetros");
                ui.strong("Resultado");
                ui.strong("Acciones");
                ui.end_row();
                for (index, configuration) in self.configurations.iter().enumerate() {
                    if configuration.source != source {
                        continue;
                    }
                    for (position, version) in configuration.versions.iter().enumerate() {
                        let calculation = version.calculation;
                        ui.label(format!("{} · v{}", configuration.name, version.number));
                        ui.label(calculation.label());
                        let copy_row = show_result(ui, sample, calculation);
                        ui.push_id((index, version.number), |ui| {
                            if ui
                                .small_button("Resumen")
                                .on_hover_text("Copia fórmula, parámetros, conteos y extremos de toda la curva.")
                                .clicked()
                            {
                                self.notice = Some(Self::summary_text(session, configuration, version).map(|text| {
                                    ui.ctx().copy_text(text);
                                    format!("Resumen copiado · {} v{}", configuration.name, version.number)
                                }));
                            }
                            if ui
                                .add_enabled(copy_row.is_some(), Button::new("Pasaporte").small())
                                .on_hover_text(
                                    "Copia el pasaporte verificable de esta versión y fila.",
                                )
                                .clicked()
                                && let Some(row) = copy_row
                            {
                                self.notice =
                                    Some(calculation.passport(session, source, row).map(|text| {
                                        ui.ctx().copy_text(text);
                                        format!(
                                            "Pasaporte copiado · {} v{} · fila {}.",
                                            configuration.name,
                                            version.number,
                                            integer(row)
                                        )
                                    }));
                            }
                            if ui
                                .add_enabled(self.export_available, Button::new("CSV").small())
                                .on_hover_text(
                                    "Exporta todas las filas con los parámetros de esta versión.",
                                )
                                .clicked()
                            {
                                self.export_requested = Some(calculation.export(session, source));
                            }
                            if configuration.versions.len() > 1
                                && ui
                                    .add_enabled(
                                        self.editor.is_none(),
                                        Button::new("Quitar versión").small(),
                                    )
                                    .clicked()
                            {
                                remove = Some((index, position, version.number));
                            }
                        });
                        ui.end_row();
                    }
                }
            });
        if let Some((index, position, number)) = remove {
            let configuration = &mut self.configurations[index];
            configuration.versions.remove(position);
            self.notice = Some(Ok(format!(
                "Versión {number} de {} quitada.",
                configuration.name
            )));
        }
    }
}

struct CurveSummary {
    finite: usize,
    no_calculation: usize,
    non_finite: usize,
    outside: usize,
    minimum: f64,
    maximum: f64,
}

impl Default for CurveSummary {
    fn default() -> Self {
        Self {
            finite: 0,
            no_calculation: 0,
            non_finite: 0,
            outside: 0,
            minimum: f64::INFINITY,
            maximum: f64::NEG_INFINITY,
        }
    }
}

impl CurveSummary {
    fn visit(&mut self, calculation: Calculation, value: f64) {
        match calculation.result(value) {
            Ok((result, note)) => {
                self.finite += 1;
                self.minimum = self.minimum.min(result);
                self.maximum = self.maximum.max(result);
                if note.is_some() {
                    self.outside += 1;
                }
            }
            Err(_) if !value.is_finite() => self.non_finite += 1,
            Err(_) => self.no_calculation += 1,
        }
    }

    fn range_text(&self) -> String {
        if self.finite == 0 {
            "sin resultados finitos".into()
        } else {
            format!(
                "{} .. {} v/v",
                decimal(self.minimum, 9),
                decimal(self.maximum, 9)
            )
        }
    }
}

fn sample_summary(sample: &Sample, calculation: Calculation) -> String {
    let evidence = &sample.evidence;
    let result = calculation.result(sample.value).map_or_else(
        |error| error,
        |(value, _)| format!("{} v/v", decimal(value, 9)),
    );
    format!(
        "fila {} · entrada {} · resultado {} · bytes {} en {}",
        sample.row,
        decimal(sample.value, 9),
        result,
        hex_bytes(&evidence.value_bytes),
        physical_location(evidence.value_offset, &evidence.value_parts),
    )
}

struct ImportedConfiguration {
    name: String,
    source: Source,
    versions: Vec<Version>,
}

struct ImportRow {
    name: String,
    source: Source,
    version: Version,
}

struct SourceIdentity<'a> {
    kind: Kind,
    group: &'a str,
    logical: usize,
    group_origin: u32,
    group_copy: u8,
    channel: &'a str,
    channel_origin: u32,
    channel_copy: u8,
}

fn write_configuration(
    writer: &mut csv::Writer<Vec<u8>>,
    catalog: &Catalog,
    configuration: &Configuration,
) -> ReadResult<()> {
    for version in &configuration.versions {
        write_version(writer, catalog, configuration, version)?;
    }
    Ok(())
}

fn write_version(
    writer: &mut csv::Writer<Vec<u8>>,
    catalog: &Catalog,
    configuration: &Configuration,
    version: &Version,
) -> ReadResult<()> {
    let source = configuration.source;
    let frame = &catalog.frames[source.location.frame];
    let curve = &frame.channels[source.location.channel];
    let (first, second, clip) = parameter_text(version.calculation);
    writer
        .write_record([
            CONFIG_SCHEMA,
            catalog.sha256.as_str(),
            frame.name.as_str(),
            &frame.logical_file.to_string(),
            &frame.origin.to_string(),
            &frame.copy.to_string(),
            curve.name.as_str(),
            &curve.origin.to_string(),
            &curve.copy.to_string(),
            source.kind.key(),
            configuration.name.as_str(),
            &version.number.to_string(),
            &first,
            &second,
            &clip,
        ])
        .map_err(config_error)?;
    Ok(())
}

fn parameter_text(calculation: Calculation) -> (String, String, String) {
    match calculation {
        Calculation::Vsh(parameters) => (
            parameters.gr_min.to_string(),
            parameters.gr_max.to_string(),
            parameters.clip_to_unit.to_string(),
        ),
        Calculation::Density(parameters) => (
            parameters.matrix.to_string(),
            parameters.fluid.to_string(),
            String::new(),
        ),
    }
}

fn parse_import(session: &Session, text: &str) -> ReadResult<Vec<ImportedConfiguration>> {
    let mut reader = csv::Reader::from_reader(text.as_bytes());
    let headers = reader.headers().map_err(config_error)?.clone();
    if !headers.iter().eq(CONFIG_COLUMNS) {
        return Err("Las columnas no corresponden a configuraciones del visor.".into());
    }
    let mut imported = Vec::new();
    for row in reader.records() {
        let row = row.map_err(config_error)?;
        add_imported(&mut imported, parse_import_row(session, &row)?)?;
    }
    if imported.is_empty() {
        return Err("El texto no contiene configuraciones.".into());
    }
    Ok(imported)
}

fn parse_import_row(session: &Session, row: &csv::StringRecord) -> ReadResult<ImportRow> {
    let field = |index: usize| {
        row.get(index)
            .ok_or_else(|| "Falta una columna en una configuración.".to_owned())
    };
    if field(0)? != CONFIG_SCHEMA {
        return Err("El esquema de las configuraciones no es compatible.".into());
    }
    if field(1)? != session.catalog().sha256 {
        return Err("Las configuraciones pertenecen a otro DLIS.".into());
    }
    let kind = Kind::from_key(field(9)?)?;
    let name = field(10)?.trim();
    if name.is_empty() || name.chars().count() > 64 {
        return Err("Cada configuración necesita un nombre de 1 a 64 caracteres.".into());
    }
    let version = field(11)?
        .parse::<usize>()
        .ok()
        .filter(|version| *version >= 1)
        .ok_or("El número de versión debe ser un entero positivo.")?;
    let source = parse_import_source(session.catalog(), row, kind)?;
    let calculation = parse_import_calculation(row, kind)?;
    Ok(ImportRow {
        name: name.into(),
        source,
        version: Version {
            number: version,
            calculation,
        },
    })
}

fn parse_import_source(
    catalog: &Catalog,
    row: &csv::StringRecord,
    kind: Kind,
) -> ReadResult<Source> {
    let field = |index: usize| {
        row.get(index)
            .ok_or_else(|| "Falta una columna en una configuración.".to_owned())
    };
    let logical = field(3)?
        .parse()
        .map_err(|_| "El archivo lógico no es un número.".to_owned())?;
    let group_origin = field(4)?
        .parse()
        .map_err(|_| "El origen del grupo no es un número.".to_owned())?;
    let group_copy = field(5)?
        .parse()
        .map_err(|_| "La copia del grupo no es un número.".to_owned())?;
    let channel_origin = field(7)?
        .parse()
        .map_err(|_| "El origen de la curva no es un número.".to_owned())?;
    let channel_copy = field(8)?
        .parse()
        .map_err(|_| "La copia de la curva no es un número.".to_owned())?;
    find_source(
        catalog,
        SourceIdentity {
            kind,
            group: field(2)?,
            logical,
            group_origin,
            group_copy,
            channel: field(6)?,
            channel_origin,
            channel_copy,
        },
    )
}

fn parse_import_calculation(row: &csv::StringRecord, kind: Kind) -> ReadResult<Calculation> {
    let field = |index: usize| {
        row.get(index)
            .ok_or_else(|| "Falta una columna en una configuración.".to_owned())
    };
    ParameterFields {
        first: field(12)?.to_owned(),
        second: field(13)?.to_owned(),
        clip: field(14)?.parse::<bool>().unwrap_or(false),
    }
    .calculation(kind)
}

fn add_imported(imported: &mut Vec<ImportedConfiguration>, row: ImportRow) -> ReadResult<()> {
    let position = imported
        .iter()
        .position(|configuration| configuration.name.eq_ignore_ascii_case(&row.name));
    match position {
        Some(index) => {
            let configuration = &mut imported[index];
            if configuration.source != row.source {
                return Err(format!(
                    "La configuración «{}» mezcla grupos o curvas distintas.",
                    row.name
                ));
            }
            if configuration
                .versions
                .iter()
                .any(|existing| existing.number == row.version.number)
            {
                return Err(format!(
                    "La versión {} de «{}» está repetida.",
                    row.version.number, row.name
                ));
            }
            configuration.versions.push(row.version);
        }
        None => imported.push(ImportedConfiguration {
            name: row.name,
            source: row.source,
            versions: vec![row.version],
        }),
    }
    Ok(())
}

fn find_source(catalog: &Catalog, identity: SourceIdentity<'_>) -> ReadResult<Source> {
    let (frame_id, frame) = find_frame(catalog, &identity)?;
    let channel_id = find_channel(frame, &identity)?;
    validate_source_kind(identity.kind, frame, channel_id)?;
    Ok(Source {
        kind: identity.kind,
        location: CurveLocation {
            frame: frame_id,
            channel: channel_id,
        },
    })
}

fn find_frame<'a>(
    catalog: &'a Catalog,
    identity: &SourceIdentity<'_>,
) -> ReadResult<(usize, &'a visor_dlis::model::FrameInfo)> {
    let mut frames = catalog.frames.iter().enumerate().filter(|(_, frame)| {
        frame.name == identity.group
            && frame.logical_file == identity.logical
            && frame.origin == identity.group_origin
            && frame.copy == identity.group_copy
    });
    let (frame_id, frame) = frames.next().ok_or_else(|| {
        format!(
            "No encontré el grupo «{}» con esa identidad.",
            identity.group
        )
    })?;
    if frames.next().is_some() {
        return Err(format!(
            "El grupo «{}» no es único en el DLIS.",
            identity.group
        ));
    }
    Ok((frame_id, frame))
}

fn find_channel(
    frame: &visor_dlis::model::FrameInfo,
    identity: &SourceIdentity<'_>,
) -> ReadResult<usize> {
    let mut channels = frame.channels.iter().enumerate().filter(|(_, channel)| {
        channel.name == identity.channel
            && channel.origin == identity.channel_origin
            && channel.copy == identity.channel_copy
    });
    let (channel_id, _) = channels
        .next()
        .ok_or_else(|| format!("No encontré la curva «{}» en el grupo.", identity.channel))?;
    if channels.next().is_some() {
        return Err(format!(
            "La curva «{}» no es única en el grupo.",
            identity.channel
        ));
    }
    Ok(channel_id)
}

fn validate_source_kind(
    kind: Kind,
    frame: &visor_dlis::model::FrameInfo,
    channel: usize,
) -> ReadResult<()> {
    let valid = match kind {
        Kind::Vsh => frame.is_gamma_ray_for_vsh(channel),
        Kind::Density => frame
            .density_neutron_pair()
            .is_some_and(|pair| pair.density == channel),
    };
    if valid {
        Ok(())
    } else {
        Err(format!(
            "La curva «{}» no sirve como entrada {}.",
            frame.channels[channel].name,
            kind.label()
        ))
    }
}

fn config_error(error: impl std::fmt::Display) -> String {
    format!("Configuraciones: {error}")
}

fn name_field(ui: &mut Ui, name: &mut String) {
    ui.horizontal_wrapped(|ui| {
        ui.label("Nombre");
        ui.add(
            TextEdit::singleline(name)
                .id_salt("derived_name")
                .char_limit(64),
        );
    });
}

fn comparison_row(input: &str, session: &Session) -> ReadResult<usize> {
    if input.trim().is_empty() {
        return Ok(session.selected().row);
    }
    let count = session.frame().row_count;
    input
        .trim()
        .parse::<usize>()
        .ok()
        .filter(|row| (1..=count).contains(row))
        .ok_or_else(|| {
            format!(
                "Escribe una fila entre 1 y {}, sin separadores.",
                integer(count)
            )
        })
}

fn show_reading(ui: &mut Ui, session: &Session, source: Source, sample: &Sample) {
    let frame = session.frame();
    let curve = &frame.channels[source.location.channel];
    ui.label(format!(
        "Fila {} · {} {}{} · {} leído: {}{}",
        integer(sample.row),
        frame.axis.label(),
        decimal(sample.depth, 6),
        unit_suffix(frame.depth.unit.as_deref()),
        curve.name,
        decimal(sample.value, 6),
        unit_suffix(curve.unit.as_deref()),
    ));
    if session.possible_gap_on(source.location.channel, sample.value) {
        ui.colored_label(AMBER, "Posible hueco: el cálculo usa el valor guardado.");
    }
}

fn show_result(ui: &mut Ui, sample: Option<&Sample>, calculation: Calculation) -> Option<usize> {
    let Some(sample) = sample else {
        ui.label("—");
        return None;
    };
    match calculation.result(sample.value) {
        Ok((value, note)) => {
            ui.vertical(|ui| {
                ui.monospace(format!("{} v/v", decimal(value, 6)))
                    .on_hover_text(value.to_string());
                if let Some(note) = note {
                    ui.colored_label(AMBER, note);
                }
            });
            Some(sample.row)
        }
        Err(error) => {
            ui.colored_label(AMBER, error);
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ops::Range;

    use visor_dlis::model::{AxisKind, ChannelInfo, Checksums, Evidence, FrameInfo, OpenLog};

    use super::*;

    #[test]
    fn las_versiones_recalculan_con_una_misma_fila_y_conservan_su_numero() {
        let mut session = session("a");
        let mut derived = DerivedCurves::default();
        derived.stage_vsh(&session, VshParameters::new(20.0, 120.0, false).unwrap());
        let Editor::Save { source, fields, .. } = derived.editor.take().unwrap() else {
            panic!("se esperaba un borrador Vsh");
        };
        derived
            .save_editor(
                &session,
                &Editor::Save {
                    source,
                    fields,
                    name: " Base ".into(),
                    existing: None,
                },
            )
            .unwrap();
        let edited = ParameterFields {
            first: "20,0".into(),
            second: "220".into(),
            clip: true,
        };
        derived
            .save_editor(
                &session,
                &Editor::Save {
                    source,
                    fields: edited,
                    name: String::new(),
                    existing: Some(0),
                },
            )
            .unwrap();
        assert!(derived.checked_name("base", None).is_err());
        derived
            .save_editor(&session, &Editor::Rename(0, "Arcilla".into()))
            .unwrap();

        // La fila 1 del inspector vale 40; la fila 2 que se compara vale 170.
        assert_eq!(session.selected().row, 1);
        let row = comparison_row("2", &session).unwrap();
        let reading = source.read(&session, row).unwrap();
        let configuration = &mut derived.configurations[0];
        let values: Vec<_> = configuration
            .versions
            .iter()
            .map(|version| version.calculation.result(reading.value).unwrap().0)
            .collect();
        assert_eq!(values, [1.5, 0.75]);
        assert_eq!(configuration.name, "Arcilla");
        let removed = configuration.versions.remove(1);
        configuration.add_version(removed.calculation);
        assert_eq!(configuration.versions[1].number, 3);
        assert_eq!(session.selected().row, 1);
        assert!(comparison_row("0", &session).is_err());
        assert!(comparison_row("3", &session).is_err());
        session.show(0, 0, 2).unwrap();
        assert_eq!(comparison_row("", &session).unwrap(), 2);
    }

    #[test]
    fn las_configuraciones_sobreviven_a_una_copia_de_texto_y_rechazan_otro_dlis() {
        let current = session("a");
        let mut derived = DerivedCurves::default();
        derived.bind(&current);
        let vsh_source = Kind::Vsh.source(&current).unwrap();
        let mut vsh = Configuration::new(
            "Base".into(),
            vsh_source,
            Calculation::Vsh(VshParameters::new(20.0, 120.0, false).unwrap()),
        );
        vsh.add_version(Calculation::Vsh(
            VshParameters::new(20.0, 120.0, true).unwrap(),
        ));
        derived.configurations.push(vsh);
        let density_source = Kind::Density.source(&current).unwrap();
        derived.configurations.push(Configuration::new(
            "Caliza".into(),
            density_source,
            Calculation::Density(DensityPorosityParameters::new(2.71, 1.0).unwrap()),
        ));

        let text = derived.configuration_text(&current).unwrap();
        assert!(text.starts_with("esquema,sha256_dlis"));
        assert!(text.contains(CONFIG_SCHEMA));
        assert_eq!(text.lines().count(), 4);

        let mut restored = DerivedCurves::default();
        assert_eq!(
            restored.load_configurations(&current, &text).unwrap(),
            "2 configuraciones cargadas."
        );
        assert_eq!(restored.configurations.len(), 2);
        assert_eq!(restored.selected, 1);
        let vsh = &restored.configurations[0];
        assert_eq!(vsh.versions.len(), 2);
        assert_eq!(vsh.next_version, 3);
        let Calculation::Vsh(parameters) = vsh.versions[1].calculation else {
            panic!("se esperaba Vsh");
        };
        assert!(parameters.clip_to_unit);
        assert_eq!(parameters.gr_min.to_bits(), 20.0f64.to_bits());
        assert_eq!(parameters.gr_max.to_bits(), 120.0f64.to_bits());

        let before = restored.configurations.len();
        assert!(restored.load_configurations(&current, &text).is_err());
        assert_eq!(restored.configurations.len(), before);

        let mut other = DerivedCurves::default();
        let other_session = session("b");
        assert!(
            other
                .load_configurations(&other_session, &text)
                .unwrap_err()
                .contains("otro DLIS")
        );
        assert!(other.configurations.is_empty());

        let altered_kind = text.replace(",vsh,", ",otro,");
        assert!(
            other
                .load_configurations(&current, &altered_kind)
                .unwrap_err()
                .contains("no se reconoce")
        );
        let altered_parameter = text.replace(",Base,1,20,", ",Base,1,nan,");
        assert!(
            other
                .load_configurations(&current, &altered_parameter)
                .is_err()
        );
        assert!(other.configurations.is_empty());
    }

    #[test]
    fn el_resumen_conserva_formula_parametros_conteos_y_extremos() {
        let current = session("a");
        let source = Kind::Vsh.source(&current).unwrap();
        let configuration = Configuration::new(
            "Base".into(),
            source,
            Calculation::Vsh(VshParameters::new(20.0, 120.0, false).unwrap()),
        );
        let version = &configuration.versions[0];
        let text = DerivedCurves::summary_text(&current, &configuration, version).unwrap();
        assert!(text.contains("Fórmula: vsh_gr v1"));
        assert!(text.contains("GRmin 20"));
        assert!(text.contains("Filas del grupo: 2"));
        assert!(text.contains("Resultados finitos: 2"));
        assert!(text.contains("Fuera de 0–1 v/v (o sin recorte): 1"));
        assert!(text.contains("Rango de resultados: 0,2 .. 1,5 v/v"));
        assert!(text.contains("Primera fila: fila 1"));
        assert!(text.contains("bytes 42 20 00 00 en 0xD"));
        assert!(text.contains("el CSV completo es la evidencia por fila"));
    }

    #[test]
    fn rechaza_otro_grupo_y_otra_curva_gr_aunque_ambos_sean_compatibles() {
        let mut session = session("a");
        let source = Kind::Vsh.source(&session).unwrap();
        let calculation = Calculation::Vsh(VshParameters::new(20.0, 120.0, false).unwrap());
        let passport = calculation.passport(&session, source, 2).unwrap();
        assert_eq!(session.verify_vsh(&passport).unwrap().sample.row, 2);
        assert!(calculation.export(&session, source).is_ok());
        session.show(0, 1, 2).unwrap();
        assert!(Kind::Vsh.source(&session).is_ok());
        assert!(source.read(&session, 2).is_err());
        assert!(calculation.passport(&session, source, 2).is_err());
        assert!(calculation.export(&session, source).is_err());
        session.show(1, 0, 2).unwrap();
        assert!(source.read(&session, 2).is_err());
    }

    #[test]
    fn phi_d_prepara_la_fila_del_cruce_y_el_cambio_de_dlis_limpia_el_gestor() {
        let original = session("a");
        let mut derived = DerivedCurves::default();
        let parameters = DensityPorosityParameters::new(3.0, 1.0).unwrap();
        derived.stage_density(&original, 2, parameters);
        assert_eq!(derived.row_input, "2");
        let Editor::Save { source, fields, .. } = derived.editor.take().unwrap() else {
            panic!("se esperaba un borrador φD");
        };
        let calculation = fields.calculation(Kind::Density).unwrap();
        assert!(
            calculation
                .result(source.read(&original, 1).unwrap().value)
                .is_err()
        );
        assert_eq!(
            calculation
                .result(source.read(&original, 2).unwrap().value)
                .unwrap()
                .0,
            0.25
        );
        assert_eq!(original.channel().name, "GR");
        derived
            .save_editor(
                &original,
                &Editor::Save {
                    source,
                    fields,
                    name: "Matriz".into(),
                    existing: None,
                },
            )
            .unwrap();
        assert_eq!(derived.configurations.len(), 1);
        derived.bind(&session("b"));
        assert!(derived.configurations.is_empty());
        assert!(derived.row_input.is_empty());
    }

    struct TestLog(Catalog);

    impl OpenLog for TestLog {
        fn catalog(&self) -> &Catalog {
            &self.0
        }

        fn read_samples(
            &self,
            frame: usize,
            channel: usize,
            rows: Range<usize>,
        ) -> ReadResult<Vec<Sample>> {
            let readings = [[40.0f32, 170.0], [50.0, 120.0], [-1.0, 2.5], [0.2, 0.3]];
            Ok(rows
                .map(|index| {
                    let value = readings[channel][index];
                    let depth = 1000.0 + index as f32;
                    let base = 100 * frame + 25 * index;
                    Sample {
                        row: index + 1,
                        frame_number: index as u32 + 7,
                        depth: f64::from(depth),
                        value: f64::from(value),
                        evidence: Evidence {
                            visible_record_offset: base,
                            segment_offset: base + 4,
                            frame_number_offset: base + 8,
                            depth_offset: base + 9,
                            depth_bytes: depth.to_be_bytes().to_vec(),
                            depth_parts: Vec::new(),
                            value_offset: base + 13 + 4 * channel,
                            value_bytes: value.to_be_bytes().to_vec(),
                            value_parts: Vec::new(),
                        },
                    }
                })
                .collect())
        }
    }

    fn session(fingerprint: &str) -> Session {
        let channel = |name: &str, unit: &str| ChannelInfo {
            name: name.into(),
            description: None,
            unit: Some(unit.into()),
            origin: 0,
            copy: 1,
            representation: "FSINGL",
            representation_code: 2,
            code_offset: 0,
            unit_offset: None,
            source: None,
            position_in_row: 0,
            dimension: vec![1],
            scalar: true,
        };
        let frames = (1..=2)
            .map(|logical_file| FrameInfo {
                logical_file,
                name: format!("GRUPO-{logical_file}"),
                label: format!("Grupo {logical_file}"),
                origin: 0,
                copy: 1,
                depth: channel("DEPTH", "m"),
                axis: AxisKind::MeasuredDepth,
                min_depth: 1000.0,
                max_depth: 1001.0,
                row_count: 2,
                channels: vec![
                    channel("GR", "gAPI"),
                    channel("HSGR", "gAPI"),
                    channel("RHOB", "g/cm3"),
                    channel("NPHI", "v/v"),
                ],
                vector_channels: vec![],
                unplotted_channels: 0,
            })
            .collect();
        Session::new(Box::new(TestLog(Catalog {
            name: "sintetico.dlis".into(),
            sha256: fingerprint.repeat(64),
            bytes: 200,
            logical_files: 2,
            channel_count: 8,
            checksums: Checksums::default(),
            frames,
            skipped_frames: Vec::new(),
            skipped_private_records: 0,
        })))
        .unwrap()
    }
}
