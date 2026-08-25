//! Restricciones de proceso de manufactura, aplicadas a la geometría de un
//! componente antes de voxelizarla — al estilo "footprint/fabricator
//! rules" de KiCad, adaptado a procesos fotónicos:
//! - Mecanizado directo por láser de femtosegundo
//! - Litografía suave (replicación por molde, tipo PDMS)
//! - Litografía tradicional (foto-litografía UV/DUV, planar por capas)
//!
//! Validado en un crate de sandbox aislado (ver notas de PR) por no poder
//! compilar aquí el workspace completo con la toolchain disponible en esa
//! sesión; la lógica es idéntica, solo cambian los tipos de origen
//! (`GeometrySource` real en vez del `PhysicalDimensions` simplificado
//! usado para la validación).

use crate::model::physics::fdtdg::GeometrySource;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../Suamox/Front/src/app/types/generated/")]
pub enum ManufacturingProcess {
    FemtosecondLaser,
    SoftLithography,
    TraditionalLithography,
}

/// Límites físicos típicos por proceso. Son valores de referencia de
/// ingeniería (órdenes de magnitud razonables), no constantes universales
/// — cada fab real publica los suyos y este struct está pensado para
/// sobreescribirse con esos datos concretos.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../Suamox/Front/src/app/types/generated/")]
pub struct ProcessConstraints {
    pub min_feature_size_nm: f32,
    /// 90.0 = pared perfectamente vertical
    pub sidewall_angle_deg: f32,
    pub surface_roughness_rms_nm: f32,
    pub max_aspect_ratio: f32,
    pub supports_true_3d: bool,
}

impl ManufacturingProcess {
    pub fn constraints(self) -> ProcessConstraints {
        match self {
            ManufacturingProcess::FemtosecondLaser => ProcessConstraints {
                min_feature_size_nm: 800.0,
                sidewall_angle_deg: 75.0,
                surface_roughness_rms_nm: 40.0,
                max_aspect_ratio: 8.0,
                supports_true_3d: true,
            },
            ManufacturingProcess::SoftLithography => ProcessConstraints {
                min_feature_size_nm: 500.0,
                sidewall_angle_deg: 85.0,
                surface_roughness_rms_nm: 5.0,
                max_aspect_ratio: 5.0,
                supports_true_3d: false,
            },
            ManufacturingProcess::TraditionalLithography => ProcessConstraints {
                min_feature_size_nm: 130.0,
                sidewall_angle_deg: 89.0,
                surface_roughness_rms_nm: 2.0,
                max_aspect_ratio: 10.0,
                supports_true_3d: false,
            },
        }
    }
}

/// Parámetros de proceso láser (solo aplica cuando el proceso elegido es
/// FemtosecondLaser).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../Suamox/Front/src/app/types/generated/")]
pub struct LaserProcessParams {
    pub pulse_energy_nj: f32,
    pub rep_rate_khz: f32,
    pub scan_speed_mm_s: f32,
    pub wavelength_nm: f32,
}

#[derive(Debug, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../Suamox/Front/src/app/types/generated/")]
pub struct ManufacturabilityReport {
    pub original_size_m: (f32, f32, f32),
    pub adjusted_size_m: (f32, f32, f32),
    pub clamped: (bool, bool, bool),
    pub warnings: Vec<String>,
}

/// Ajusta el tamaño de una `GeometrySource::Box` (u otra primitiva, ver
/// nota) a lo que el proceso elegido puede fabricar de verdad: ninguna
/// dimensión puede quedar por debajo del feature size mínimo del proceso.
/// `Cylinder`/`Stl` se reportan con sus dimensiones de caja envolvente
/// donde aplica; si no hay una noción de tamaño clara, se devuelve un
/// reporte vacío con advertencia en vez de fallar.
pub fn apply_process_constraints(
    geometry: &GeometrySource,
    process: ManufacturingProcess,
) -> ManufacturabilityReport {
    let ideal = match geometry {
        GeometrySource::Box { size } => *size,
        GeometrySource::Cylinder { radius, height, axis } => match axis {
            'x' => (*height, radius * 2.0, radius * 2.0),
            'y' => (radius * 2.0, *height, radius * 2.0),
            _ => (radius * 2.0, radius * 2.0, *height),
        },
        GeometrySource::Stl { .. } => {
            return ManufacturabilityReport {
                original_size_m: (0.0, 0.0, 0.0),
                adjusted_size_m: (0.0, 0.0, 0.0),
                clamped: (false, false, false),
                warnings: vec![
                    "geometría STL: la restricción de proceso se aplica sobre la malla \
                     voxelizada (ver model::geometry::stl::voxelize_mesh), no aquí."
                        .to_string(),
                ],
            };
        }
    };

    let c = process.constraints();
    let min_m = c.min_feature_size_nm * 1e-9;

    let clamp = |v: f32| -> (f32, bool) {
        if v < min_m { (min_m, true) } else { (v, false) }
    };

    let (x, cx) = clamp(ideal.0);
    let (y, cy) = clamp(ideal.1);
    let (z, cz) = clamp(ideal.2);

    let mut warnings = Vec::new();
    if !c.supports_true_3d && ideal.2 > ideal.0.max(ideal.1) * 0.5 {
        warnings.push(format!(
            "{process:?} es esencialmente planar (2.5D); esta geometría pide relieve \
             significativo fuera de plano y probablemente necesite mecanizado láser en su lugar."
        ));
    }
    let aspect = ideal.2 / min_m.max(1e-12);
    if aspect > c.max_aspect_ratio {
        warnings.push(format!(
            "relación de aspecto solicitada ({aspect:.1}) excede el máximo del proceso ({:.1})",
            c.max_aspect_ratio
        ));
    }

    ManufacturabilityReport {
        original_size_m: ideal,
        adjusted_size_m: (x, y, z),
        clamped: (cx, cy, cz),
        warnings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recorta_al_minimo_fabricable_de_litografia_tradicional() {
        let geo = GeometrySource::Box { size: (5e-6, 80e-9, 80e-9) }; // 80nm, mas fino que el minimo
        let report = apply_process_constraints(&geo, ManufacturingProcess::TraditionalLithography);
        assert!(report.clamped.1 && report.clamped.2);
        assert!((report.adjusted_size_m.1 - 130e-9).abs() < 1e-12);
    }

    #[test]
    fn laser_femtosegundo_admite_relieve_3d_sin_advertencia_planar() {
        let geo = GeometrySource::Box { size: (5e-6, 300e-9, 3e-6) };
        let report = apply_process_constraints(&geo, ManufacturingProcess::FemtosecondLaser);
        assert!(report.warnings.iter().all(|w| !w.contains("esencialmente planar")));
    }

    #[test]
    fn litografia_avisa_ante_relieve_3d_fuerte() {
        let geo = GeometrySource::Box { size: (5e-6, 300e-9, 3e-6) };
        let report = apply_process_constraints(&geo, ManufacturingProcess::TraditionalLithography);
        assert!(!report.warnings.is_empty());
    }
}
