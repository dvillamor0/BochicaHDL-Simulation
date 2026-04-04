//! Material definitions for electromagnetic simulation
//!
//! Defines permittivity (ε), permeability (μ), and conductivity (σ)
//! for use in FDTD updates.

use serde::{Deserialize, Serialize};

/// Electromagnetic material properties
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Material {
    /// Relative permittivity (dielectric constant)
    pub epsilon_r: f32,

    /// Relative permeability
    pub mu_r: f32,

    /// Electrical conductivity (S/m)
    pub sigma: f32,

    /// Optional loss tangent (for dielectric losses)
    pub loss_tangent: Option<f32>,

    /// Material name for identification
    pub name: String,
}

impl Material {
    /// Create a new material
    pub fn new(name: &str, epsilon_r: f32, mu_r: f32, sigma: f32) -> Self {
        Self {
            epsilon_r,
            mu_r,
            sigma,
            loss_tangent: None,
            name: name.to_string(),
        }
    }

    /// Vacuum (free space) material
    pub fn vacuum() -> Self {
        Self {
            epsilon_r: 1.0,
            mu_r: 1.0,
            sigma: 0.0,
            loss_tangent: None,
            name: "vacuum".to_string(),
        }
    }

    /// Silicon at optical frequencies (~1550nm)
    pub fn silicon() -> Self {
        Self {
            epsilon_r: 11.68,
            mu_r: 1.0,
            sigma: 0.0,
            loss_tangent: Some(1e-6),
            name: "silicon".to_string(),
        }
    }

    /// Silica (SiO₂)
    pub fn silica() -> Self {
        Self {
            epsilon_r: 2.25,
            mu_r: 1.0,
            sigma: 0.0,
            loss_tangent: Some(1e-4),
            name: "silica".to_string(),
        }
    }

    /// Gold (for plasmonic structures)
    pub fn gold() -> Self {
        Self {
            epsilon_r: 1.0, // Simplified; real gold has complex permittivity
            mu_r: 1.0,
            sigma: 4.1e7, // S/m
            loss_tangent: None,
            name: "gold".to_string(),
        }
    }

    /// Get absolute permittivity (ε = ε₀ * εᵣ)
    pub fn epsilon_absolute(&self) -> f32 {
        const EPSILON_0: f32 = 8.854_187_817e-12; // F/m
        EPSILON_0 * self.epsilon_r
    }

    /// Get absolute permeability (μ = μ₀ * μᵣ)
    pub fn mu_absolute(&self) -> f32 {
        const MU_0: f32 = 1.256_637_062e-6; // H/m
        MU_0 * self.mu_r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vacuum_properties() {
        let mat = Material::vacuum();
        assert_eq!(mat.epsilon_r, 1.0);
        assert_eq!(mat.mu_r, 1.0);
        assert_eq!(mat.sigma, 0.0);
    }

    #[test]
    fn test_silicon_properties() {
        let mat = Material::silicon();
        assert!(mat.epsilon_r > 10.0);
        assert_eq!(mat.mu_r, 1.0);
    }
}
