//! Estado de una sesión abierta: grupo y curvas activas, ventana visible de
//! muestras, fichas, pasaportes y exportaciones. No modifica el archivo.
use std::ops::Range;
use std::sync::Arc;

use crate::audit::{AuditEntry, AuditLog};
use crate::comparison::{self, CurveLocation, ExactMatches};
use crate::export::{CurveExport, VshExport};
use crate::format::{
    CARD_TITLE, TEXT_SCHEMA_VERSION, card_identity, card_representation, decimal, hex_bytes,
    offset, physical_location, plain_number, unit_suffix,
};
use crate::model::{
    Catalog, ChannelInfo, FrameInfo, NeutronUnit, OpenLog, PotassiumUnit, ReadResult, Sample,
    read_range,
};
use crate::petrophysics::{
    DensityPorosityParameters, FLUID_LABEL, FORMULA, GR_MAX_LABEL, GR_MIN_LABEL, MATRIX_LABEL,
    PASSPORT_TITLE, PERCENT_LABEL, RESULT_LABEL, VSH_CLIP_LABEL, VSH_FORMULA, VSH_OBSERVATION_NOTE,
    VSH_PARAMETERS_NOTE, VSH_PASSPORT_TITLE, VSH_PERCENT_LABEL, VSH_RESULT_LABEL, VshParameters,
};
use crate::qc::CurveQc;
use crate::row::RowLayout;
use crate::verification::{
    self, VerifiedCard, VerifiedDensityPorosity, VerifiedRecord, VerifiedVsh,
};

const WINDOW_ROWS: usize = 33;
const DEMO_SHA256: &str = "0719146139a88d770e93836595fbab77c25086008abfc87588782853b0cffbf6";
const STUDY_FRAME: &str = "[0,1,COMCEN.008/BOREHOLE-DEPTH/1/.15240/M]";
const COLAB_FRAME: &str = "[0,1,COMCEN.001/BOREHOLE-DEPTH/1/.005000030517578/M]";
const POSSIBLE_GAP_VALUE: f64 = -999.25;
pub const REA_EVIDENCE: &str =
    "ev_6715dd110c05244cd31da71a538c21fc7df5acf2236beb5a1466c2c33d972b84";

#[derive(Clone, Copy, Default, Debug, Eq, PartialEq)]
pub struct VshFrameSummary {
    pub total_rows: usize,
    pub non_finite: usize,
    pub below_zero: usize,
    pub above_one: usize,
}

#[derive(Clone, Copy)]
pub struct CaseStudy {
    pub frame: usize,
    pub channel: usize,
    pub row: usize,
}

impl CaseStudy {
    pub(crate) fn gap_value_for(catalog: &Catalog, location: CurveLocation) -> Option<f64> {
        Self::find(catalog)
            .is_some_and(|case| (case.frame, case.channel) == (location.frame, location.channel))
            .then_some(POSSIBLE_GAP_VALUE)
    }

    fn find(catalog: &Catalog) -> Option<Self> {
        if catalog.sha256 != DEMO_SHA256 {
            return None;
        }
        let (frame, spec) = catalog.frames.iter().enumerate().find(|(_, spec)| {
            spec.logical_file == 7 && spec.name == STUDY_FRAME && spec.origin == 0 && spec.copy == 1
        })?;
        let channel = spec
            .channels
            .iter()
            .position(|channel| channel.name == "GR")?;
        Some(Self {
            frame,
            channel,
            row: 326,
        })
    }
}

pub struct TrackWindow {
    pub channel: usize,
    pub samples: Vec<Sample>,
}

pub struct Session {
    log: Arc<dyn OpenLog>,
    case_study: Option<CaseStudy>,
    audit: AuditLog,
    frame: usize,
    tracks: Vec<TrackWindow>,
    active_track: usize,
    selected_index: usize,
}

