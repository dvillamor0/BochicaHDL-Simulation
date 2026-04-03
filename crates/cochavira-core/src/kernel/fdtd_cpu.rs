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
    // H = H - (dt/mu) * curl(E)
    update_h_fields(grid, dt);

    // Full-step update for E fields (from H field curls)
    // E = E + (dt/epsilon) * curl(H) - (sigma/epsilon) * E
    update_e_fields(grid, dt);

    // Advance time
    grid.time += dt;
}

/// Update magnetic field components (H)
///
/// Uses central differences on Yee grid
fn update_h_fields(grid: &mut FDTDGrid, dt: f64) {
    let (nx, ny, nz) = grid.dims;

    // Update Hx: Hx -= (dt/mu) * (dEz/dy - dEy/dz)
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx {
                let idx = grid.index(x, y, z);
                let idx_y = grid.index(x, y + 1, z);
                let idx_z = grid.index(x, y, z + 1);

                let d_ez_dy = grid.e[idx_y][2] - grid.e[idx][2];
                let d_ey_dz = grid.e[idx_z][1] - grid.e[idx][1];

                let mu_inv = 1.0 / grid.mu[idx];
                grid.h[idx][0] -= (dt as f32) * mu_inv * (d_ez_dy - d_ey_dz);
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

                let d_ex_dz = grid.e[idx_z][0] - grid.e[idx][0];
                let d_ez_dx = grid.e[idx_x][2] - grid.e[idx][2];

                let mu_inv = 1.0 / grid.mu[idx];
                grid.h[idx][1] -= (dt as f32) * mu_inv * (d_ex_dz - d_ez_dx);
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

                let d_ey_dx = grid.e[idx_x][1] - grid.e[idx][1];
                let d_ex_dy = grid.e[idx_y][0] - grid.e[idx][0];

                let mu_inv = 1.0 / grid.mu[idx];
                grid.h[idx][2] -= (dt as f32) * mu_inv * (d_ey_dx - d_ex_dy);
            }
        }
    }
}

/// Update electric field components (E)
///
/// Includes conductivity term for lossy materials
fn update_e_fields(grid: &mut FDTDGrid, dt: f64) {
    let (nx, ny, nz) = grid.dims;

    // Update Ex: Ex += (dt/epsilon) * curl(H) - (sigma/epsilon) * Ex
    for z in 0..nz {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_y = grid.index(x, y + 1, z);
                let idx_z = if z > 0 { grid.index(x, y, z - 1) } else { continue };

                let d_hz_dy = grid.h[idx_y][2] - grid.h[idx][2];
                let d_hy_dz = grid.h[idx][2] - grid.h[idx_z][2];

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];

                // Conductivity term (lossy material)
                let e_factor = 1.0 - (sigma * eps_inv * dt as f32) * 0.5;
                let h_factor = (dt as f32) * eps_inv / (1.0 + (sigma * eps_inv * dt as f32) * 0.5);

                grid.e[idx][0] = e_factor * grid.e[idx][0] + h_factor * (d_hz_dy - d_hy_dz);
            }
        }
    }

    // Update Ey
    for z in 0..nz {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_x = grid.index(x + 1, y, z);
                let idx_z = if z > 0 { grid.index(x, y, z - 1) } else { continue };

                let d_hx_dz = grid.h[idx][0] - grid.h[idx_z][0];
                let d_hz_dx = grid.h[idx_x][2] - grid.h[idx][2];

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];

                let e_factor = 1.0 - (sigma * eps_inv * dt as f32) * 0.5;
                let h_factor = (dt as f32) * eps_inv / (1.0 + (sigma * eps_inv * dt as f32) * 0.5);

                grid.e[idx][1] = e_factor * grid.e[idx][1] + h_factor * (d_hx_dz - d_hz_dx);
            }
        }
    }

    // Update Ez
    for z in 0..nz {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let idx = grid.index(x, y, z);
                let idx_x = grid.index(x + 1, y, z);
                let idx_y = grid.index(x, y + 1, z);

                let d_hy_dx = grid.h[idx_x][1] - grid.h[idx][1];
                let d_hx_dy = grid.h[idx_y][0] - grid.h[idx][0];

                let eps_inv = 1.0 / grid.epsilon[idx];
                let sigma = grid.sigma[idx];

                let e_factor = 1.0 - (sigma * eps_inv * dt as f32) * 0.5;
                let h_factor = (dt as f32) * eps_inv / (1.0 + (sigma * eps_inv * dt as f32) * 0.5);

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
}
