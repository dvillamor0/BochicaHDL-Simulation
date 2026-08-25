//! Physics models for photonic and electromagnetic simulation
//!
//! Responsabilidad:
//! - Definir materiales (ε, μ, σ)
//! - Definir puertos (inputs/outputs)
//! - Definir sondas (probes) para medición
//! - Cargar modelos FDTDG (JSON/YAML)
//! - Mapear componentes HDL → modelos físicos

pub mod material;
pub mod port;
pub mod probe;
pub mod fdtdg;
pub mod mapping;
pub mod kerr;

pub use material::Material;
pub use port::Port;
pub use probe::Probe;
pub use fdtdg::FDTDGModel;
pub use mapping::ComponentBinding;
pub use kerr::{KerrParams, KerrRegion, apply_kerr_region};
