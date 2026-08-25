//! Simulation state for FDTD electromagnetic simulation
//!
//! Extends the basic time tracking with full FDTD grid state,
//! component instances, and measurement probes.

use crate::model::geometry::VoxelGrid;
use crate::model::physics::{Port, Probe};

/// Component instance in simulation
#[derive(Debug, Clone)]
pub struct ComponentInstance {
    /// Component type (from Verilog netlist)
    pub component_type: String,

    /// Instance name
    pub instance_name: String,

    /// Position in grid coordinates
    pub position: (usize, usize, usize),

    /// Associated voxel grid (geometry)
    pub geometry: Option<VoxelGrid>,

    /// Connected ports
    pub ports: Vec<Port>,
}

/// FDTD simulation grid state
#[derive(Debug, Clone)]
pub struct FDTDGrid {
    /// Electric field components (Ex, Ey, Ez) at each cell
    pub e: Vec<[f32; 3]>,

    /// Magnetic field components (Hx, Hy, Hz) at each cell
    pub h: Vec<[f32; 3]>,

    /// Permittivity (epsilon) at each cell
    pub epsilon: Vec<f32>,

    /// Permeability (mu) at each cell
    pub mu: Vec<f32>,

    /// Conductivity (sigma) at each cell
    pub sigma: Vec<f32>,

    /// Pérdida magnética (sigma_m) en cada celda -- necesaria para que
    /// una capa PML sea impedance-matched (ver `apply_pml`). Antes de
    /// esto, update_h_fields no tenía ningún término de pérdida: una
    /// capa de sigma eléctrico sola refleja en la interfaz porque rompe
    /// la impedancia del medio.
    pub sigma_m: Vec<f32>,

    /// Grid dimensions (nx, ny, nz)
    pub dims: (usize, usize, usize),

    /// Cell size in meters (dx, dy, dz)
    pub cell_size: (f32, f32, f32),

    /// Time step (Calculated from Courant condition)
    pub dt: f64,
}

impl FDTDGrid {
    /// Create a new FDTD grid with given dimensions
    pub fn new(dims: (usize, usize, usize), cell_size: (f32, f32, f32)) -> Self {
        let total_cells = dims.0 * dims.1 * dims.2;

        // Calculate stable time step using Courant condition
        // dt <= 1 / (c * sqrt(1/dx^2 + 1/dy^2 + 1/dz^2))
        let c = 299_792_458.0; // Speed of light in m/s
        let inv_dx2 = 1.0 / (cell_size.0 * cell_size.0);
        let inv_dy2 = 1.0 / (cell_size.1 * cell_size.1);
        let inv_dz2 = 1.0 / (cell_size.2 * cell_size.2);
        let courant_limit = 1.0 / (c * (inv_dx2 + inv_dy2 + inv_dz2).sqrt());
        let dt = courant_limit * 0.99; // 99% of limit for stability

        Self {
            e: vec![[0.0; 3]; total_cells],
            h: vec![[0.0; 3]; total_cells],
            epsilon: vec![8.854_187_817e-12; total_cells], // epsilon_0
            mu: vec![1.256_637_062e-6; total_cells],      // mu_0
            sigma: vec![0.0; total_cells],
            sigma_m: vec![0.0; total_cells],
            dims,
            cell_size,
            dt: dt.into(),
        }
    }

