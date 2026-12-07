//! Núcleo del visor DLIS: abre archivos RP66 de solo lectura, indexa grupos y
//! muestras con su evidencia física y ofrece los cálculos y exportaciones.
//! La interfaz de escritorio vive en `src/desktop/`; este crate no dibuja nada.
mod dlis;
mod rp66;

pub mod audit;
pub mod batch;
pub mod bundle;
pub mod comparison;
pub mod export;
pub mod format;
pub mod las;
pub mod model;
pub mod petrophysics;
pub mod qc;
pub mod row;
pub mod session;
pub mod verification;

pub use dlis::open_dlis;
