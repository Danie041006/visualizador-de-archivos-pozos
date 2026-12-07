//! Fórmulas implementadas y validación de sus parámetros. Los parámetros son
//! elecciones del usuario, no datos del DLIS; cada cálculo conserva su versión.
use crate::model::ReadResult;

/// Título exacto del registro que produce «Copiar pasaporte φD».
pub const PASSPORT_TITLE: &str = "Pasaporte de cálculo φD";

/// La fórmula se conserva tal cual para que el pasaporte no pueda cambiarla en silencio.
pub const FORMULA: &str = "φD = (ρma − RHOB) / (ρma − ρf)";

pub const MATRIX_LABEL: &str = "Matriz ρma (g/cm3)";
pub const FLUID_LABEL: &str = "Fluido ρf (g/cm3)";
pub const RESULT_LABEL: &str = "Resultado φD (v/v)";
pub const PERCENT_LABEL: &str = "Resultado φD (%)";

pub const VSH_PASSPORT_TITLE: &str = "Pasaporte de cálculo Vsh";
pub const VSH_FORMULA: &str = "Vsh = (GR − GRmin) / (GRmax − GRmin)";
pub const GR_MIN_LABEL: &str = "GRmin (gAPI)";
pub const GR_MAX_LABEL: &str = "GRmax (gAPI)";
pub const VSH_CLIP_LABEL: &str = "Recorte 0–1";
pub const VSH_UNCLIPPED: &str = "sin recorte";
pub const VSH_CLIPPED: &str = "recortado a 0–1 v/v";
pub const VSH_RESULT_LABEL: &str = "Resultado Vsh (v/v)";
pub const VSH_PERCENT_LABEL: &str = "Resultado Vsh (%)";
pub const VSH_PARAMETERS_NOTE: &str = "elección del usuario; el DLIS no declara GRmin ni GRmax.";
pub const VSH_OBSERVATION_NOTE: &str =
    "Vsh lineal depende de GRmin y GRmax elegidos; no identifica tipo de arcilla ni litología.";

pub struct Formula {
    pub id: &'static str,
    pub version: u8,
    pub expression: &'static str,
    pub output_unit: &'static str,
}

pub const DENSITY_FORMULA: Formula = Formula {
    id: "phi_d",
    version: 1,
    expression: FORMULA,
    output_unit: "v/v",
};

pub const LINEAR_VSH_FORMULA: Formula = Formula {
    id: "vsh_gr",
    version: 1,
    expression: VSH_FORMULA,
    output_unit: "v/v",
};

pub const HTPR_FORMULA: Formula = Formula {
    id: "th_k",
    version: 1,
    expression: "HTHO / K (%)",
    output_unit: "ppm/%",
};

/// Tolerancia absoluta del visor, en ppm/%. No es una especificación del instrumento.
pub const HTPR_TOLERANCE: f64 = 1e-4;

pub struct ThoriumPotassiumCheck {
    pub calculated: f64,
    pub absolute_difference: f64,
}

impl ThoriumPotassiumCheck {
    pub fn compare(thorium_ppm: f64, potassium_percent: f64, stored: f64) -> ReadResult<Self> {
        if !thorium_ppm.is_finite() || !potassium_percent.is_finite() || !stored.is_finite() {
            return Err("Alguna de las tres lecturas no es finita.".into());
        }
        if !(0.0 < potassium_percent && potassium_percent <= 100.0) {
            return Err("El cotejo requiere K mayor que 0 y como máximo 100 %.".into());
        }
        let calculated = thorium_ppm / potassium_percent;
        let absolute_difference = (calculated - stored).abs();
        if !calculated.is_finite() || !absolute_difference.is_finite() {
            return Err("El cálculo o la diferencia queda fuera del rango numérico.".into());
        }
        Ok(Self {
            calculated,
            absolute_difference,
        })
    }

    pub fn agrees(&self) -> bool {
        self.absolute_difference <= HTPR_TOLERANCE
    }
}

/// Densidades elegidas por el usuario. No se leen del DLIS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DensityPorosityParameters {
    pub matrix: f64,
    pub fluid: f64,
}

impl DensityPorosityParameters {
    pub fn new(matrix: f64, fluid: f64) -> ReadResult<Self> {
        if !matrix.is_finite() {
            return Err("La densidad de matriz debe ser un número finito.".into());
        }
        if !fluid.is_finite() {
            return Err("La densidad del fluido debe ser un número finito.".into());
        }
        if !(1.0..=4.0).contains(&matrix) {
            return Err("La densidad de matriz debe estar entre 1,0 y 4,0 g/cm³.".into());
        }
        if !(0.5..=1.5).contains(&fluid) {
            return Err("La densidad del fluido debe estar entre 0,5 y 1,5 g/cm³.".into());
        }
        if matrix <= fluid {
            return Err("La densidad de matriz debe ser mayor que la del fluido.".into());
        }
        Ok(Self { matrix, fluid })
    }

    /// `φD` puede quedar fuera de 0–1. No se recorta: el valor observado se conserva.
    pub fn density_porosity(self, rhob: f64) -> f64 {
        (self.matrix - rhob) / (self.matrix - self.fluid)
    }
}

/// Parámetros de Vsh lineal elegidos por el usuario. No se leen del DLIS.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VshParameters {
    pub gr_min: f64,
    pub gr_max: f64,
    pub clip_to_unit: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VshEvaluation {
    pub raw: f64,
    pub value: f64,
    pub out_of_range: bool,
}