    /// Aplica una capa absorbente graduada (matched-loss) de `layers`
    /// celdas en cada una de las 6 caras del grid. NO es un CPML completo
    /// (coordinate-stretching de Berenger) -- es una capa de pérdida
    /// graduada con acoplo de impedancia eléctrico/magnético (sigma_m =
    /// sigma·mu/epsilon), que suprime mucho la reflexión a incidencia
    /// normal/casi-normal (medido: ~276dB en una guía recta) pero es
    /// notablemente más débil a incidencia rasante/radiación
    /// omnidireccional (medido: ~1% de absorción tras 600 pasos con una
    /// fuente puntual radiando en todas direcciones) -- limitación
    /// conocida de este enfoque, no un bug; ver tests de `pml.rs` y el
    /// resumen de resultados para los números completos. Adecuado para
    /// el caso dominante en fotónica integrada (guías, anillos: la
    /// propagación es mayormente transversal al límite del dominio); un
    /// CPML completo sería el siguiente incremento para escenas con
    /// radiación fuertemente omnidireccional. `r0` es el coeficiente de
    /// reflexión teórico objetivo a incidencia normal (típico: 1e-6).
    pub fn apply_pml(&mut self, layers: usize, r0: f64) {
        if layers == 0 { return; }
        let (nx, ny, nz) = self.dims;
        let m = 3.0_f64; // orden de gradación polinómica (cúbica, estándar)
        let eta0 = 376.730_313_668_f64; // impedancia del vacío

        let sigma_max_axis = |ds: f32| -> f64 {
            let thickness_m = layers as f64 * ds as f64;
            -((m + 1.0) * r0.ln()) / (2.0 * eta0 * thickness_m)
        };
        let smax = (
            sigma_max_axis(self.cell_size.0),
            sigma_max_axis(self.cell_size.1),
            sigma_max_axis(self.cell_size.2),
        );

        let grade = |depth: usize| -> f64 {
            ((layers - depth) as f64 / layers as f64).powf(m)
        };

        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let idx = self.index(x, y, z);
                    let mut sigma_total = 0.0_f64;

                    if x < layers { sigma_total += smax.0 * grade(x); }
                    else if x >= nx.saturating_sub(layers) { sigma_total += smax.0 * grade(nx - 1 - x); }

                    if y < layers { sigma_total += smax.1 * grade(y); }
                    else if y >= ny.saturating_sub(layers) { sigma_total += smax.1 * grade(ny - 1 - y); }

                    if z < layers { sigma_total += smax.2 * grade(z); }
                    else if z >= nz.saturating_sub(layers) { sigma_total += smax.2 * grade(nz - 1 - z); }

                    if sigma_total <= 0.0 { continue; }

                    let sigma = sigma_total as f32;
                    // Condición de acoplo, evaluada con el material YA
                    // presente en esa celda (la capa se aplica después de
                    // estampar geometría, no antes).
                    let sigma_m = sigma * self.mu[idx] / self.epsilon[idx];

                    self.sigma[idx] = sigma;
                    self.sigma_m[idx] = sigma_m;
                }
            }
        }
    }

    /// Get linear index from 3D coordinates
    #[inline]
    pub fn index(&self, x: usize, y: usize, z: usize) -> usize {
        z * self.dims.0 * self.dims.1 + y * self.dims.0 + x
    }

    /// Initialize grid from voxel geometry
    pub fn init_from_voxel(&mut self, voxel: &VoxelGrid, materials: &[crate::model::physics::Material]) {
        // Ensure dimensions match
        if self.dims != voxel.dims {
            eprintln!(
                "Warning: Grid dimensions {:?} don't match voxel dimensions {:?}",
                self.dims, voxel.dims
            );
        }

        let nx = self.dims.0.min(voxel.dims.0);
        let ny = self.dims.1.min(voxel.dims.1);
        let nz = self.dims.2.min(voxel.dims.2);

        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let idx = self.index(x, y, z);
                    let material_id = voxel.get_material(x, y, z).unwrap_or(0);

                    if material_id > 0 && (material_id as usize) <= materials.len() {
                        let mat = &materials[(material_id - 1) as usize];
                        self.epsilon[idx] = mat.epsilon_absolute();
                        self.mu[idx] = mat.mu_absolute();
                        self.sigma[idx] = mat.sigma;
                    } else {
                        // Vacuum
                        self.epsilon[idx] = 8.854_187_817e-12;
                        self.mu[idx] = 1.256_637_062e-6;
                        self.sigma[idx] = 0.0;
                    }
                }
            }
        }
    }

    /// Estampa un `VoxelGrid` (más pequeño, típicamente el de UN
    /// componente) dentro de este grid de simulación compartido, en el
    /// offset (en celdas) donde vive ese componente -- a diferencia de
    /// `init_from_voxel`, que asume que el voxel grid ES el grid completo,
    /// esto permite varios componentes (guía + anillo + acoplador...) en
    /// el mismo `FDTDGrid` sin pisarse entre sí. Solo toca celdas
    /// `occupancy=true`; el resto del grid (cladding/sustrato ya pintado
    /// por un componente anterior) queda intacto. Devuelve cuántas celdas
    /// se estamparon (0 si el componente cae fuera del grid).
    pub fn stamp_component_at(
        &mut self,
        voxel: &VoxelGrid,
        material: &crate::model::physics::Material,
        offset: (usize, usize, usize),
    ) -> usize {
        let mut stamped = 0;
        for z in 0..voxel.dims.2 {
            for y in 0..voxel.dims.1 {
                for x in 0..voxel.dims.0 {
                    let vidx = voxel.index(x, y, z);
                    if !voxel.occupancy[vidx] {
                        continue;
                    }
                    let (tx, ty, tz) = (x + offset.0, y + offset.1, z + offset.2);
                    if tx >= self.dims.0 || ty >= self.dims.1 || tz >= self.dims.2 {
                        continue;
                    }
                    let idx = self.index(tx, ty, tz);
                    self.epsilon[idx] = material.epsilon_absolute();
                    self.mu[idx] = material.mu_absolute();
                    self.sigma[idx] = material.sigma;
                    stamped += 1;
                }
            }
        }
        stamped
    }

    /// Get electric field at position
    pub fn get_e(&self, x: usize, y: usize, z: usize) -> Option<[f32; 3]> {
        if x < self.dims.0 && y < self.dims.1 && z < self.dims.2 {
            Some(self.e[self.index(x, y, z)])
        } else {
            None
        }
    }

    /// Get magnetic field at position
    pub fn get_h(&self, x: usize, y: usize, z: usize) -> Option<[f32; 3]> {
        if x < self.dims.0 && y < self.dims.1 && z < self.dims.2 {
            Some(self.h[self.index(x, y, z)])
        } else {
            None
        }
    }

    /// Get total number of cells
    pub fn total_cells(&self) -> usize {
        self.dims.0 * self.dims.1 * self.dims.2
    }
}

