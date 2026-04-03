use super::Kernel;
use super::syscall::*;
use crate::model::simulation::Simulation;
use crate::model::simulation::{FieldSlices, ProbeData, SimulationResult};

pub(crate) struct KernelRouter {
    kernel: Kernel,
    backend_type: crate::api::BackendType,
}

impl KernelRouter {
    pub fn new_gpu() -> Result<Self, crate::api::GpuError> {
        Ok(Self {
            kernel: Kernel::new_gpu()?,
            backend_type: crate::api::BackendType::Gpu,
        })
    }

    pub fn new_cpu() -> Self {
        Self {
            kernel: Kernel::new_cpu(),
            backend_type: crate::api::BackendType::Cpu,
        }
    }

    pub fn handle(
        &mut self,
        sim: &mut Simulation,
        req: EngineRequest,
    ) -> EngineResponse {
        match req {
            EngineRequest::GetDeviceName => {
                EngineResponse::DeviceName(self.kernel.device_name().to_string())
            }
            EngineRequest::StepSimulation => {
                self.kernel.step(sim);
                EngineResponse::Ok
            }
            EngineRequest::AnalyzeSv(source) => {
                match crate::hdl::analyze_sv(&source) {
                    Ok(res) => {
                        let tokens = res.tokens.into_iter().map(|t| {
                            crate::api::SemanticToken {
                                kind: t.kind.to_string(),
                                span: (t.span.0, t.span.1),
                            }
                        }).collect();

                        EngineResponse::Semantic(
                            crate::api::SemanticResult { tokens }
                        )
                    }
                    Err(e) => EngineResponse::Error(format!("Analysis failed: {}", e)),
                }
            }
            EngineRequest::InitFDTDGrid { dims, cell_size } => {
                sim.init_grid(dims, cell_size);
                EngineResponse::Ok
            }
            EngineRequest::RunFDTDSteps { num_steps } => {
                for _ in 0..num_steps {
                    self.kernel.step(sim);
                    sim.advance_timestep();
                    
                    // Record probes at each step
                    record_probes(sim);
                }
                EngineResponse::Ok
            }
            EngineRequest::GetSimulationResults => {
                let results = extract_results(sim);
                EngineResponse::SimulationResults(results)
            }
            EngineRequest::LoadFDTDGModel(_path) => {
                // TODO: Implement model loading and geometry initialization
                EngineResponse::NotSupported
            }
            EngineRequest::AddProbe { name, position } => {
                use crate::model::physics::Probe;
                let probe = Probe::electric(&name, position);
                sim.add_probe(probe);
                EngineResponse::Ok
            }
            EngineRequest::ResetSimulation => {
                reset_simulation(sim);
                EngineResponse::Ok
            }
            EngineRequest::SelectBackend { backend } => {
                match backend {
                    crate::api::BackendType::Gpu => {
                        match Kernel::new_gpu() {
                            Ok(kernel) => {
                                self.kernel = kernel;
                                self.backend_type = crate::api::BackendType::Gpu;
                                EngineResponse::Ok
                            }
                            Err(e) => EngineResponse::Error(format!("GPU backend failed: {}", e)),
                        }
                    }
                    crate::api::BackendType::Cpu => {
                        self.kernel = Kernel::new_cpu();
                        self.backend_type = crate::api::BackendType::Cpu;
                        EngineResponse::Ok
                    }
                }
            }
        }
    }
}

/// Record probe measurements at current timestep (kernel responsibility)
fn record_probes(sim: &mut Simulation) {
    if let Some(ref grid) = sim.grid {
        for probe in &mut sim.probes {
            let (x, y, z) = probe.position;
            if let Some(e_field) = grid.get_e(x, y, z) {
                let magnitude = (e_field[0].powi(2) + e_field[1].powi(2) + e_field[2].powi(2)).sqrt();
                probe.record(magnitude);
            }
        }
    }
}

/// Extract simulation results for serialization (kernel responsibility)
fn extract_results(sim: &Simulation) -> SimulationResult {
    let field_slices = if let Some(ref grid) = sim.grid {
        let mid_x = grid.dims.0 / 2;
        let mid_y = grid.dims.1 / 2;
        let mid_z = grid.dims.2 / 2;

        let mut e_xy = Vec::new();
        let mut e_xz = Vec::new();
        let mut e_yz = Vec::new();

        // XY slice at z=mid_z
        for y in 0..grid.dims.1 {
            let mut row = Vec::new();
            for x in 0..grid.dims.0 {
                if let Some(e) = grid.get_e(x, y, mid_z) {
                    let mag = (e[0].powi(2) + e[1].powi(2) + e[2].powi(2)).sqrt();
                    row.push(mag);
                }
            }
            e_xy.push(row);
        }

        // XZ slice at y=mid_y
        for z in 0..grid.dims.2 {
            let mut row = Vec::new();
            for x in 0..grid.dims.0 {
                if let Some(e) = grid.get_e(x, mid_y, z) {
                    let mag = (e[0].powi(2) + e[1].powi(2) + e[2].powi(2)).sqrt();
                    row.push(mag);
                }
            }
            e_xz.push(row);
        }

        // YZ slice at x=mid_x
        for z in 0..grid.dims.2 {
            let mut row = Vec::new();
            for y in 0..grid.dims.1 {
                if let Some(e) = grid.get_e(mid_x, y, z) {
                    let mag = (e[0].powi(2) + e[1].powi(2) + e[2].powi(2)).sqrt();
                    row.push(mag);
                }
            }
            e_yz.push(row);
        }

        FieldSlices {
            e_xy,
            e_xz,
            e_yz,
            dims: (grid.dims.0, grid.dims.1, grid.dims.2),
        }
    } else {
        FieldSlices::default()
    };

    let probe_data: Vec<ProbeData> = sim
        .probes
        .iter()
        .map(|p| ProbeData {
            name: p.name.clone(),
            data: p.get_data().to_vec(),
        })
        .collect();

    SimulationResult {
        field_slices,
        probes: probe_data,
        time_series: vec![],
        current_time: sim.time,
        timestep: sim.timestep,
    }
}

/// Reset simulation state (kernel responsibility)
fn reset_simulation(sim: &mut Simulation) {
    sim.time = 0.0;
    sim.timestep = 0;

    if let Some(ref mut grid) = sim.grid {
        grid.e.fill([0.0; 3]);
        grid.h.fill([0.0; 3]);
    }

    for probe in &mut sim.probes {
        probe.clear();
    }
}
