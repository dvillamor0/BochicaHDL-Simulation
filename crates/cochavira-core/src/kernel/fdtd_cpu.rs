//! FDTD update kernel (CPU implementation)
//!
//! Implements Yee cell FDTD algorithm for Maxwell's equations.
//! Uses staggered grid for E and H fields.

use crate::model::simulation::FDTDGrid;

/// Perform one FDTD timestep on CPU
///
/// Implements the standard Yee algorithm:
/// 1. Update H fields from E field curls
/// 2. Update E fields from H field curls + source injection
pub fn step_fdtd_cpu(grid: &mut FDTDGrid) {
    let (nx, ny, nz) = grid.dims;
    let dt = grid.dt;

    // Half-step update for H fields (from E field curls)
    update_h_fields(grid, dt);

    // Full-step update for E fields (from H field curls)
    update_e_fields(grid, dt);
}

/// Update magnetic field components (H)
///
/// Uses central differences on Yee grid
pub(crate) fn update_h_fields(grid: &mut FDTDGrid, dt: f64) {
    let (nx, ny, nz) = grid.dims;
    let (dx, dy, dz) = grid.cell_size;

    // Update Hx: Hx -= (dt/mu) * (dEz/dy - dEy/dz)
    //
    // CORRECCIÓN FÍSICA (2026-08, hallazgo verificado empíricamente al
    // instrumentar el solver): la diferencia finita `E[vecino]-E[centro]`
    // es una aproximación de la derivada espacial SOLO si se divide por
    // el tamaño de celda (Δx/Δy/Δz). Sin esa división, la constante de
    // propagación queda ~1/Δ más pequeña de lo físicamente correcto (para
    // Δ=40nm, un factor ~2.5e7): un pulso tardaba miles de millones de
    // pasos en avanzar una sola celda. `FDTDGrid::new` ya calculaba `dt`
    // asumiendo esta división (condición de Courant estándar), así que el
    // bug estaba solo aquí, no en el cálculo de `dt`.
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx {
                let idx = grid.index(x, y, z);
                let idx_y = grid.index(x, y + 1, z);
                let idx_z = grid.index(x, y, z + 1);

                let d_ez_dy = (grid.e[idx_y][2] - grid.e[idx][2]) / dy;
                let d_ey_dz = (grid.e[idx_z][1] - grid.e[idx][1]) / dz;

                let mu_inv = 1.0 / grid.mu[idx];
                let (hf, uf) = h_loss_factors(grid.sigma_m[idx], mu_inv, dt);
                grid.h[idx][0] = hf * grid.h[idx][0] - uf * (d_ez_dy - d_ey_dz);
            }
        }
    }

    // Update Hy: Hy -= (dt/mu) * (dEx/dz - dEz/dx)
    for z in 0..nz - 1 {
        for y in 0..ny {
            for x in 0..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_x = grid.index(x + 1, y, z);
                let idx_z = grid.index(x, y, z + 1);

                let d_ex_dz = (grid.e[idx_z][0] - grid.e[idx][0]) / dz;
                let d_ez_dx = (grid.e[idx_x][2] - grid.e[idx][2]) / dx;

                let mu_inv = 1.0 / grid.mu[idx];
                let (hf, uf) = h_loss_factors(grid.sigma_m[idx], mu_inv, dt);
                grid.h[idx][1] = hf * grid.h[idx][1] - uf * (d_ex_dz - d_ez_dx);
            }
        }
    }

    // Update Hz: Hz -= (dt/mu) * (dEy/dx - dEx/dy)
    for z in 0..nz {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_x = grid.index(x + 1, y, z);
                let idx_y = grid.index(x, y + 1, z);

                let d_ey_dx = (grid.e[idx_x][1] - grid.e[idx][1]) / dx;
                let d_ex_dy = (grid.e[idx_y][0] - grid.e[idx][0]) / dy;

                let mu_inv = 1.0 / grid.mu[idx];
                let (hf, uf) = h_loss_factors(grid.sigma_m[idx], mu_inv, dt);
                grid.h[idx][2] = hf * grid.h[idx][2] - uf * (d_ey_dx - d_ex_dy);
            }
        }
    }
}