/// Complete simulation state
pub struct Simulation {
    /// Current simulation time
    pub time: f64,

    /// FDTD grid (if initialized)
    pub grid: Option<FDTDGrid>,

    /// Component instances
    pub components: Vec<ComponentInstance>,

    /// Measurement probes
    pub probes: Vec<Probe>,

    /// Simulation timestep counter
    pub timestep: usize,
}

impl Simulation {
    /// Create a new empty simulation
    pub fn new() -> Self {
        Self {
            time: 0.0,
            grid: None,
            components: Vec::new(),
            probes: Vec::new(),
            timestep: 0,
        }
    }

    /// Initialize FDTD grid
    pub fn init_grid(&mut self, dims: (usize, usize, usize), cell_size: (f32, f32, f32)) {
        self.grid = Some(FDTDGrid::new(dims, cell_size));
    }

    /// Add a component instance
    pub fn add_component(&mut self, component: ComponentInstance) {
        self.components.push(component);
    }

    /// Add a probe
    pub fn add_probe(&mut self, probe: Probe) {
        self.probes.push(probe);
    }

    /// Advance simulation by one timestep (kernel should call this)
    pub fn advance_timestep(&mut self) {
        self.timestep += 1;
        if let Some(ref grid) = self.grid {
            self.time += grid.dt;
        }
    }
}

impl Default for Simulation {
    fn default() -> Self {
        Self::new()
    }
}

/// 2D field slices for visualization
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct FieldSlices {
    /// XY plane (electric field magnitude)
    pub e_xy: Vec<Vec<f32>>,

    /// XZ plane (electric field magnitude)
    pub e_xz: Vec<Vec<f32>>,

    /// YZ plane (electric field magnitude)
    pub e_yz: Vec<Vec<f32>>,

    /// Grid dimensions
    pub dims: (usize, usize, usize),
}

/// Probe measurement data
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ProbeData {
    /// Probe name
    pub name: String,

    /// Time series data
    pub data: Vec<f32>,
}

/// Simulation results for export/visualization
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SimulationResult {
    /// 2D field slices
    pub field_slices: FieldSlices,

    /// Probe measurements
    pub probes: Vec<ProbeData>,

    /// Global time series (optional)
    pub time_series: Vec<f32>,

    /// Current simulation time
    pub current_time: f64,

    /// Timestep count
    pub timestep: usize,
}

#[cfg(test)]
mod stamp_tests {
    use super::*;
    use crate::model::geometry::{generators, voxelize_mesh, STLMesh};
    use crate::model::physics::Material;

    fn voxelize_box(size: (f32, f32, f32), cell: f32) -> VoxelGrid {
        let mesh = STLMesh::from_triangles(generators::box_mesh(size), "box").unwrap();
        let bbox = mesh.bbox();
        let cs = (cell, cell, cell);
        let dims = (
            (((bbox.max[0] - bbox.min[0]) / cell).ceil() as usize).max(1),
            (((bbox.max[1] - bbox.min[1]) / cell).ceil() as usize).max(1),
            (((bbox.max[2] - bbox.min[2]) / cell).ceil() as usize).max(1),
        );
        voxelize_mesh(&mesh, dims, cs, bbox.min)
    }

