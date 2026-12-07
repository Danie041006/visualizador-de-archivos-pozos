//! Tipos compartidos del visor: catálogo, grupos, canales, muestras y evidencia.
//! Es el contrato entre el lector (`dlis.rs`), la sesión y la interfaz; evita
//! que la UI dependa de detalles de RP66.
use std::ops::Range;

pub type ReadResult<T> = Result<T, String>;

#[derive(Clone, Copy, Eq, PartialEq)]
pub struct CurveLocation {
    pub frame: usize,
    pub channel: usize,
}

/// Contrato que conecta la aplicación con un lector que ya abrió el archivo.
pub trait OpenLog: Send + Sync {
    fn catalog(&self) -> &Catalog;

    /// Los identificadores de grupo y curva son posiciones en el catálogo.
    /// El rango usa índices desde cero y excluye su extremo superior.
    /// Para un mismo grupo, las curvas comparten el orden de filas y el eje.
    fn read_samples(
        &self,
        frame: usize,
        channel: usize,
        rows: Range<usize>,
    ) -> ReadResult<Vec<Sample>>;

    /// `row` empieza en cero. `None` indica que el lector no expone el bloque
    /// físico continuo de DLIS desde `FRAMENO` (UVARI) hasta el último valor.
    fn row_bytes(&self, _frame: usize, _row: usize) -> ReadResult<Option<RowBytes<'_>>> {
        Ok(None)
    }

    /// Recorre los valores graficables sin pedir la evidencia de cada punto.
    /// El visitante recibe la fila desde uno, el valor del eje y el de la curva.
    fn visit_values(
        &self,
        frame: usize,
        channel: usize,
        rows: Range<usize>,
        visit: &mut dyn FnMut(usize, f64, f64),
    ) -> ReadResult<()> {
        for start in (rows.start..rows.end).step_by(4096) {
            let end = start + 4096.min(rows.end - start);
            for sample in read_range(self, frame, channel, start..end)? {
                visit(sample.row, sample.depth, sample.value);
            }
        }
        Ok(())
    }

    /// Coteja el contenido almacenado de dos curvas con esquema compatible.
    fn same_stored_samples(
        &self,
        left: CurveLocation,
        right: CurveLocation,
        count: usize,
    ) -> ReadResult<bool> {
        for start in (0..count).step_by(1024) {
            let end = start + 1024.min(count - start);
            let left_rows = read_range(self, left.frame, left.channel, start..end)?;
            let right_rows = read_range(self, right.frame, right.channel, start..end)?;
            if !left_rows.iter().zip(&right_rows).all(|(a, b)| {
                a.evidence.depth_bytes == b.evidence.depth_bytes
                    && a.evidence.value_bytes == b.evidence.value_bytes
            }) {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

pub(crate) fn read_range(
    log: &(impl OpenLog + ?Sized),
    frame: usize,
    channel: usize,
    rows: Range<usize>,
) -> ReadResult<Vec<Sample>> {
    let count = rows.len();
    let samples = log.read_samples(frame, channel, rows)?;
    if samples.len() != count {
        return Err("El lector devolvió un tramo incompleto.".into());
    }
    Ok(samples)
}

pub struct RowBytes<'a> {
    pub frame_number_offset: usize,
    pub frame_number: &'a [u8],
    pub values: &'a [u8],
}

impl RowBytes<'_> {
    pub fn values_offset(&self) -> usize {
        self.frame_number_offset + self.frame_number.len()
    }
}

#[derive(Default)]
pub struct Checksums {
    pub present: usize,
    pub mismatched: usize,
}

pub struct Catalog {
    pub name: String,
    pub sha256: String,
    pub bytes: usize,
    pub logical_files: usize,
    pub channel_count: usize,
    pub checksums: Checksums,
    pub frames: Vec<FrameInfo>,
    /// Grupos con datos que el lector identificó pero no puso en la gráfica.
    pub skipped_frames: Vec<SkippedFrame>,
    /// Registros explícitos privados cifrados, omitidos sin interpretar su cuerpo.
    pub skipped_private_records: usize,
}

pub struct SkippedFrame {
    pub logical_file: usize,
    pub label: String,
    pub reason: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelFamily {
    SpectralGamma,
    Thorium,
    Uranium,
    Potassium,
    GammaRay,
    Density,
    DensityCorrection,
    Neutron,
    Photoelectric,
    Sonic,
    Resistivity,
    Porosity,
    Other,
}

impl ChannelFamily {
    pub fn label(self) -> &'static str {
        match self {
            Self::SpectralGamma => "HNGS",
            Self::Thorium => "Th",
            Self::Uranium => "U",
            Self::Potassium => "K",
            Self::GammaRay => "GR",
            Self::Density => "RHOB",
            Self::DensityCorrection => "DRHO",
            Self::Neutron => "NPHI",
            Self::Photoelectric => "PEF",
            Self::Sonic => "DT",
            Self::Resistivity => "RES",
            Self::Porosity => "PORO",
            Self::Other => "",
        }
    }
}

fn has_token(name: &str, candidates: &[&str]) -> bool {
    name.split(|character: char| !character.is_ascii_alphanumeric())
        .any(|token| {
            candidates
                .iter()
                .any(|candidate| token.eq_ignore_ascii_case(candidate))
        })
}

/// Clasifica por mnemónico y unidad. Un token exacto evita que `ECGR` pase por `GR`
/// o que el metano `MTHA` (ppm) se confunda con torio.
pub fn channel_family(name: &str, unit: Option<&str>) -> ChannelFamily {
    let concentration = unit.is_some_and(|unit| {
        let unit = unit.to_ascii_lowercase();
        unit.contains('%') || unit.contains("ppm") || unit.contains("p.p.m")
    });
    if has_token(
        name,
        &[
            "HSGR", "HCGR", "MSGR", "MCGR", "PSGR", "PCGR", "HTPR", "HTUR", "HUPR",
        ],
    ) {
        return ChannelFamily::SpectralGamma;
    }
    if has_token(name, &["HTHO", "MTHO", "PTHR", "STHO", "THOR", "THORIUM"])
        || (concentration && has_token(name, &["TH"]))
    {
        return ChannelFamily::Thorium;
    }
    if has_token(name, &["HURA", "MURA", "PURA", "SURA", "URAN", "URANIUM"])
        || (concentration && has_token(name, &["U", "UR"]))
    {
        return ChannelFamily::Uranium;
    }
    if has_token(
        name,
        &[
            "HFK",
            "HBHK",
            "MFK",
            "PFK",
            "MBHK",
            "PBHK",
            "SFK",
            "SBHK",
            "POTA",
            "POTASSIUM",
            "K40",
        ],
    ) || (concentration && has_token(name, &["K", "POTA"]))
    {
        return ChannelFamily::Potassium;
    }
    if has_token(name, &["GR", "SGR", "CGR", "HGR", "TGR", "GRD", "GRS"]) {
        return ChannelFamily::GammaRay;
    }
    if has_token(name, &["DRHO", "HDRA", "ZCOR", "DCOR", "DENC"]) {
        return ChannelFamily::DensityCorrection;
    }
    if has_token(name, &["RHOB", "RHOZ", "RHO", "ZDEN", "DEN", "DENS", "BDC"]) {
        return ChannelFamily::Density;
    }
    if has_token(
        name,
        &["NPHI", "CNL", "NPOR", "TNPH", "PHIN", "HNPH", "NEU"],
    ) {
        return ChannelFamily::Neutron;
    }
    if has_token(name, &["PEF", "PEFZ", "U_PE", "PEFL", "PEFS", "LPE"]) {
        return ChannelFamily::Photoelectric;
    }
    if has_token(name, &["DT", "DTC", "DTS", "DTCO", "DTSM", "AC", "ACS"]) {
        return ChannelFamily::Sonic;
    }
    if has_token(
        name,
        &[
            "ILD", "LLD", "ILM", "LLS", "MSFL", "M2R1", "M2R2", "RT", "RILD", "RLLD", "RXO",
            "RDEP", "RMED",
        ],
    ) {
        return ChannelFamily::Resistivity;
    }
    if has_token(
        name,
        &[
            "PHIT", "PHIE", "PHID", "PHIA", "POR", "PORO", "VSH", "SW", "SWT", "SWE", "DPHI", "VCL",
        ],
    ) {
        return ChannelFamily::Porosity;
    }
    ChannelFamily::Other
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AxisKind {
    MeasuredDepth,
    Time,
}

impl AxisKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::MeasuredDepth => "Profundidad",
            Self::Time => "Tiempo",
        }
    }
}

