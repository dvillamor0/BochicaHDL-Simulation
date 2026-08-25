//! Emulación en CPU del algoritmo GPU (tiling por workgroup + halo) --
//! el MISMO algoritmo que describen update_h_optimized.wgsl /
//! update_e_optimized.wgsl, pero ejecutado con bucles de Rust en vez de
//! hilos de GPU. Esto permite probar la lógica de indexado del tiling
//! (la parte de mayor riesgo, la que no pude compilar/ejecutar en GPU)
//! contra el motor de referencia YA VALIDADO (fdtd.rs), antes de confiar
//! en la traducción a WGSL.
//!
//! Si esto coincide con el resultado de referencia, la traducción 1:1 a
//! WGSL tiene mucho menos riesgo: el algoritmo en sí ya se probó, lo
//! único que queda sin verificar es la sintaxis/semántica exacta de
//! WGSL, no la lógica.

use crate::model::simulation::FDTDGrid;

const TX: usize = 8;
const TY: usize = 8;
const TZ: usize = 4;
const SX: usize = TX + 2;
const SY: usize = TY + 2;
const SZ: usize = TZ + 2;

#[inline]
fn tile_index(lx: usize, ly: usize, lz: usize) -> usize {
    lz * SX * SY + ly * SX + lx
}

fn h_loss_factors(sigma_m: f32, mu_inv: f32, dt: f32) -> (f32, f32) {
    let loss = sigma_m * mu_inv * dt * 0.5;
    ((1.0 - loss) / (1.0 + loss), dt * mu_inv / (1.0 + loss))
}

fn e_loss_factors(sigma: f32, eps_inv: f32, dt: f32) -> (f32, f32) {
    let loss = sigma * eps_inv * dt * 0.5;
    ((1.0 - loss) / (1.0 + loss), dt * eps_inv / (1.0 + loss))
}

