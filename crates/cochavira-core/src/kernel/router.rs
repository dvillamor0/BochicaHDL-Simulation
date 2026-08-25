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
            EngineRequest::LoadFDTDGModel(path) => {
                load_fdtdg_model(sim, &path)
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

/// Carga un modelo .fdtg, resuelve su geometría (STL importado, primitiva,
/// o generada por regla -- ver GeometrySource::resolve_mesh) y la estampa
/// en el grid de simulación ya inicializado. Cierra el TODO que dejaba
/// LoadFDTDGModel sin implementar: hasta ahora `ComponentInstance.geometry`
/// existía en el tipo pero nada lo llenaba ni lo aplicaba al grid real.
fn load_fdtdg_model(sim: &mut Simulation, path: &str) -> EngineResponse {
    use crate::model::simulation::ComponentInstance;

    let Some(grid) = sim.grid.as_ref() else {
        return EngineResponse::Error(
            "no se puede cargar un modelo antes de inicializar el grid FDTD (llama InitFDTDGrid primero)".to_string(),
        );
    };
    let cell_size = grid.cell_size;
    let dims = grid.dims;

    let model = match crate::model::physics::FDTDGModel::from_json(std::path::Path::new(path)) {
        Ok(m) => m,
        Err(e) => return EngineResponse::Error(format!("no se pudo cargar el modelo '{path}': {e}")),
    };

    let mesh = match model.geometry.source.resolve_mesh() {
        Ok(m) => m,
        Err(e) => return EngineResponse::Error(format!("no se pudo resolver la geometría de '{path}': {e}")),
    };

    let Some(material) = model.get_material(&model.geometry.material) else {
        return EngineResponse::Error(format!(
            "el modelo '{path}' referencia el material '{}' pero no está definido en su lista de materiales",
            model.geometry.material
        ));
    };

    let bbox = mesh.bbox();
    let voxel_dims = (
        (((bbox.max[0] - bbox.min[0]) / cell_size.0).ceil() as usize).max(1),
        (((bbox.max[1] - bbox.min[1]) / cell_size.1).ceil() as usize).max(1),
        (((bbox.max[2] - bbox.min[2]) / cell_size.2).ceil() as usize).max(1),
    );
    let voxels = crate::model::geometry::voxelize_mesh(&mesh, voxel_dims, cell_size, bbox.min);

    // Sin una etapa de layout automático todavía (pendiente, ver plan de
    // arquitectura), un modelo cargado individualmente se centra en el
    // grid -- suficiente para inspeccionar/simular un componente aislado
    // como se prueba en los tests; el posicionamiento explícito por
    // instancia llega con el pipeline de elaboración multi-componente.
    let offset = (
        dims.0.saturating_sub(voxel_dims.0) / 2,
        dims.1.saturating_sub(voxel_dims.1) / 2,
        dims.2.saturating_sub(voxel_dims.2) / 2,
    );

    let stamped = sim.grid.as_mut().unwrap().stamp_component_at(&voxels, material, offset);
    if stamped == 0 {
        return EngineResponse::Error(format!(
            "el modelo '{path}' no cabe en el grid actual ({}x{}x{} celdas necesarias vs {}x{}x{} disponibles)",
            voxel_dims.0, voxel_dims.1, voxel_dims.2, dims.0, dims.1, dims.2
        ));
    }

    sim.add_component(ComponentInstance {
        component_type: model.name.clone(),
        instance_name: model.name.clone(),
        position: offset,
        geometry: Some(voxels),
        ports: model.ports.clone(),
    });

    EngineResponse::Ok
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