pub struct FrameInfo {
    pub logical_file: usize,
    pub name: String,
    pub label: String,
    pub origin: u32,
    pub copy: u8,
    pub axis: AxisKind,
    pub depth: ChannelInfo,
    pub min_depth: f64,
    pub max_depth: f64,
    pub row_count: usize,
    pub channels: Vec<ChannelInfo>,
    /// Canales vectoriales que ocupan bytes y no se grafican como curvas escalares.
    pub vector_channels: Vec<ChannelInfo>,
    /// Canales que ocupan espacio en la fila pero se excluyen de las pistas.
    pub unplotted_channels: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PotassiumUnit {
    Fraction,
    Percent,
}

impl PotassiumUnit {
    /// Unidades que se pueden llevar al eje K (%) sin inferir su escala.
    pub fn from_declared(unit: Option<&str>) -> Option<Self> {
        let unit = unit_for_matching(unit?);
        if unit == "%" {
            Some(Self::Percent)
        } else if [
            "m3/m3",
            "m³/m³",
            "m^3/m^3",
            r"m\xC2\xB3/m\xC2\xB3",
            r"m\xB3/m\xB3",
        ]
        .iter()
        .any(|fraction| unit.eq_ignore_ascii_case(fraction))
        {
            Some(Self::Fraction)
        } else {
            None
        }
    }

