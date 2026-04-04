#[derive(Debug)]
pub enum EngineRequest {
    GetDeviceName,
    StepSimulation,
    AnalyzeSv(String),
    
    // FDTD simulation requests
    InitFDTDGrid {
        dims: (usize, usize, usize),
        cell_size: (f32, f32, f32),
    },
    RunFDTDSteps {
        num_steps: usize,
    },
    GetSimulationResults,
    LoadFDTDGModel(String), // path to JSON file
    AddProbe {
        name: String,
        position: (usize, usize, usize),
    },
    ResetSimulation,
    SelectBackend {
        backend: crate::api::BackendType,
    },
}

#[derive(Debug)]
pub enum EngineResponse {
    DeviceName(String),
    Ok,
    Semantic(crate::api::SemanticResult),
    SemanticError,
    NotSupported,
    SimulationResults(crate::model::simulation::SimulationResult),
    Error(String),
}