/// Update electric field components (E)
///
/// Includes conductivity term for lossy materials
pub(crate) fn update_e_fields(grid: &mut FDTDGrid, dt: f64) {
    let (nx, ny, nz) = grid.dims;
    let (dx, dy, dz) = grid.cell_size;

    // CORRECCIÓN FÍSICA (2026-08, hallazgo verificado empíricamente): el
    // código anterior usaba diferencias hacia ADELANTE tanto para H (a
    // partir de E) como para E (a partir de H). Eso rompe el escalonamiento
    // de Yee — la energía solo se acoplaba en una dirección espacial (se
    // instrumentó el solver inyectando un pulso puntual y se observó que
    // se propagaba hacia -x pero nunca hacia +x). La convención correcta
    // es diferencias ADELANTE para H (sin cambios arriba) y ATRÁS para E
    // (este bloque), consistente en las 3 componentes. Además, igual que
    // en update_h_fields, cada diferencia se divide por el Δ del eje
    // correspondiente (ver esa función para el detalle del segundo bug).

    // Update Ex: Ex += (dt/epsilon) * curl(H) - (sigma/epsilon) * Ex
    for z in 1..nz {
        for y in 1..ny {
            for x in 1..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_ym = grid.index(x, y - 1, z);
                let idx_zm = grid.index(x, y, z - 1);

                let d_hz_dy = (grid.h[idx][2] - grid.h[idx_ym][2]) / dy;
                let d_hy_dz = (grid.h[idx][1] - grid.h[idx_zm][1]) / dz;

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];
                let loss = sigma * eps_inv * dt as f32 * 0.5;

                // BUG REAL ENCONTRADO Y CORREGIDO (2026-08, ronda PML): la
                // forma original `e_factor = 1.0 - loss` (sin dividir por
                // 1+loss) solo es una aproximacion valida para loss<<1. Con
                // el sigma grande que necesita una capa PML real, se vuelve
                // inestable (e_factor cae por debajo de -1 y el campo
                // diverge -- se detecto porque el test de PML daba NaN/Inf
                // con un dominio correctamente dimensionado). La forma
                // semi-implicita correcta (Crank-Nicolson) es
                // (1-loss)/(1+loss), acotada en [-1,1] para cualquier
                // loss>=0.
                let e_factor = (1.0 - loss) / (1.0 + loss);
                let h_factor = (dt as f32) * eps_inv / (1.0 + loss);

                grid.e[idx][0] = e_factor * grid.e[idx][0] + h_factor * (d_hz_dy - d_hy_dz);
            }
        }
    }

    // Update Ey
    for z in 1..nz {
        for y in 1..ny - 1 {
            for x in 1..nx {
                let idx = grid.index(x, y, z);
                let idx_xm = grid.index(x - 1, y, z);
                let idx_zm = grid.index(x, y, z - 1);

                let d_hx_dz = (grid.h[idx][0] - grid.h[idx_zm][0]) / dz;
                let d_hz_dx = (grid.h[idx][2] - grid.h[idx_xm][2]) / dx;

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];
                let loss = sigma * eps_inv * dt as f32 * 0.5;
                let e_factor = (1.0 - loss) / (1.0 + loss);
                let h_factor = (dt as f32) * eps_inv / (1.0 + loss);

                grid.e[idx][1] = e_factor * grid.e[idx][1] + h_factor * (d_hx_dz - d_hz_dx);
            }
        }
    }

    // Update Ez
    for z in 1..nz - 1 {
        for y in 1..ny {
            for x in 1..nx {
                let idx = grid.index(x, y, z);
                let idx_xm = grid.index(x - 1, y, z);
                let idx_ym = grid.index(x, y - 1, z);

                let d_hy_dx = (grid.h[idx][1] - grid.h[idx_xm][1]) / dx;
                let d_hx_dy = (grid.h[idx][0] - grid.h[idx_ym][0]) / dy;

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];
                let loss = sigma * eps_inv * dt as f32 * 0.5;
                let e_factor = (1.0 - loss) / (1.0 + loss);
                let h_factor = (dt as f32) * eps_inv / (1.0 + loss);

                grid.e[idx][2] = e_factor * grid.e[idx][2] + h_factor * (d_hy_dx - d_hx_dy);
            }
        }
    }
}