impl VshParameters {
    pub fn new(gr_min: f64, gr_max: f64, clip_to_unit: bool) -> ReadResult<Self> {
        if !gr_min.is_finite() {
            return Err("GRmin debe ser un número finito.".into());
        }
        if !gr_max.is_finite() {
            return Err("GRmax debe ser un número finito.".into());
        }
        if !(0.0..=1000.0).contains(&gr_min) {
            return Err("GRmin debe estar entre 0 y 1.000 gAPI.".into());
        }
        if !(0.0..=1000.0).contains(&gr_max) {
            return Err("GRmax debe estar entre 0 y 1.000 gAPI.".into());
        }
        if gr_max <= gr_min {
            return Err("GRmax debe ser mayor que GRmin.".into());
        }
        Ok(Self {
            gr_min,
            gr_max,
            clip_to_unit,
        })
    }

    pub fn clip_label(self) -> &'static str {
        if self.clip_to_unit {
            VSH_CLIPPED
        } else {
            VSH_UNCLIPPED
        }
    }

    /// Calcula el índice lineal `Vsh`. Conserva valores fuera de 0–1 salvo recorte explícito.
    pub fn evaluate(self, gr: f64) -> VshEvaluation {
        let raw = (gr - self.gr_min) / (self.gr_max - self.gr_min);
        let value = if self.clip_to_unit && raw.is_finite() {
            raw.clamp(0.0, 1.0)
        } else {
            raw
        };
        VshEvaluation {
            raw,
            value,
            out_of_range: raw.is_finite() && !(0.0..=1.0).contains(&raw),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coteja_htpr_sin_recortar_torio_y_exige_potasio_utilizable() {
        let check = ThoriumPotassiumCheck::compare(-1.0, 2.0, -0.5).unwrap();
        assert!(check.agrees());
        assert_eq!(check.calculated, -0.5);
        assert!(
            !ThoriumPotassiumCheck::compare(1.0, 2.0, 0.501)
                .unwrap()
                .agrees()
        );
        assert!(
            ThoriumPotassiumCheck::compare(0.0, 10.0, HTPR_TOLERANCE)
                .unwrap()
                .agrees()
        );
        for unusable in [0.0, -1.0, 100.1, f64::NAN] {
            assert!(ThoriumPotassiumCheck::compare(1.0, unusable, 1.0).is_err());
        }
    }

    #[test]
    fn calcula_la_porosidad_con_los_parametros_elegidos() {
        let parameters = DensityPorosityParameters::new(2.71, 1.0).unwrap();
        let result = parameters.density_porosity(2.502);
        assert!((result - 0.121_637_426_900_584_8).abs() < 1e-15);
        assert!((parameters.density_porosity(2.71)).abs() < 1e-15);
        assert!((parameters.density_porosity(1.0) - 1.0).abs() < 1e-15);
    }

    #[test]
    fn conserva_una_porosidad_fuera_de_rango_en_vez_de_recortarla() {
        let parameters = DensityPorosityParameters::new(2.71, 1.0).unwrap();
        assert!(parameters.density_porosity(3.5) < 0.0);
        assert!(parameters.density_porosity(0.8) > 1.0);
    }

    #[test]
    fn rechaza_parametros_fisicamente_incompatibles() {
        assert!(DensityPorosityParameters::new(1.0, 1.0).is_err());
        assert!(DensityPorosityParameters::new(2.71, 2.71).is_err());
        assert!(DensityPorosityParameters::new(f64::NAN, 1.0).is_err());
        assert!(DensityPorosityParameters::new(2.71, f64::INFINITY).is_err());
        assert!(DensityPorosityParameters::new(0.9, 1.0).is_err());
        assert!(DensityPorosityParameters::new(2.71, 0.4).is_err());
    }

    #[test]
    fn calcula_vsh_lineal_y_conserva_extremos_salvo_recorte_explicito() {
        let unclipped = VshParameters::new(20.0, 150.0, false).unwrap();
        let mid = unclipped.evaluate(124.3);
        assert!((mid.raw - 0.802_307_692_307_692_3).abs() < 1e-15);
        assert_eq!(mid.value, mid.raw);
        assert!(!mid.out_of_range);

        let high = unclipped.evaluate(168.3);
        assert!((high.raw - 1.140_769_230_769_230_8).abs() < 1e-15);
        assert_eq!(high.value, high.raw);
        assert!(high.out_of_range);

        let low = unclipped.evaluate(0.0);
        assert!((low.raw - (-20.0 / 130.0)).abs() < 1e-15);
        assert_eq!(low.value, low.raw);
        assert!(low.out_of_range);

        let clipped = VshParameters::new(20.0, 150.0, true).unwrap();
        assert_eq!(clipped.evaluate(168.3).value, 1.0);
        assert_eq!(clipped.evaluate(0.0).value, 0.0);
    }

    #[test]
    fn rechaza_parametros_vsh_invalidos() {
        assert!(VshParameters::new(150.0, 150.0, false).is_err());
        assert!(VshParameters::new(160.0, 150.0, false).is_err());
        assert!(VshParameters::new(-1.0, 150.0, false).is_err());
        assert!(VshParameters::new(20.0, 1001.0, false).is_err());
        assert!(VshParameters::new(f64::NAN, 150.0, false).is_err());
        assert!(VshParameters::new(20.0, f64::INFINITY, false).is_err());
    }
}
