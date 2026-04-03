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
            dims,
            cell_size,
            dt: dt.into(),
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
