//! Inyección de defectos de fabricación sobre un `FDTDGrid` ya construido:
//! rugosidad de pared lateral, sesgo de dimensión crítica (CD bias) y
//! defectos puntuales (vacíos/inclusiones) — para poder responder "cómo
//! se comporta" un diseño bajo imperfecciones de proceso reales, no solo
//! en su geometría ideal.
//!
//! Determinista por semilla: misma `seed` -> mismo patrón de defecto,
//! indispensable para poder comparar "con defecto" vs "sin defecto" de
//! forma reproducible (y para tests).

use crate::model::simulation::FDTDGrid;
use rand::{Rng, SeedableRng};
use rand_pcg::Pcg64;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[ts(export, export_to = "../../Suamox/Front/src/app/types/generated/")]
pub enum DefectKind {
    SidewallRoughness { rms_nm: f32, correlation_length_nm: f32 },
    CriticalDimensionBias { delta_nm: f32 },
    VoidDefect { x: usize, y: usize, z: usize, radius_cells: usize },
}

/// Aplica defectos sobre `grid.epsilon`/`grid.sigma` in place.
/// `baseline_epsilon` es la permitividad absoluta del material de núcleo
/// (p. ej. `Material::silicon().epsilon_absolute()`), usada para
/// distinguir celdas de núcleo de celdas de sustrato/cladding en
/// `CriticalDimensionBias`.
pub fn inject_defects(
    grid: &mut FDTDGrid,
    baseline_epsilon: f32,
    defects: &[DefectKind],
    seed: u64,
) {
    let mut rng = Pcg64::seed_from_u64(seed);
    let (nx, ny, nz) = grid.dims;
    let idx = |x: usize, y: usize, z: usize| z * nx * ny + y * nx + x;

    for defect in defects {
        match defect {
            DefectKind::SidewallRoughness { rms_nm, .. } => {
                let rms_frac = (*rms_nm / 1000.0).max(0.0);
                for e in grid.epsilon.iter_mut() {
                    let noise: f32 = rng.gen_range(-1.0..1.0) * rms_frac;
                    *e *= 1.0 + noise;
                }
            }
            DefectKind::CriticalDimensionBias { delta_nm } => {
                let bias_frac = delta_nm / 1000.0;
                for e in grid.epsilon.iter_mut() {
                    if (*e - baseline_epsilon).abs() > 1e-6 {
                        *e *= 1.0 + bias_frac * 0.1;
                    }
                }
            }
            DefectKind::VoidDefect { x, y, z, radius_cells } => {
                let r2 = (*radius_cells * radius_cells) as isize;
                for dz in -(*radius_cells as isize)..=(*radius_cells as isize) {
                    for dy in -(*radius_cells as isize)..=(*radius_cells as isize) {
                        for dx in -(*radius_cells as isize)..=(*radius_cells as isize) {
                            if dx * dx + dy * dy + dz * dz > r2 { continue; }
                            let (px, py, pz) = (*x as isize + dx, *y as isize + dy, *z as isize + dz);
                            if px < 0 || py < 0 || pz < 0 { continue; }
                            let (px, py, pz) = (px as usize, py as usize, pz as usize);
                            if px >= nx || py >= ny || pz >= nz { continue; }
                            let i = idx(px, py, pz);
                            grid.epsilon[i] = 8.854_187_817e-12; // vacío/aire
                            grid.sigma[i] = 0.0;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn misma_semilla_produce_el_mismo_patron_de_rugosidad() {
        let mut g1 = FDTDGrid::new((10, 10, 10), (40e-9, 40e-9, 40e-9));
        let mut g2 = FDTDGrid::new((10, 10, 10), (40e-9, 40e-9, 40e-9));
        let defects = [DefectKind::SidewallRoughness { rms_nm: 15.0, correlation_length_nm: 60.0 }];
        inject_defects(&mut g1, 1.07e-10, &defects, 7);
        inject_defects(&mut g2, 1.07e-10, &defects, 7);
        assert_eq!(g1.epsilon, g2.epsilon);
    }

    #[test]
    fn vacio_pone_la_celda_central_en_permitividad_de_aire() {
        let mut grid = FDTDGrid::new((10, 10, 10), (40e-9, 40e-9, 40e-9));
        inject_defects(
            &mut grid, 1.07e-10,
            &[DefectKind::VoidDefect { x: 5, y: 5, z: 5, radius_cells: 1 }],
            1,
        );
        let idx = grid.index(5, 5, 5);
        assert!((grid.epsilon[idx] - 8.854_187_817e-12).abs() < 1e-15);
    }
}