/// Igual que update_h_optimized.wgsl: por cada "workgroup" (bloque de
/// TXxTYxTZ celdas), carga un tile local de E con halo de 1, y calcula
/// H para todas las celdas del bloque leyendo SOLO del tile local.
pub fn update_h_fields_tiled(grid: &mut FDTDGrid) {
    let (nx, ny, nz) = grid.dims;
    let (dx, dy, dz) = grid.cell_size;
    let dt = grid.dt as f32;

    let n_wg_x = nx.div_ceil(TX);
    let n_wg_y = ny.div_ceil(TY);
    let n_wg_z = nz.div_ceil(TZ);

    let mut tile_e = vec![[0.0f32; 3]; SX * SY * SZ];

    for wgz in 0..n_wg_z {
        for wgy in 0..n_wg_y {
            for wgx in 0..n_wg_x {
                // Origen del tile en coordenadas globales (con halo -1,
                // igual que `origin` en el WGSL).
                let ox = wgx as isize * TX as isize - 1;
                let oy = wgy as isize * TY as isize - 1;
                let oz = wgz as isize * TZ as isize - 1;

                // Carga cooperativa del tile (equivalente al bucle de
                // carga del shader, aquí simplemente todo de una vez ya
                // que no hay hilos reales).
                for lz in 0..SZ {
                    for ly in 0..SY {
                        for lx in 0..SX {
                            let gx = ox + lx as isize;
                            let gy = oy + ly as isize;
                            let gz = oz + lz as isize;
                            let value = if gx >= 0 && gy >= 0 && gz >= 0
                                && (gx as usize) < nx && (gy as usize) < ny && (gz as usize) < nz
                            {
                                grid.e[grid.index(gx as usize, gy as usize, gz as usize)]
                            } else {
                                [0.0; 3]
                            };
                            tile_e[tile_index(lx, ly, lz)] = value;
                        }
                    }
                }

                // Calcular H para cada celda de este workgroup usando
                // SOLO el tile local (igual que cada hilo del shader).
                for lidz in 0..TZ {
                    for lidy in 0..TY {
                        for lidx in 0..TX {
                            let x = wgx * TX + lidx;
                            let y = wgy * TY + lidy;
                            let z = wgz * TZ + lidz;
                            if x >= nx || y >= ny || z >= nz {
                                continue;
                            }

                            let lx = lidx + 1;
                            let ly = lidy + 1;
                            let lz = lidz + 1;
                            let e_c = tile_e[tile_index(lx, ly, lz)];

                            let idx = grid.index(x, y, z);
                            let mu_inv = 1.0 / grid.mu[idx];
                            let (hf, uf) = h_loss_factors(grid.sigma_m[idx], mu_inv, dt);

                            let mut h_out = grid.h[idx];

                            if z < nz - 1 && y < ny - 1 {
                                let e_y = tile_e[tile_index(lx, ly + 1, lz)];
                                let e_z = tile_e[tile_index(lx, ly, lz + 1)];
                                let d_ez_dy = (e_y[2] - e_c[2]) / dy;
                                let d_ey_dz = (e_z[1] - e_c[1]) / dz;
                                h_out[0] = hf * h_out[0] - uf * (d_ez_dy - d_ey_dz);
                            }
                            if z < nz - 1 && x < nx - 1 {
                                let e_x = tile_e[tile_index(lx + 1, ly, lz)];
                                let e_z = tile_e[tile_index(lx, ly, lz + 1)];
                                let d_ex_dz = (e_z[0] - e_c[0]) / dz;
                                let d_ez_dx = (e_x[2] - e_c[2]) / dx;
                                h_out[1] = hf * h_out[1] - uf * (d_ex_dz - d_ez_dx);
                            }
                            if y < ny - 1 && x < nx - 1 {
                                let e_x = tile_e[tile_index(lx + 1, ly, lz)];
                                let e_y = tile_e[tile_index(lx, ly + 1, lz)];
                                let d_ey_dx = (e_x[1] - e_c[1]) / dx;
                                let d_ex_dy = (e_y[0] - e_c[0]) / dy;
                                h_out[2] = hf * h_out[2] - uf * (d_ey_dx - d_ex_dy);
                            }

                            grid.h[idx] = h_out;
                        }
                    }
                }
            }
        }
    }
}