impl Session {
    pub fn new(log: Box<dyn OpenLog>) -> ReadResult<Self> {
        let case_study = CaseStudy::find(log.catalog());
        let (frame, channel, row) = case_study.map_or((0, 0, 1), |study| {
            // La fila vecina aparece seleccionada al abrir; el hueco queda a un clic.
            (study.frame, study.channel, study.row - 1)
        });
        let (tracks, selected_index) = read_window(log.as_ref(), frame, &[channel], row)?;
        let audit = AuditLog::default();
        audit.record(
            "abrir",
            format!(
                "{} · {} bytes · SHA-256 {}",
                log.catalog().name,
                log.catalog().bytes,
                log.catalog().sha256
            ),
        );
        if let Some(spec) = log.catalog().frames.get(frame)
            && let Some(curve) = spec.channels.get(channel)
        {
            audit.record(
                "vista",
                format!(
                    "{} / lógico {} · {} · fila {}",
                    spec.label, spec.logical_file, curve.name, row
                ),
            );
        }
        Ok(Self {
            log: Arc::from(log),
            case_study,
            audit,
            frame,
            tracks,
            active_track: 0,
            selected_index,
        })
    }

    pub fn catalog(&self) -> &Catalog {
        self.log.catalog()
    }

    pub fn frame_id(&self) -> usize {
        self.frame
    }

    pub fn channel_id(&self) -> usize {
        self.tracks[self.active_track].channel
    }

    pub fn frame(&self) -> &FrameInfo {
        &self.catalog().frames[self.frame]
    }

    pub fn channel(&self) -> &ChannelInfo {
        &self.frame().channels[self.channel_id()]
    }

    pub fn tracks(&self) -> &[TrackWindow] {
        &self.tracks
    }

    pub fn active_track(&self) -> usize {
        self.active_track
    }

    pub fn selected_index(&self) -> usize {
        self.selected_index
    }

    pub fn samples(&self) -> &[Sample] {
        &self.tracks[self.active_track].samples
    }

    pub fn selected(&self) -> &Sample {
        &self.samples()[self.selected_index]
    }

    pub fn case_study(&self) -> Option<CaseStudy> {
        self.case_study
    }

    pub fn colab_example(&self) -> Option<(usize, [usize; 4])> {
        let catalog = self.catalog();
        if catalog.sha256 != DEMO_SHA256 {
            return None;
        }
        let (frame, spec) = catalog.frames.iter().enumerate().find(|(_, spec)| {
            spec.logical_file == 1
                && spec.name == COLAB_FRAME
                && spec.origin == 0
                && spec.copy == 1
                && spec.depth.name == "INDEX4150"
        })?;
        let [Some(gr), Some(cali), Some(cal2), Some(devi)] =
            ["GR", "CALI", "CAL2", "DEVI"].map(|name| {
                spec.channels
                    .iter()
                    .position(|channel| channel.name == name)
            })
        else {
            return None;
        };
        Some((frame, [gr, cali, cal2, devi]))
    }

    pub fn density_example(&self) -> Option<(usize, [usize; 2])> {
        let catalog = self.catalog();
        if catalog.sha256 != DEMO_SHA256 {
            return None;
        }
        let (frame, spec) = catalog
            .frames
            .iter()
            .enumerate()
            .find(|(_, spec)| spec.logical_file == 9 && spec.label == "COMCEN.010")?;
        let density = spec.channel_by_name("RHOB")?;
        let neutron = spec.channel_by_name("NPHI")?;
        Some((frame, [density, neutron]))
    }

    pub fn is_study_curve(&self) -> bool {
        self.is_study_channel(self.channel_id())
    }

    pub fn is_study_channel(&self, channel: usize) -> bool {
        self.case_study
            .is_some_and(|study| study.frame == self.frame && study.channel == channel)
    }

    pub fn possible_gap(&self, sample: &Sample) -> bool {
        self.possible_gap_on(self.channel_id(), sample.value)
    }

    pub fn possible_gap_on(&self, channel: usize, value: f64) -> bool {
        value == POSSIBLE_GAP_VALUE && self.is_study_channel(channel)
    }

    pub fn select_visible(&mut self, index: usize) {
        self.select_visible_on(self.active_track, index);
    }

    pub fn select_visible_on(&mut self, track: usize, index: usize) {
        if track < self.tracks.len() && index < self.samples().len() {
            self.active_track = track;
            self.selected_index = index;
        }
    }

    pub fn show(&mut self, frame: usize, channel: usize, row: usize) -> ReadResult<()> {
        self.show_tracks(frame, &[channel], 0, row)
    }