    pub fn to_percent(self, stored: f64) -> f64 {
        match self {
            Self::Fraction => stored * 100.0,
            Self::Percent => stored,
        }
    }
}

fn unit_for_matching(unit: &str) -> &str {
    // El lector escapa el relleno en las fichas para conservar la declaración exacta.
    const PADDING: [&str; 6] = [r"\x20", r"\x09", r"\x0A", r"\x0B", r"\x0C", r"\x0D"];
    let mut unit = unit.trim();
    while let Some(without_prefix) = PADDING.iter().find_map(|pad| unit.strip_prefix(pad)) {
        unit = without_prefix;
    }
    while let Some(without_suffix) = PADDING.iter().find_map(|pad| unit.strip_suffix(pad)) {
        unit = without_suffix;
    }
    unit
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CrossplotKind {
    ThoriumPotassium,
    DensityNeutron,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NeutronUnit {
    Percent,
    Fraction,
}

impl NeutronUnit {
    pub fn from_declared(unit: Option<&str>) -> Option<Self> {
        let unit = unit_for_matching(unit?);
        if ["%", "%LS", "LS"]
            .iter()
            .any(|percent| unit.eq_ignore_ascii_case(percent))
        {
            Some(Self::Percent)
        } else if [
            "v/v",
            "ft3/ft3",
            "m3/m3",
            "m³/m³",
            "m^3/m^3",
            r"m\xC2\xB3/m\xC2\xB3",
            r"m\xB3/m\xB3",
        ]
        .iter()
        .any(|fraction| unit.eq_ignore_ascii_case(fraction))
        {
            Some(Self::Fraction)
        } else {
            None
        }
    }

    pub fn to_percent(self, stored: f64) -> f64 {
        match self {
            Self::Percent => stored,
            Self::Fraction => stored * 100.0,
        }
    }
}

#[derive(Clone, Copy)]
pub struct DensityNeutronPair {
    pub density: usize,
    pub neutron: usize,
    pub neutron_unit: NeutronUnit,
}

#[derive(Clone, Copy)]
pub struct SpectralPair {
    pub thorium: usize,
    pub potassium: usize,
    pub potassium_unit: PotassiumUnit,
}

/// Variantes declaradas alrededor de una gamma HNGS: `MSGR`/`PSGR` para
/// `HSGR`, o `MCGR`/`PCGR` para `HCGR`.
///
/// No es un error calculado por el visor. Los nombres `minus`/`plus` solo
/// conservan la variante M/P que declara el archivo; no se infiere su
/// estadística ni se calcula una desviación.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpectralVariantPair {
    /// Curva central declarada: `HSGR` o `HCGR`.
    pub central: usize,
    /// Variante M declarada: `MSGR` o `MCGR`.
    pub minus: usize,
    /// Variante P declarada: `PSGR` o `PCGR`.
    pub plus: usize,
}

/// Pares de variantes estadísticas declarados en el grupo.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpectralUncertainty {
    pub standard: Option<SpectralVariantPair>,
    pub computed: Option<SpectralVariantPair>,
}

impl SpectralUncertainty {
    /// Par de variantes que acompaña a la curva central `channel`, si existe.
    pub fn for_central(&self, channel: usize) -> Option<SpectralVariantPair> {
        [self.standard, self.computed]
            .into_iter()
            .flatten()
            .find(|pair| pair.central == channel)
    }
}

fn density_unit_is_compatible(unit: &str) -> bool {
    ["g/cm3", "g/cm³", "g/cc", r"g/cm\xC2\xB3", r"g/cm\xB3"]
        .iter()
        .any(|density| unit.eq_ignore_ascii_case(density))
}

fn gamma_unit_is_compatible(unit: &str) -> bool {
    ["gAPI", "API"]
        .iter()
        .any(|gamma| unit.eq_ignore_ascii_case(gamma))
}

pub fn is_gamma_ray_for_vsh(name: &str, unit: Option<&str>) -> bool {
    let Some(unit) = unit.map(unit_for_matching) else {
        return false;
    };
    if !gamma_unit_is_compatible(unit) {
        return false;
    }
    has_token(
        name,
        &[
            "GR", "SGR", "CGR", "HGR", "TGR", "GRD", "GRS", "HSGR", "HCGR",
        ],
    )
}

impl FrameInfo {
    pub fn channel_by_name(&self, name: &str) -> Option<usize> {
        self.channels
            .iter()
            .position(|channel| channel.name.eq_ignore_ascii_case(name))
    }