/// Igual que update_e_optimized.wgsl: tile local de H con halo,
/// diferencias hacia atrás.
pub fn update_e_fields_tiled(grid: &mut FDTDGrid) {
    let (nx, ny, nz) = grid.dims;
    let (dx, dy, dz) = grid.cell_size;
    let dt = grid.dt as f32;

    let n_wg_x = nx.div_ceil(TX);
    let n_wg_y = ny.div_ceil(TY);
    let n_wg_z = nz.div_ceil(TZ);

    let mut tile_h = vec![[0.0f32; 3]; SX * SY * SZ];

    for wgz in 0..n_wg_z {
        for wgy in 0..n_wg_y {
            for wgx in 0..n_wg_x {
                let ox = wgx as isize * TX as isize - 1;
                let oy = wgy as isize * TY as isize - 1;
                let oz = wgz as isize * TZ as isize - 1;

                for lz in 0..SZ {
                    for ly in 0..SY {
                        for lx in 0..SX {
                            let gx = ox + lx as isize;
                            let gy = oy + ly as isize;
                            let gz = oz + lz as isize;
                            let value = if gx >= 0 && gy >= 0 && gz >= 0
                                && (gx as usize) < nx && (gy as usize) < ny && (gz as usize) < nz
                            {
                                grid.h[grid.index(gx as usize, gy as usize, gz as usize)]
                            } else {
                                [0.0; 3]
                            };
                            tile_h[tile_index(lx, ly, lz)] = value;
                        }
                    }
                }

                for lidz in 0..TZ {
                    for lidy in 0..TY {
                        for lidx in 0..TX {
                            let x = wgx * TX + lidx;
                            let y = wgy * TY + lidy;
                            let z = wgz * TZ + lidz;
                            if x >= nx || y >= ny || z >= nz {
                                continue;
                            }

                            let lx = lidx + 1;
                            let ly = lidy + 1;
                            let lz = lidz + 1;
                            let h_c = tile_h[tile_index(lx, ly, lz)];

                            let idx = grid.index(x, y, z);
                            let eps_inv = 1.0 / grid.epsilon[idx];
                            let (ef, hf) = e_loss_factors(grid.sigma[idx], eps_inv, dt);

                            let mut e_out = grid.e[idx];

                            if z >= 1 && y >= 1 && x >= 1 && x < nx - 1 {
                                let h_ym = tile_h[tile_index(lx, ly - 1, lz)];
                                let h_zm = tile_h[tile_index(lx, ly, lz - 1)];
                                let d_hz_dy = (h_c[2] - h_ym[2]) / dy;
                                let d_hy_dz = (h_c[1] - h_zm[1]) / dz;
                                e_out[0] = ef * e_out[0] + hf * (d_hz_dy - d_hy_dz);
                            }
                            if z >= 1 && y >= 1 && y < ny - 1 && x >= 1 {
                                let h_xm = tile_h[tile_index(lx - 1, ly, lz)];
                                let h_zm = tile_h[tile_index(lx, ly, lz - 1)];
                                let d_hx_dz = (h_c[0] - h_zm[0]) / dz;
                                let d_hz_dx = (h_c[2] - h_xm[2]) / dx;
                                e_out[1] = ef * e_out[1] + hf * (d_hx_dz - d_hz_dx);
                            }
                            if z >= 1 && z < nz - 1 && y >= 1 && x >= 1 {
                                let h_xm = tile_h[tile_index(lx - 1, ly, lz)];
                                let h_ym = tile_h[tile_index(lx, ly - 1, lz)];
                                let d_hy_dx = (h_c[1] - h_xm[1]) / dx;
                                let d_hx_dy = (h_c[0] - h_ym[0]) / dy;
                                e_out[2] = ef * e_out[2] + hf * (d_hy_dx - d_hx_dy);
                            }

                            grid.e[idx] = e_out;
                        }
                    }
                }
            }
        }
    }
}