    pub fn show_tracks(
        &mut self,
        frame: usize,
        channels: &[usize],
        active_track: usize,
        row: usize,
    ) -> ReadResult<()> {
        if active_track >= channels.len() {
            return Err(format!(
                "La pista activa {active_track} no existe: hay {} curvas visibles. Elige una pista entre 0 y {}.",
                channels.len(),
                channels.len().saturating_sub(1)
            ));
        }
        let (tracks, selected_index) = read_window(self.log.as_ref(), frame, channels, row)?;
        self.frame = frame;
        self.tracks = tracks;
        self.active_track = active_track;
        self.selected_index = selected_index;
        let frame = self.frame();
        let curve = self.channel();
        self.audit.record(
            "vista",
            format!(
                "{} / lógico {} · {} · fila {}",
                frame.label,
                frame.logical_file,
                curve.name,
                self.selected().row
            ),
        );
        Ok(())
    }

    pub fn go_to(&mut self, track: usize, row: usize) -> ReadResult<()> {
        let channels: Vec<_> = self.tracks.iter().map(|window| window.channel).collect();
        self.show_tracks(self.frame, &channels, track, row)
    }

    /// Lectura auxiliar del grupo activo sin mover la selección.
    pub fn read_samples(&self, channel: usize, rows: Range<usize>) -> ReadResult<Vec<Sample>> {
        read_range(self.log.as_ref(), self.frame, channel, rows)
    }

    /// Lee la evidencia de una fila del grupo activo, sin cambiar la selección.
    pub fn read_sample(&self, channel: usize, row: usize) -> ReadResult<Sample> {
        if !(1..=self.frame().row_count).contains(&row) {
            let frame = self.frame();
            return Err(format!(
                "La fila {row} está fuera del grupo {}: tiene {} filas (1..={}). Usa una fila de ese rango.",
                frame.label, frame.row_count, frame.row_count
            ));
        }
        let [sample] = self
            .read_samples(channel, row - 1..row)?
            .try_into()
            .map_err(|_| "El lector no devolvió una sola muestra.")?;
        Ok(sample)
    }

    /// QC de la curva activa sobre todo el grupo; no corrige ni recorta.
    pub fn curve_qc(&self) -> ReadResult<CurveQc> {
        crate::qc::inspect(self.log.as_ref(), self.frame, self.channel_id())
    }

    /// CSV de auditoría de la sesión, con archivo, hash, acción y hora Unix.
    pub fn audit_csv(&self) -> String {
        self.audit.csv(&self.catalog().name, &self.catalog().sha256)
    }

    pub fn audit_entries(&self) -> Vec<AuditEntry> {
        self.audit.entries()
    }

    pub fn save_audit(&self, path: &std::path::Path) -> ReadResult<usize> {
        self.audit
            .save_csv(path, &self.catalog().name, &self.catalog().sha256)
    }

    fn audit_verified(&self, action: &'static str, frame: usize, channel: usize, row: usize) {
        let frame = &self.catalog().frames[frame];
        self.audit.record(
            action,
            format!(
                "aceptada · {} / lógico {} · {} · fila {}",
                frame.label, frame.logical_file, frame.channels[channel].name, row
            ),
        );
    }

    fn audit_rejected(&self, action: &'static str, error: &str) {
        self.audit
            .record(action, format!("rechazada · {}", truncate_audit(error)));
    }

