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
    /// Geometria generada por regla parametrica ("como en KiCad": no una
    /// caja aproximada, sino la microestructura real -- anillo resonador,
    /// guia de onda trazada por un camino arbitrario, etc.)
    Procedural(ProceduralGenerator),
}

/// Reglas de generación procedural disponibles. Cada variante produce
/// triángulos reales vía `model::geometry::generators`, que luego pasan
/// por el mismo pipeline de voxelización que un STL importado. Todas las
/// magnitudes en metros SI, igual que `Box`/`Cylinder`, para no romper
/// la convención ya establecida por los modelos .fdtg existentes
/// (ver models/silicon_waveguide.fdtg: tamaños como 10e-6, no "10um").
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ProceduralGenerator {
    RingResonator {
        /// Radio del centro del núcleo del anillo, en metros
        center_radius: f32,
        cross_section_width: f32,
        cross_section_height: f32,
        #[serde(default = "default_ring_segments")]
        segments: usize,
    },
    WaveguidePath {
        /// Puntos (x, y) del trazado, en metros
        path: Vec<(f32, f32)>,
        width: f32,
        height: f32,
    },
}

fn default_ring_segments() -> usize { 64 }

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

impl GeometrySource {
    /// Resuelve cualquier fuente de geometría -- STL importado, primitiva
    /// (caja/cilindro) o generada por regla (anillo, guía por camino) --
    /// a un `STLMesh` real. A partir de aquí todo pasa por el MISMO
    /// pipeline de voxelización (`geometry::voxelize_mesh`): el resto del
    /// sistema no distingue de dónde vino el mesh.
    pub fn resolve_mesh(&self) -> Result<crate::model::geometry::STLMesh, String> {
        use crate::model::geometry::{generators, STLMesh};

        match self {
            GeometrySource::Stl { file } => STLMesh::from_file(file, "stl_import"),
            GeometrySource::Box { size } => {
                STLMesh::from_triangles(generators::box_mesh(*size), "box")
            }
            GeometrySource::Cylinder { radius, height, axis } => {
                let triangles = reorient_axis(generators::cylinder_mesh(*radius, *height, 48), *axis)?;
                STLMesh::from_triangles(triangles, "cylinder")
            }
            GeometrySource::Procedural(ProceduralGenerator::RingResonator {
                center_radius, cross_section_width, cross_section_height, segments,
            }) => STLMesh::from_triangles(
                generators::ring_resonator_mesh(*center_radius, *cross_section_width, *cross_section_height, *segments),
                "ring_resonator",
            ),
            GeometrySource::Procedural(ProceduralGenerator::WaveguidePath { path, width, height }) => {
                STLMesh::from_triangles(generators::waveguide_path_mesh(path, *width, *height), "waveguide_path")
            }
        }
    }
}

/// `cylinder_mesh` siempre genera a lo largo de Z; para 'x'/'y' se
/// reordenan las coordenadas de cada vértice (no es una rotación
/// general, solo el intercambio de ejes que pide el campo `axis` ya
/// existente en el schema).
fn reorient_axis(triangles: Vec<crate::model::geometry::Triangle>, axis: char) -> Result<Vec<crate::model::geometry::Triangle>, String> {
    let swap = |p: [f32; 3]| -> [f32; 3] {
        match axis {
            'z' => p,
            'x' => [p[2], p[1], p[0]],
            'y' => [p[0], p[2], p[1]],
            _ => p,
        }
    };
    if !['x', 'y', 'z'].contains(&axis) {
        return Err(format!("eje de cilindro inválido: '{axis}' (debe ser 'x', 'y' o 'z')"));
    }
    Ok(triangles.into_iter().map(|t| crate::model::geometry::Triangle {
        v0: swap(t.v0), v1: swap(t.v1), v2: swap(t.v2), normal: swap(t.normal),
    }).collect())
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

    #[test]
    fn geometria_procedural_serializa_y_resuelve_a_mesh_real() {
        let source = GeometrySource::Procedural(ProceduralGenerator::RingResonator {
            center_radius: 10e-6,
            cross_section_width: 0.5e-6,
            cross_section_height: 0.22e-6,
            segments: 48,
        });

        // Ida y vuelta por JSON -- así se vería un .fdtg real asociado a
        // un módulo de SystemVerilog vía BindingRegistry.
        let json = serde_json::to_string(&source).unwrap();
        let restored: GeometrySource = serde_json::from_str(&json).unwrap();

        let mesh = restored.resolve_mesh().expect("debe resolver a un mesh real");
        assert!(!mesh.triangles.is_empty(), "el generador debe producir triángulos, no una caja vacía");

        // El centro del anillo (el agujero) debe seguir vacío tras el
        // viaje completo JSON -> GeometrySource -> mesh.
        assert!(!mesh.point_inside([0.0, 0.0, 0.0]));
        assert!(mesh.point_inside([10e-6, 0.0, 0.0]));
    }

    #[test]
    fn geometria_stl_con_archivo_inexistente_da_error_legible_no_panic() {
        let source = GeometrySource::Stl { file: "no_existe.stl".into() };
        let result = source.resolve_mesh();
        assert!(result.is_err(), "un archivo STL inexistente debe dar Err, nunca panic");
    }
}
