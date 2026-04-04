//! FDTDG model format (JSON/YAML)
//!
//! FDTDG (Finite-Difference Time-Domain Geometry) is a format for defining
//! electromagnetic component geometries with associated materials and ports.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::material::Material;
use super::port::Port;

/// Geometry source type
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum GeometrySource {
    /// STL file (triangulated mesh)
    Stl { file: PathBuf },
    /// Primitive shapes
    Box {
        size: (f32, f32, f32), // xyz dimensions in meters
    },
    Cylinder {
        radius: f32,
        height: f32,
        axis: char, // 'x', 'y', or 'z'
    },
}

/// Component geometry definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Geometry {
    /// Geometry type
    #[serde(flatten)]
    pub source: GeometrySource,

    /// Spatial transformation (translation + rotation)
    pub transform: Option<Transform>,

    /// Material assignment
    pub material: String, // Reference to material by name
}

/// Spatial transformation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transform {
    /// Translation in meters (x, y, z)
    pub translation: (f32, f32, f32),

    /// Rotation in degrees (rx, ry, rz)
    pub rotation: (f32, f32, f32),

    /// Scale factors (sx, sy, sz)
    pub scale: (f32, f32, f32),
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: (0.0, 0.0, 0.0),
            rotation: (0.0, 0.0, 0.0),
            scale: (1.0, 1.0, 1.0),
        }
    }
}

/// Readout configuration (what to measure during simulation)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadoutConfig {
    /// Fields to record
    pub fields: Vec<String>, // "E", "H", "S" (Poynting)

    /// Sampling rate (timesteps between samples)
    pub sample_interval: usize,

    /// Output format
    pub format: String, // "vtk", "hdf5", "json"
}

/// FDTDG Model definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FDTDGModel {
    /// Model name
    pub name: String,

    /// Component description
    pub description: Option<String>,

    /// Materials used in this model
    pub materials: Vec<Material>,

    /// Geometry definition
    pub geometry: Geometry,

    /// Ports (inputs/outputs)
    pub ports: Vec<Port>,

    /// Readout configuration
    pub readout: Option<ReadoutConfig>,

    /// Simulation parameters
    pub simulation_params: SimulationParams,
}

/// Simulation parameters for FDTD
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationParams {
    /// Grid resolution (cell size in meters)
    pub cell_size: (f32, f32, f32),

    /// Total simulation time (seconds)
    pub total_time: f64,

    /// Courant stability factor (0 < S <= 1/sqrt(3) for 3D)
    /// Typically 0.99 for stability margin
    pub courant_factor: f32,

    /// PML (Perfectly Matched Layer) thickness in cells
    pub pml_layers: usize,
}

impl Default for SimulationParams {
    fn default() -> Self {
        Self {
            cell_size: (1e-9, 1e-9, 1e-9), // 1nm resolution
            total_time: 1e-12,              // 1 picosecond
            courant_factor: 0.99,
            pml_layers: 10,
        }
    }
}

impl FDTDGModel {
    /// Load model from JSON file
    pub fn from_json(path: &std::path::Path) -> Result<Self, String> {
        let content =
            std::fs::read_to_string(path).map_err(|e| format!("Failed to read file: {}", e))?;
        serde_json::from_str(&content).map_err(|e| format!("Failed to parse JSON: {}", e))
    }

    /// Save model to JSON file
    pub fn to_json(&self, path: &std::path::Path) -> Result<(), String> {
        let content =
            serde_json::to_string_pretty(self).map_err(|e| format!("Failed to serialize: {}", e))?;
        std::fs::write(path, content).map_err(|e| format!("Failed to write file: {}", e))?;
        Ok(())
    }

    /// Get material by name
    pub fn get_material(&self, name: &str) -> Option<&Material> {
        self.materials.iter().find(|m| m.name == name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_model_serialization() {
        let model = FDTDGModel {
            name: "test_model".to_string(),
            description: Some("Test model".to_string()),
            materials: vec![Material::vacuum()],
            geometry: Geometry {
                source: GeometrySource::Box {
                    size: (1e-6, 1e-6, 1e-6),
                },
                transform: Some(Transform::default()),
                material: "vacuum".to_string(),
            },
            ports: vec![],
            readout: None,
            simulation_params: SimulationParams::default(),
        };

        let json = serde_json::to_string(&model).unwrap();
        let deserialized: FDTDGModel = serde_json::from_str(&json).unwrap();

        assert_eq!(deserialized.name, "test_model");
    }
}