    /// Ficha informativa de unidad y conversión para la muestra activa.
    pub fn unit_card(&self, channel: usize, sample: &Sample) -> String {
        let frame = self.frame();
        let curve = &frame.channels[channel];
        let evidence = &sample.evidence;
        let unit = curve.unit.as_deref().unwrap_or("sin declarar");
        let mut conversion = "Sin conversión aplicada; se conserva la unidad declarada.";
        let mut factor = "×1";
        let mut result = format!(
            "{}{}",
            decimal(sample.value, 9),
            unit_suffix(curve.unit.as_deref())
        );
        if curve.name.eq_ignore_ascii_case("HFK")
            && let Some(kind) = PotassiumUnit::from_declared(curve.unit.as_deref())
            && sample.value.is_finite()
        {
            match kind {
                PotassiumUnit::Fraction => {
                    conversion = "K (%) = HFK × 100; el DLIS guarda la fracción.";
                    factor = "×100";
                    result = format!("{} %", decimal(kind.to_percent(sample.value), 9));
                }
                PotassiumUnit::Percent => {
                    conversion = "HFK ya está en %; no se aplica factor.";
                }
            }
        } else if curve.name.eq_ignore_ascii_case("NPHI")
            && let Some(kind) = NeutronUnit::from_declared(curve.unit.as_deref())
            && sample.value.is_finite()
        {
            match kind {
                NeutronUnit::Fraction => {
                    conversion = "NPHI (%) = NPHI × 100; el DLIS guarda la fracción.";
                    factor = "×100";
                    result = format!("{} %", decimal(kind.to_percent(sample.value), 9));
                }
                NeutronUnit::Percent => {
                    conversion = "NPHI ya está en %; no se aplica factor.";
                }
            }
        }
        format!(
            "\
Ficha de unidad · Visor DLIS
Versión: 1
Archivo: {}
SHA-256: {}
Grupo: {} / lógico {} (origen {}, copia {})
Curva: {} (origen {}, copia {})
Fila: {} de {}
Valor guardado: {}{}
Unidad declarada: {}
Representación: {}
Conversión: {}
Factor: {}
Resultado mostrado: {}
Bytes: {} en {}
Nota: ficha informativa de sesión; no sustituye el pasaporte verificable ni certifica la unidad.",
            self.catalog().name,
            self.catalog().sha256,
            frame.label,
            frame.logical_file,
            frame.origin,
            frame.copy,
            curve.name,
            curve.origin,
            curve.copy,
            sample.row,
            frame.row_count,
            decimal(sample.value, 9),
            unit_suffix(curve.unit.as_deref()),
            unit,
            curve.representation,
            conversion,
            factor,
            result,
            hex_bytes(&evidence.value_bytes),
            physical_location(evidence.value_offset, &evidence.value_parts),
        )
    }

    /// Recorre una curva del grupo activo para construir el perfil sin copiar su evidencia.
    pub fn visit_values(
        &self,
        channel: usize,
        rows: Range<usize>,
        mut visit: impl FnMut(usize, f64, f64),
    ) -> ReadResult<()> {
        self.log.visit_values(self.frame, channel, rows, &mut visit)
    }