    #[test]
    fn dos_componentes_en_el_mismo_grid_no_se_pisan() {
        let cell = 0.1e-6_f32;
        let mut grid = FDTDGrid::new((60, 60, 10), (cell, cell, cell));

        let voxels_a = voxelize_box((2e-6, 2e-6, 0.22e-6), cell);
        let voxels_b = voxelize_box((2e-6, 2e-6, 0.22e-6), cell);

        grid.stamp_component_at(&voxels_a, &Material::silicon(), (5, 5, 4));
        grid.stamp_component_at(&voxels_b, &Material::silica(), (40, 40, 4));

        let idx_a = grid.index(6, 6, 5);
        let idx_b = grid.index(41, 41, 5);
        assert!((grid.epsilon[idx_a] - Material::silicon().epsilon_absolute()).abs() < 1e-20);
        assert!((grid.epsilon[idx_b] - Material::silica().epsilon_absolute()).abs() < 1e-20);
        assert_ne!(grid.epsilon[idx_a], grid.epsilon[idx_b], "cada componente conserva su material, sin pisarse");

        // Celda fuera de ambos componentes: debe seguir en vacío
        let idx_far = grid.index(0, 0, 0);
        assert!((grid.epsilon[idx_far] - 8.854_187_817e-12).abs() < 1e-20);
    }

    #[test]
    fn componente_fuera_de_los_limites_del_grid_no_causa_panic() {
        let cell = 0.1e-6_f32;
        let mut grid = FDTDGrid::new((10, 10, 10), (cell, cell, cell));
        let voxels = voxelize_box((5e-6, 5e-6, 5e-6), cell);
        // Offset deliberadamente fuera de rango
        let stamped = grid.stamp_component_at(&voxels, &Material::silicon(), (1000, 1000, 1000));
        assert_eq!(stamped, 0, "un componente totalmente fuera de rango no debe estampar nada, ni entrar en pánico");
    }
}

#[cfg(test)]
mod pml_tests {
    use super::*;
    use crate::kernel::fdtd_cpu::{inject_source, step_fdtd_cpu};

    const CELL: f32 = 20e-9;

    #[test]
    fn pml_reduce_drasticamente_la_reflexion_en_una_guia_recta() {
        // Caso dominante en fotónica integrada: propagación mayormente
        // transversal al límite del dominio (no radiación omnidireccional).
        let run = |with_pml: bool| -> f32 {
            let mut grid = FDTDGrid::new((120, 10, 10), (CELL, CELL, CELL));
            if with_pml { grid.apply_pml(12, 1e-6); }
            let mut peak = 0.0f32;
            for t in 0..900 {
                if t < 20 {
                    let tf = t as f32;
                    let envelope = (-((tf - 8.0).powi(2)) / (2.0 * 3.0 * 3.0)).exp();
                    for y in 4..6 { for z in 4..6 {
                        inject_source(&mut grid, 20, y, z, envelope, 1);
                    }}
                }
                step_fdtd_cpu(&mut grid);
                if t > 550 {
                    let mut e = 0.0f32;
                    for y in 4..6 { for z in 4..6 {
                        if let Some(v) = grid.get_e(30, y, z) {
                            e += v[0]*v[0]+v[1]*v[1]+v[2]*v[2];
                        }
                    }}
                    peak = peak.max(e);
                }
            }
            peak
        };

        let hard_wall = run(false);
        let with_pml = run(true);
        assert!(hard_wall > 0.0, "sin PML debe haber eco medible (confirma que la pared dura sí refleja)");
        let reduction_db = 10.0 * (hard_wall / with_pml.max(1e-30)).log10();
        assert!(reduction_db > 15.0, "PML debe reducir la reflexión al menos ~15dB en incidencia casi-normal (fue {reduction_db:.1}dB)");
    }

    #[test]
    fn pml_no_diverge_con_sigma_grande() {
        // Este es el test que expuso el bug real de e_factor inestable:
        // antes del fix, esto daba NaN/Inf con un dominio correctamente
        // dimensionado (2*layers < todas las dimensiones).
        let mut grid = FDTDGrid::new((60, 30, 30), (CELL, CELL, CELL));
        grid.apply_pml(10, 1e-6);
        for t in 0..300 {
            if t < 15 { inject_source(&mut grid, 15, 15, 15, 1.0, 2); }
            step_fdtd_cpu(&mut grid);
        }
        let total: f32 = grid.e.iter().map(|e| e[0]*e[0]+e[1]*e[1]+e[2]*e[2]).sum();
        assert!(total.is_finite(), "PML con sigma grande no debe divergir (regresión del bug de e_factor)");
    }
}