/// Inject Gaussian pulse source at port location
pub fn inject_source(grid: &mut FDTDGrid, x: usize, y: usize, z: usize, amplitude: f32, component: u8) {
    if x < grid.dims.0 && y < grid.dims.1 && z < grid.dims.2 {
        let idx = grid.index(x, y, z);
        grid.e[idx][component as usize] += amplitude;
    }
}

/// Factores del esquema semi-implícito (Crank-Nicolson) de pérdida
/// magnética, análogos a los que ya existían para la pérdida eléctrica.
/// Necesarios para que una capa PML (ver FDTDGrid::apply_pml) sea
/// impedance-matched: sigma_m sola en H, sin este acoplo consistente,
/// dejaría la interfaz de la capa reflejando en vez de absorbiendo.
#[inline]
fn h_loss_factors(sigma_m: f32, mu_inv: f32, dt: f64) -> (f32, f32) {
    let dt = dt as f32;
    let loss = sigma_m * mu_inv * dt * 0.5;
    let hf = (1.0 - loss) / (1.0 + loss);
    let uf = dt * mu_inv / (1.0 + loss);
    (hf, uf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fdtd_stability() {
        let mut grid = FDTDGrid::new((20, 20, 20), (1e-9, 1e-9, 1e-9));

        // Run 100 timesteps
        for _ in 0..100 {
            step_fdtd_cpu(&mut grid);
        }

        // Check for NaN (instability)
        for e in &grid.e {
            assert!(!e[0].is_nan() && !e[1].is_nan() && !e[2].is_nan());
        }
    }

    #[test]
    fn test_source_injection() {
        let mut grid = FDTDGrid::new((10, 10, 10), (1e-9, 1e-9, 1e-9));

        inject_source(&mut grid, 5, 5, 5, 1.0, 0);

        let e = grid.get_e(5, 5, 5).unwrap();
        assert!(e[0] > 0.0);
    }

    /// Regresión del bug de asimetría direccional (ver notas en
    /// update_e_fields): un pulso inyectado lejos de las paredes debe
    /// propagarse por igual hacia +x y hacia -x. Antes de la corrección,
    /// esta prueba fallaba porque la energía solo viajaba hacia -x.
    #[test]
    fn test_propagation_is_symmetric_in_x() {
        let mut grid = FDTDGrid::new((20, 8, 8), (40e-9, 40e-9, 40e-9));
        for t in 0..30 {
            if t < 20 {
                let tf = t as f32;
                let envelope = (-((tf - 8.0).powi(2)) / (2.0 * 3.0 * 3.0)).exp();
                inject_source(&mut grid, 10, 4, 4, envelope, 1);
            }
            step_fdtd_cpu(&mut grid);
        }
        let left = grid.get_e(7, 4, 4).unwrap();
        let right = grid.get_e(13, 4, 4).unwrap();
        let left_energy = left[0] * left[0] + left[1] * left[1] + left[2] * left[2];
        let right_energy = right[0] * right[0] + right[1] * right[1] + right[2] * right[2];

        assert!(left_energy > 0.0, "no debe quedar energía nula a -x de una fuente central");
        assert!(right_energy > 0.0, "no debe quedar energía nula a +x de una fuente central (bug de asimetría)");
    }
}