    /// Entradas del cruce Th–K en este grupo, con unidades compatibles.
    pub fn spectral_pair(&self) -> Option<SpectralPair> {
        let thorium = self.hngs_channel("HTHO", &["ppm"])?;
        let (potassium, potassium_unit) = self.spectral_potassium()?;
        Some(SpectralPair {
            thorium,
            potassium,
            potassium_unit,
        })
    }

    /// Localiza las variantes declaradas alrededor de `HSGR` y `HCGR`.
    ///
    /// Cada variante debe ser un canal único del grupo y declarar una unidad
    /// gamma compatible (`gAPI` o `API`), igual que la curva central. Un par
    /// incompleto no se expone. `None` significa que el grupo no declara
    /// ninguna de las dos parejas; no se deduce una incertidumbre ausente.
    pub fn spectral_uncertainty(&self) -> Option<SpectralUncertainty> {
        let standard = self.spectral_variant_pair("HSGR", "MSGR", "PSGR");
        let computed = self.spectral_variant_pair("HCGR", "MCGR", "PCGR");
        (standard.is_some() || computed.is_some())
            .then_some(SpectralUncertainty { standard, computed })
    }

    fn spectral_variant_pair(
        &self,
        central: &str,
        minus: &str,
        plus: &str,
    ) -> Option<SpectralVariantPair> {
        let central = self.hngs_channel(central, &["gAPI", "API"])?;
        let minus = self.hngs_channel(minus, &["gAPI", "API"])?;
        let plus = self.hngs_channel(plus, &["gAPI", "API"])?;
        (central != minus && central != plus && minus != plus).then_some(SpectralVariantPair {
            central,
            minus,
            plus,
        })
    }

    pub fn spectral_uranium(&self) -> Option<usize> {
        self.hngs_channel("HURA", &["ppm"])
    }

    pub fn spectral_corrected_gamma(&self) -> Option<usize> {
        self.hngs_channel("HCGR", &["gAPI", "API"])
    }

    /// HTPR se puede contrastar con Th (ppm) / K (%), incluso si no declara unidad.
    pub fn spectral_thorium_potassium_ratio(&self) -> Option<usize> {
        let channel = self.unique_channel("HTPR")?;
        let declared = self.channels[channel]
            .unit
            .as_deref()
            .map(unit_for_matching)
            .unwrap_or_default();
        (declared.is_empty() || declared.eq_ignore_ascii_case("ppm/%")).then_some(channel)
    }

    /// Entradas del cruce densidad–neutrón con unidades reconocidas.
    /// Plantilla práctica: gamma de la familia, densidad y neutrón del mismo grupo.
    pub fn triple_combo_tracks(&self) -> Option<[usize; 3]> {
        let gamma = ["GR", "HSGR", "HCGR", "SGR", "CGR"]
            .iter()
            .find_map(|name| {
                let channel = self.unique_channel(name)?;
                is_gamma_ray_for_vsh(name, self.channels[channel].unit.as_deref())
                    .then_some(channel)
            })?;
        let pair = self.density_neutron_pair()?;
        (gamma != pair.density && gamma != pair.neutron).then_some([
            gamma,
            pair.density,
            pair.neutron,
        ])
    }