pub fn step_fdtd_tiled(grid: &mut FDTDGrid) {
    update_h_fields_tiled(grid);
    update_e_fields_tiled(grid);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::fdtd_cpu::{inject_source, step_fdtd_cpu};
    use crate::model::physics::Material;

    fn assert_grids_match(a: &FDTDGrid, b: &FDTDGrid, tol: f32, label: &str) {
        assert_eq!(a.dims, b.dims);
        let mut max_diff_e = 0.0f32;
        let mut max_diff_h = 0.0f32;
        for i in 0..a.e.len() {
            for c in 0..3 {
                max_diff_e = max_diff_e.max((a.e[i][c] - b.e[i][c]).abs());
                max_diff_h = max_diff_h.max((a.h[i][c] - b.h[i][c]).abs());
            }
        }
        eprintln!("--- {label}: max|dE|={max_diff_e:e}, max|dH|={max_diff_h:e} ---");
        assert!(max_diff_e < tol, "{label}: E difiere mas de la tolerancia (max={max_diff_e:e})");
        assert!(max_diff_h < tol, "{label}: H difiere mas de la tolerancia (max={max_diff_h:e})");
    }

    /// El test mas importante de esta ronda: prueba que el algoritmo de
    /// tiling por workgroup (la logica que se traduce a
    /// update_h_optimized.wgsl / update_e_optimized.wgsl) da EXACTAMENTE
    /// el mismo resultado, celda por celda, que step_fdtd_cpu ya
    /// validado. No se pudo compilar/ejecutar WGSL real en el entorno
    /// donde se escribio esto (sin GPU); esta es la validacion
    /// alternativa: probar el MISMO algoritmo en CPU antes de confiar en
    /// la traduccion 1:1 a WGSL.
    #[test]
    fn tiling_coincide_con_referencia_dimensiones_no_multiplo_de_tile() {
        let dims = (37usize, 21usize, 11usize);
        let cell = 30e-9f32;
        let mut grid_ref = FDTDGrid::new(dims, (cell, cell, cell));
        let mut grid_tiled = FDTDGrid::new(dims, (cell, cell, cell));

        for t in 0..40 {
            if t < 10 {
                let env = (-((t as f32 - 4.0).powi(2)) / (2.0 * 2.0 * 2.0)).exp();
                inject_source(&mut grid_ref, 15, 10, 5, env, 1);
                inject_source(&mut grid_tiled, 15, 10, 5, env, 1);
            }
            step_fdtd_cpu(&mut grid_ref);
            step_fdtd_tiled(&mut grid_tiled);
        }
        assert_grids_match(&grid_ref, &grid_tiled, 1e-6, "vacio, dims no multiplo de tile");
    }

    #[test]
    fn tiling_coincide_con_referencia_con_pml_activo() {
        // El caso mas exigente: sigma/sigma_m grandes en celdas de
        // borde, donde ademas los tiles son necesariamente parciales.
        let dims = (40usize, 40usize, 20usize);
        let cell = 30e-9f32;
        let mut grid_ref = FDTDGrid::new(dims, (cell, cell, cell));
        grid_ref.apply_pml(8, 1e-6);
        let mut grid_tiled = FDTDGrid::new(dims, (cell, cell, cell));
        grid_tiled.apply_pml(8, 1e-6);

        for t in 0..80 {
            if t < 15 {
                let env = (-((t as f32 - 6.0).powi(2)) / (2.0 * 3.0 * 3.0)).exp();
                inject_source(&mut grid_ref, 20, 20, 10, env, 2);
                inject_source(&mut grid_tiled, 20, 20, 10, env, 2);
            }
            step_fdtd_cpu(&mut grid_ref);
            step_fdtd_tiled(&mut grid_tiled);
        }
        assert_grids_match(&grid_ref, &grid_tiled, 1e-6, "con PML activo");
    }

    #[test]
    fn tiling_coincide_con_referencia_con_guia_de_onda_real() {
        let dims = (50usize, 20usize, 20usize);
        let cell = 40e-9f32;
        let mut grid_ref = FDTDGrid::new(dims, (cell, cell, cell));
        let mut grid_tiled = FDTDGrid::new(dims, (cell, cell, cell));

        let core = Material::silicon();
        let cladding = Material::silica();
        for x in 0..dims.0 {
            for y in 0..dims.1 {
                for z in 0..dims.2 {
                    let idx = grid_ref.index(x, y, z);
                    let (eps, mu) = if (8..10).contains(&y) && (8..10).contains(&z) {
                        (core.epsilon_absolute(), core.mu_absolute())
                    } else {
                        (cladding.epsilon_absolute(), cladding.mu_absolute())
                    };
                    grid_ref.epsilon[idx] = eps; grid_ref.mu[idx] = mu;
                    grid_tiled.epsilon[idx] = eps; grid_tiled.mu[idx] = mu;
                }
            }
        }
        for t in 0..60 {
            if t < 15 {
                let env = (-((t as f32 - 6.0).powi(2)) / (2.0 * 3.0 * 3.0)).exp();
                inject_source(&mut grid_ref, 5, 9, 9, env, 1);
                inject_source(&mut grid_tiled, 5, 9, 9, env, 1);
            }
            step_fdtd_cpu(&mut grid_ref);
            step_fdtd_tiled(&mut grid_tiled);
        }
        assert_grids_match(&grid_ref, &grid_tiled, 1e-6, "guia de onda real (Si/SiO2)");
    }
}
