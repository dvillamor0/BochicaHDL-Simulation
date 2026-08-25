pub mod process;
pub mod defects;

pub use process::{ManufacturingProcess, ProcessConstraints, LaserProcessParams, ManufacturabilityReport, apply_process_constraints};
pub use defects::{DefectKind, inject_defects};