    pub fn density_neutron_pair(&self) -> Option<DensityNeutronPair> {
        let density = self.unique_channel("RHOB")?;
        let density_unit = unit_for_matching(self.channels[density].unit.as_deref()?);
        if !density_unit_is_compatible(density_unit) {
            return None;
        }
        let neutron = self.unique_channel("NPHI")?;
        let neutron_unit = NeutronUnit::from_declared(self.channels[neutron].unit.as_deref())?;
        Some(DensityNeutronPair {
            density,
            neutron,
            neutron_unit,
        })
    }

    pub fn is_gamma_ray_for_vsh(&self, channel: usize) -> bool {
        self.channels
            .get(channel)
            .is_some_and(|curve| is_gamma_ray_for_vsh(&curve.name, curve.unit.as_deref()))
    }

    /// HSGR (o HCGR/MSGR), Th, U y K reconocidos sin ambigüedad en este grupo.
    pub fn spectral_tracks(&self) -> Vec<usize> {
        let gamma = ["HSGR", "HCGR", "MSGR"]
            .iter()
            .find_map(|name| self.hngs_channel(name, &["gAPI", "API"]));
        [
            gamma,
            self.hngs_channel("HTHO", &["ppm"]),
            self.spectral_uranium(),
            self.spectral_potassium().map(|(channel, _)| channel),
        ]
        .into_iter()
        .flatten()
        .collect()
    }

    pub fn spectral_potassium(&self) -> Option<(usize, PotassiumUnit)> {
        let channel = self.unique_channel("HFK")?;
        let unit = PotassiumUnit::from_declared(self.channels[channel].unit.as_deref())?;
        Some((channel, unit))
    }

    fn hngs_channel(&self, name: &str, units: &[&str]) -> Option<usize> {
        let channel = self.unique_channel(name)?;
        let declared = unit_for_matching(self.channels[channel].unit.as_deref()?);
        units
            .iter()
            .any(|unit| declared.eq_ignore_ascii_case(unit))
            .then_some(channel)
    }

    fn unique_channel(&self, name: &str) -> Option<usize> {
        let first = self.channel_by_name(name)?;
        (!self.channels[first + 1..]
            .iter()
            .any(|channel| channel.name.eq_ignore_ascii_case(name)))
        .then_some(first)
    }
}

pub struct ChannelInfo {
    pub name: String,
    pub description: Option<String>,
    pub unit: Option<String>,
    pub origin: u32,
    pub copy: u8,
    pub representation: &'static str,
    pub representation_code: u8,
    pub code_offset: usize,
    pub unit_offset: Option<usize>,
    pub source: Option<DeclaredSource>,
    pub position_in_row: usize,
    /// Dimensiones declaradas; `[1]` es un escalar.
    pub dimension: Vec<usize>,
    pub scalar: bool,
}

#[derive(Clone)]
pub struct DeclaredSource {
    pub kind: String,
    pub name: String,
    pub origin: u32,
    pub copy: u8,
    /// Posición del OBJREF en el atributo SOURCE del CHANNEL.
    pub offset: usize,
}

pub struct Sample {
    /// Posición de esta fila en el grupo, contando desde uno.
    pub row: usize,
    /// Número grabado por el productor en el FDATA.
    pub frame_number: u32,
    pub depth: f64,
    pub value: f64,
    pub evidence: Evidence,
}

pub struct Evidence {
    /// Registro visible y segmento donde comienza FRAMENO.
    pub visible_record_offset: usize,
    pub segment_offset: usize,
    pub frame_number_offset: usize,
    pub depth_offset: usize,
    pub depth_bytes: Vec<u8>,
    /// Intervalos físicos (fin excluido). Vacío si los bytes son contiguos.
    pub depth_parts: Vec<Range<usize>>,
    pub value_offset: usize,
    pub value_bytes: Vec<u8>,
    pub value_parts: Vec<Range<usize>>,
}

#[cfg(test)]
mod tests {
    use super::{
        AxisKind, ChannelFamily, ChannelInfo, FrameInfo, NeutronUnit, PotassiumUnit,
        channel_family, is_gamma_ray_for_vsh,
    };