    pub fn row_layout(&self) -> ReadResult<Option<RowLayout<'_>>> {
        self.row_layout_for(self.channel(), self.selected())
    }

    fn row_layout_for<'a>(
        &'a self,
        curve: &'a ChannelInfo,
        sample: &Sample,
    ) -> ReadResult<Option<RowLayout<'a>>> {
        if self.frame().unplotted_channels != 0 {
            return Ok(None);
        }
        let Some(bytes) = self.log.row_bytes(self.frame_id(), sample.row - 1)? else {
            return Ok(None);
        };
        Ok(Some(RowLayout::from_bytes(
            bytes,
            self.frame(),
            curve,
            sample,
        )?))
    }

    pub fn verify_card(&self, text: &str) -> ReadResult<VerifiedCard> {
        let result = verification::verify_card(self.log.as_ref(), text);
        match &result {
            Ok(card) => {
                self.audit_verified("verificar ficha", card.frame, card.channel, card.sample.row)
            }
            Err(error) => self.audit_rejected("verificar ficha", error),
        }
        result
    }

    pub fn verify_density_porosity(&self, text: &str) -> ReadResult<VerifiedDensityPorosity> {
        let result = verification::verify_density_porosity(self.log.as_ref(), text);
        match &result {
            Ok(card) => {
                self.audit_verified("verificar φD", card.frame, card.channel, card.sample.row)
            }
            Err(error) => self.audit_rejected("verificar φD", error),
        }
        result
    }

    pub fn verify_vsh(&self, text: &str) -> ReadResult<VerifiedVsh> {
        let result = verification::verify_vsh(self.log.as_ref(), text);
        match &result {
            Ok(card) => {
                self.audit_verified("verificar Vsh", card.frame, card.channel, card.sample.row)
            }
            Err(error) => self.audit_rejected("verificar Vsh", error),
        }
        result
    }

    pub fn verify_record(&self, text: &str) -> ReadResult<VerifiedRecord> {
        let result = verification::verify_record(self.log.as_ref(), text);
        match &result {
            Ok(VerifiedRecord::Card(card)) => {
                self.audit_verified("verificar ficha", card.frame, card.channel, card.sample.row)
            }
            Ok(VerifiedRecord::DensityPorosity(card)) => {
                self.audit_verified("verificar φD", card.frame, card.channel, card.sample.row)
            }
            Ok(VerifiedRecord::Vsh(card)) => {
                self.audit_verified("verificar Vsh", card.frame, card.channel, card.sample.row)
            }
            Err(error) => self.audit_rejected("verificar registro", error),
        }
        result
    }

    pub fn exact_matches(&self) -> ReadResult<ExactMatches> {
        let curve = CurveLocation {
            frame: self.frame,
            channel: self.channel_id(),
        };
        comparison::find_matches(self.log.as_ref(), curve, self.selected().row)
    }

    pub fn evidence_card(&self, show_raw: bool) -> String {
        self.sample_card(self.channel_id(), self.selected(), show_raw)
    }

    /// Genera la misma ficha del inspector para una lectura del grupo activo.
    pub fn evidence_card_at(&self, channel: usize, row: usize) -> ReadResult<String> {
        let sample = self.read_sample(channel, row)?;
        Ok(self.sample_card(channel, &sample, false))
    }

    /// Pasaporte verificable de φD: fórmula, parámetros, lectura original y resultado.
    pub fn density_porosity_card_at(
        &self,
        row: usize,
        parameters: DensityPorosityParameters,
    ) -> ReadResult<String> {
        let frame = self.frame();
        let pair = frame.density_neutron_pair().ok_or(
            "El pasaporte φD requiere RHOB en g/cm³ y NPHI con unidad de porosidad en el grupo activo.",
        )?;
        let sample = self.read_sample(pair.density, row)?;
        let result = parameters.density_porosity(sample.value);
        if !result.is_finite() {
            return Err("La lectura de RHOB no permite calcular φD.".into());
        }
        let header = self.passport_header(PASSPORT_TITLE, pair.density, &sample, FORMULA);
        Ok(format!(
            "{header}\n\
             {matrix_label}: {matrix}\n\
             {fluid_label}: {fluid}\n\
             {result_label}: {result}\n\
             {percent_label}: {percent}\n\
             Parámetros: elección del usuario; el DLIS no declara ρma ni ρf.\n\
             Observación local: φD depende de los parámetros elegidos; no identifica litología ni prueba gas.",
            matrix_label = MATRIX_LABEL,
            matrix = parameters.matrix,
            fluid_label = FLUID_LABEL,
            fluid = parameters.fluid,
            result_label = RESULT_LABEL,
            result = result,
            percent_label = PERCENT_LABEL,
            percent = result * 100.0,
        ))
    }

    /// Pasaporte verificable de Vsh lineal: fórmula, GRmin/GRmax, recorte, lectura y resultado.
    pub fn vsh_card_at(
        &self,
        channel: usize,
        row: usize,
        parameters: VshParameters,
    ) -> ReadResult<String> {
        if !self.frame().is_gamma_ray_for_vsh(channel) {
            return Err(
                "El pasaporte Vsh requiere una curva GR compatible con unidad gAPI o API.".into(),
            );
        }
        let sample = self.read_sample(channel, row)?;
        if !sample.value.is_finite() {
            return Err("La lectura de GR no es finita; no se calcula Vsh.".into());
        }
        let eval = parameters.evaluate(sample.value);
        if !eval.value.is_finite() {
            return Err("La lectura de GR no permite calcular Vsh.".into());
        }
        let header = self.passport_header(VSH_PASSPORT_TITLE, channel, &sample, VSH_FORMULA);
        Ok(format!(
            "{header}\n\
             {gr_min_label}: {gr_min}\n\
             {gr_max_label}: {gr_max}\n\
             {clip_label}: {clip}\n\
             {result_label}: {result}\n\
             {percent_label}: {percent}\n\
             Parámetros: {params_note}\n\
             Observación local: {obs_note}",
            gr_min_label = GR_MIN_LABEL,
            gr_min = parameters.gr_min,
            gr_max_label = GR_MAX_LABEL,
            gr_max = parameters.gr_max,
            clip_label = VSH_CLIP_LABEL,
            clip = parameters.clip_label(),
            result_label = VSH_RESULT_LABEL,
            result = eval.value,
            percent_label = VSH_PERCENT_LABEL,
            percent = eval.value * 100.0,
            params_note = VSH_PARAMETERS_NOTE,
            obs_note = VSH_OBSERVATION_NOTE,
        ))
    }

    /// Cuenta filas no finitas y fuera de 0–1 v/v en todo el grupo, sin ocultarlas.
    pub fn vsh_summary(
        &self,
        channel: usize,
        parameters: VshParameters,
    ) -> ReadResult<VshFrameSummary> {
        let frame = self.frame();
        if !frame.is_gamma_ray_for_vsh(channel) {
            return Err("La curva seleccionada no declara una unidad GR compatible.".into());
        }
        let mut summary = VshFrameSummary {
            total_rows: frame.row_count,
            ..VshFrameSummary::default()
        };
        self.visit_values(channel, 0..frame.row_count, |_, _, value| {
            if !value.is_finite() {
                summary.non_finite += 1;
                return;
            }
            let raw = parameters.evaluate(value).raw;
            if raw < 0.0 {
                summary.below_zero += 1;
            } else if raw > 1.0 {
                summary.above_one += 1;
            }
        })?;
        Ok(summary)
    }

    /// Fija el lector, la curva activa y los parámetros antes de elegir el destino.
    pub fn vsh_export(&self, parameters: VshParameters) -> ReadResult<VshExport> {
        CurveExport::vsh(
            Arc::clone(&self.log),
            CurveLocation {
                frame: self.frame_id(),
                channel: self.channel_id(),
            },
            parameters,
        )
    }

    pub fn density_export(&self, parameters: DensityPorosityParameters) -> ReadResult<CurveExport> {
        CurveExport::density(Arc::clone(&self.log), self.frame_id(), parameters)
    }

    /// Conserva las lecturas de toda la curva activa con su evidencia física.
    pub fn reading_export(&self) -> CurveExport {
        CurveExport::reading(
            Arc::clone(&self.log),
            CurveLocation {
                frame: self.frame_id(),
                channel: self.channel_id(),
            },
        )
    }

    fn passport_header(
        &self,
        title: &str,
        channel: usize,
        sample: &Sample,
        formula: &str,
    ) -> String {
        let frame = self.frame();
        let curve = &frame.channels[channel];
        let source = &sample.evidence;
        let catalog = self.catalog();
        let checksums = &catalog.checksums;
        let axis_line = format!(
            "{}: {}{} (bytes {} en {})",
            frame.axis.label(),
            sample.depth,
            unit_suffix(frame.depth.unit.as_deref()),
            hex_bytes(&source.depth_bytes),
            physical_location(source.depth_offset, &source.depth_parts),
        );
        let value_line = format!(
            "Valor: {}{} (bytes {} en {})",
            sample.value,
            unit_suffix(curve.unit.as_deref()),
            hex_bytes(&source.value_bytes),
            physical_location(source.value_offset, &source.value_parts),
        );
        let record_line = format!(
            "Registro visible: {} · segmento de datos: {}",
            offset(source.visible_record_offset),
            offset(source.segment_offset),
        );
        format!(
            "{title}\n\
             Versión: {TEXT_SCHEMA_VERSION}\n\
             Archivo: {file}\n\
             SHA-256: {sha256}\n\
             Grupo: {group}\n\
             Archivo lógico: {logical}\n\
             Curva: {curve_id}\n\
             Representación: {representation}\n\
             Fila: {row} de {row_count} · número grabado {frame_number}\n\
             {axis_line}\n\
             {value_line}\n\
             {record_line}\n\
             Sumas de control RP66: {present} presentes; {mismatched} no coinciden\n\
             Fórmula: {formula}",
            file = catalog.name,
            sha256 = catalog.sha256,
            group = frame.name,
            logical = card_identity(frame.logical_file, frame.origin, frame.copy),
            curve_id = card_identity(&curve.name, curve.origin, curve.copy),
            representation = card_representation(curve, source.value_bytes.len()),
            row = sample.row,
            row_count = frame.row_count,
            frame_number = sample.frame_number,
            present = checksums.present,
            mismatched = checksums.mismatched,
        )
    }

    fn sample_card(&self, channel: usize, sample: &Sample, show_raw: bool) -> String {
        let source = &sample.evidence;
        let frame = self.frame();
        let curve = &frame.channels[channel];
        let catalog = self.catalog();
        let rule = if self.possible_gap_on(channel, sample.value) {
            format!(
                "posible hueco en esta huella; la pista {}",
                if show_raw {
                    "dibuja el valor en la escala"
                } else {
                    "omite el valor de la escala"
                }
            )
        } else {
            "sin marca de hueco".to_string()
        };
        let checksums = &catalog.checksums;
        let rea = self
            .case_study
            .map_or("no registrada para esta huella", |_| REA_EVIDENCE);
        let mut card = format!(
            "\
{CARD_TITLE}
Versión: {TEXT_SCHEMA_VERSION}
Archivo: {}
SHA-256: {}
Grupo: {}
Archivo lógico: {}
Curva: {}
Representación: {}
Fila: {} de {} · número grabado {}
{}: {}{} (bytes {} en {})
Valor: {}{} (bytes {} en {})
Regla de vista: {}
Registro visible: {} · segmento de datos: {}
Sumas de control RP66: {} presentes; {} no coinciden
Inspección REA: {}
Observación local: esta ficha no certifica el origen ni la calidad del archivo.",
            catalog.name,
            catalog.sha256,
            frame.name,
            card_identity(frame.logical_file, frame.origin, frame.copy),
            card_identity(&curve.name, curve.origin, curve.copy),
            card_representation(curve, source.value_bytes.len()),
            sample.row,
            frame.row_count,
            sample.frame_number,
            frame.axis.label(),
            plain_number(sample.depth, 6),
            unit_suffix(frame.depth.unit.as_deref()),
            hex_bytes(&source.depth_bytes),
            physical_location(source.depth_offset, &source.depth_parts),
            plain_number(sample.value, 6),
            unit_suffix(curve.unit.as_deref()),
            hex_bytes(&source.value_bytes),
            physical_location(source.value_offset, &source.value_parts),
            rule,
            offset(source.visible_record_offset),
            offset(source.segment_offset),
            checksums.present,
            checksums.mismatched,
            rea,
        );
        match self.row_layout_for(curve, sample) {
            Ok(Some(layout)) => card.push_str(&format!("\n\n{layout}")),
            Ok(None) if frame.unplotted_channels != 0 => card.push_str(
                "\n\nMapa de fila: el grupo contiene canales que no se grafican; se cotejan los bytes de la muestra.",
            ),
            Ok(None) => card.push_str("\n\nMapa de fila: el lector no expone un bloque continuo."),
            Err(error) => card.push_str(&format!("\n\nMapa de fila no disponible: {error}")),
        }
        card
    }
}

