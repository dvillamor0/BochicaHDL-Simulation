//! HDL lowering passes
//!
//! Responsabilidad:
//! - Convertir SvAst → IR
//! - Resolver símbolos
//! - Elaborar jerarquía

mod resolve;
mod elaboration;
mod verible_walk;
pub mod logic_pattern;
pub mod testbench;

pub(crate) use resolve::resolve_symbols;
pub(crate) use elaboration::elaborate;