    fn test_channel(name: &str, unit: &str) -> ChannelInfo {
        ChannelInfo {
            name: name.into(),
            description: None,
            unit: Some(unit.into()),
            origin: 0,
            copy: 0,
            representation: "FSINGL",
            representation_code: 2,
            code_offset: 0,
            unit_offset: None,
            source: None,
            position_in_row: 0,
            dimension: vec![1],
            scalar: true,
        }
    }

    #[test]
    fn separa_el_espectro_de_rayos_gamma_del_gas() {
        assert_eq!(channel_family("HTHO", Some("ppm")), ChannelFamily::Thorium);
        assert_eq!(channel_family("HURA", Some("ppm")), ChannelFamily::Uranium);
        assert_eq!(
            channel_family("HFK", Some("m3/m3")),
            ChannelFamily::Potassium
        );
        assert_eq!(
            channel_family("HSGR", Some("gAPI")),
            ChannelFamily::SpectralGamma
        );
        assert_eq!(channel_family("HTPR", None), ChannelFamily::SpectralGamma);
        assert_eq!(channel_family("MTHO", Some("ppm")), ChannelFamily::Thorium);
        assert_eq!(channel_family("MURA", Some("ppm")), ChannelFamily::Uranium);
        assert_eq!(channel_family("MTHA", Some("ppm")), ChannelFamily::Other);
        assert_eq!(
            channel_family("ECGR_STGC", Some("gAPI")),
            ChannelFamily::Other
        );
        assert_eq!(
            channel_family("GR_EDTC", Some("gAPI")),
            ChannelFamily::GammaRay
        );
    }

    #[test]
    fn el_potasio_solo_convierte_una_fraccion_declarada() {
        for fraction in ["m3/m3", " m³/m³ ", "m^3/m^3", r"m\xC2\xB3/m\xC2\xB3\x20"] {
            let unit = PotassiumUnit::from_declared(Some(fraction)).unwrap();
            assert_eq!(unit.to_percent(0.0125), 1.25);
        }
        for percent in ["%", r"\x20%\x09\x20"] {
            let unit = PotassiumUnit::from_declared(Some(percent)).unwrap();
            assert_eq!(unit.to_percent(1.25), 1.25);
        }
        assert_eq!(PotassiumUnit::from_declared(Some(r"%\x5Cx20")), None);
        assert_eq!(PotassiumUnit::from_declared(Some("ppm")), None);
        assert_eq!(PotassiumUnit::from_declared(None), None);
    }

    #[test]
    fn exige_un_par_th_k_inequivoco_en_el_mismo_grupo() {
        let channel = test_channel;
        let mut frame = FrameInfo {
            logical_file: 1,
            name: "prueba".into(),
            label: "prueba".into(),
            origin: 0,
            copy: 0,
            axis: AxisKind::MeasuredDepth,
            depth: channel("DEPTH", "m"),
            min_depth: 1.0,
            max_depth: 1.0,
            row_count: 1,
            channels: vec![channel("HFK", "%"), channel("MTHA", "ppm")],
            vector_channels: vec![],
            unplotted_channels: 0,
        };
        assert!(frame.spectral_pair().is_none());
        assert_eq!(frame.spectral_tracks(), [0]);

        frame.channels.push(channel("HTHO", "gAPI"));
        assert!(frame.spectral_pair().is_none());
        frame.channels[2].unit = Some("ppm".into());
        let pair = frame.spectral_pair().unwrap();
        assert_eq!((pair.thorium, pair.potassium), (2, 0));
        assert_eq!(pair.potassium_unit, PotassiumUnit::Percent);
        assert_eq!(frame.spectral_uranium(), None);

        frame.channels.push(channel("hfk", "%"));
        assert!(frame.spectral_pair().is_none());
        frame.channels.pop();
        frame.channels[0].unit = Some("ppm".into());
        assert!(frame.spectral_pair().is_none());
    }