fn truncate_audit(error: &str) -> String {
    error.chars().take(300).collect()
}

fn read_window(
    log: &dyn OpenLog,
    frame: usize,
    channels: &[usize],
    row: usize,
) -> ReadResult<(Vec<TrackWindow>, usize)> {
    let spec = log.catalog().frames.get(frame).ok_or_else(|| {
        format!(
            "El grupo {frame} no existe: el catálogo tiene {} grupos. Elige un índice entre 0 y {}.",
            log.catalog().frames.len(),
            log.catalog().frames.len().saturating_sub(1)
        )
    })?;
    let count = WINDOW_ROWS.min(spec.row_count);
    if count == 0 {
        return Err("El grupo no tiene muestras.".into());
    }
    let index = row.clamp(1, spec.row_count) - 1;
    let start = index.saturating_sub(count / 2).min(spec.row_count - count);
    let tracks = channels
        .iter()
        .map(|&channel| {
            spec.channels.get(channel).ok_or_else(|| {
                format!(
                    "La curva {channel} no existe en el grupo {}: tiene {} canales escalares. Elige un índice entre 0 y {}.",
                    spec.label,
                    spec.channels.len(),
                    spec.channels.len().saturating_sub(1)
                )
            })?;
            let samples = read_range(log, frame, channel, start..start + count)?;
            Ok(TrackWindow { channel, samples })
        })
        .collect::<ReadResult<Vec<_>>>()?;
    Ok((tracks, index - start))
}