    #[test]
    fn solo_expone_variantes_gamma_unicas_y_completas() {
        let channel = test_channel;
        let mut frame = FrameInfo {
            logical_file: 1,
            name: "prueba".into(),
            label: "prueba".into(),
            origin: 0,
            copy: 0,
            axis: AxisKind::MeasuredDepth,
            depth: channel("DEPTH", "m"),
            min_depth: 1.0,
            max_depth: 1.0,
            row_count: 1,
            channels: vec![channel("HSGR", "gAPI"), channel("HTHO", "ppm")],
            vector_channels: vec![],
            unplotted_channels: 0,
        };
        assert!(frame.spectral_uncertainty().is_none());

        frame.channels.push(channel("MSGR", "gAPI"));
        assert!(frame.spectral_uncertainty().is_none());
        frame.channels.push(channel("PSGR", "ppm"));
        assert!(frame.spectral_uncertainty().is_none());
        frame.channels[3].unit = Some("API".into());

        let uncertainty = frame.spectral_uncertainty().unwrap();
        let standard = uncertainty.standard.unwrap();
        assert_eq!((standard.central, standard.minus, standard.plus), (0, 2, 3));
        assert!(uncertainty.computed.is_none());
        assert_eq!(uncertainty.for_central(0), Some(standard));
        assert!(uncertainty.for_central(1).is_none());

        frame.channels.extend([
            channel("HCGR", "gAPI"),
            channel("MCGR", "gAPI"),
            channel("PCGR", "gAPI"),
        ]);
        let computed = frame.spectral_uncertainty().unwrap().computed.unwrap();
        assert_eq!((computed.central, computed.minus, computed.plus), (4, 5, 6));

        frame.channels.push(channel("MSGR", "gAPI"));
        let uncertainty = frame.spectral_uncertainty().unwrap();
        assert!(uncertainty.standard.is_none());
        assert!(uncertainty.computed.is_some());
    }

    #[test]
    fn el_neutron_reconoce_porcentaje_y_fraccion() {
        for percent in ["%LS", " %ls ", "LS", "%", r"%LS\x20"] {
            assert_eq!(
                NeutronUnit::from_declared(Some(percent)),
                Some(NeutronUnit::Percent)
            );
        }
        for fraction in ["v/v", "ft3/ft3", "m3/m3", "m³/m³"] {
            assert_eq!(
                NeutronUnit::from_declared(Some(fraction)),
                Some(NeutronUnit::Fraction)
            );
        }
        assert_eq!(NeutronUnit::from_declared(Some("ppm")), None);
        assert_eq!(NeutronUnit::from_declared(None), None);
        assert_eq!(NeutronUnit::Fraction.to_percent(0.25), 25.0);
        assert_eq!(NeutronUnit::Percent.to_percent(25.0), 25.0);
    }

    #[test]
    fn exige_rhob_y_nphi_con_unidades_compatibles() {
        let channel = test_channel;
        let mut frame = FrameInfo {
            logical_file: 1,
            name: "prueba".into(),
            label: "prueba".into(),
            origin: 0,
            copy: 0,
            axis: AxisKind::MeasuredDepth,
            depth: channel("DEPTH", "m"),
            min_depth: 1.0,
            max_depth: 1.0,
            row_count: 1,
            channels: vec![channel("RHOB", "g/cm3"), channel("NPHI", "%LS")],
            vector_channels: vec![],
            unplotted_channels: 0,
        };
        let pair = frame.density_neutron_pair().unwrap();
        assert_eq!((pair.density, pair.neutron), (0, 1));
        assert_eq!(pair.neutron_unit, NeutronUnit::Percent);

        frame.channels[1].unit = Some("v/v".into());
        assert_eq!(
            frame.density_neutron_pair().unwrap().neutron_unit,
            NeutronUnit::Fraction
        );
        frame.channels[1].unit = Some("ppm".into());
        assert!(frame.density_neutron_pair().is_none());
        frame.channels[1].unit = Some("%LS".into());
        frame.channels[0].unit = None;
        assert!(frame.density_neutron_pair().is_none());

        frame.channels[0].unit = Some("g/cm3".into());
        frame.channels.push(channel("nphi", "%LS"));
        assert!(frame.density_neutron_pair().is_none());
    }

    #[test]
    fn vsh_exige_curva_gamma_con_unidad_compatible() {
        assert!(is_gamma_ray_for_vsh("GR", Some("gAPI")));
        assert!(is_gamma_ray_for_vsh("HSGR", Some(r"API\x20")));
        assert!(is_gamma_ray_for_vsh("HCGR", Some("gAPI")));
        assert!(!is_gamma_ray_for_vsh("GR", None));
        assert!(!is_gamma_ray_for_vsh("GR", Some("ppm")));
        assert!(!is_gamma_ray_for_vsh("ECGR_STGC", Some("gAPI")));
        assert!(!is_gamma_ray_for_vsh("HTPR", Some("gAPI")));
    }
}
