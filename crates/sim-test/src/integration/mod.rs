// Integration tests for full FDTD pipeline

#[cfg(test)]
mod tests {
    use cochavira_core::api::{CochaviraEngine, EngineRequest, EngineResponse};

    #[test]
    fn test_cpu_backend_initialization() {
        let engine = CochaviraEngine::new_cpu();
        
        // Engine should initialize without GPU
        assert!(true);
    }

    #[test]
    fn test_fdtd_grid_initialization() {
        let mut engine = CochaviraEngine::new_cpu();
        
        let result = engine.request(EngineRequest::InitFDTDGrid {
            dims: (20, 20, 20),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        match result {
            EngineResponse::Ok => {},
            other => panic!("Expected Ok, got {:?}", other),
        }
    }

    #[test]
    fn test_fdtd_simulation_steps() {
        let mut engine = CochaviraEngine::new_cpu();
        
        // Initialize grid
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (10, 10, 10),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        // Run 10 timesteps
        let result = engine.request(EngineRequest::RunFDTDSteps { num_steps: 10 });
        
        match result {
            EngineResponse::Ok => {},
            other => panic!("Expected Ok, got {:?}", other),
        }
    }

    #[test]
    fn test_probe_addition() {
        let mut engine = CochaviraEngine::new_cpu();
        
        // Initialize grid first
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (20, 20, 20),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        // Add a probe
        let result = engine.request(EngineRequest::AddProbe {
            name: "test_probe".to_string(),
            position: (10, 10, 10),
        });
        
        match result {
            EngineResponse::Ok => {},
            other => panic!("Expected Ok, got {:?}", other),
        }
    }

    #[test]
    fn test_simulation_results_retrieval() {
        let mut engine = CochaviraEngine::new_cpu();
        
        // Setup simulation
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (15, 15, 15),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        engine.request(EngineRequest::AddProbe {
            name: "probe1".to_string(),
            position: (7, 7, 7),
        });
        
        // Run a few steps
        engine.request(EngineRequest::RunFDTDSteps { num_steps: 5 });
        
        // Get results
        let result = engine.request(EngineRequest::GetSimulationResults);
        
        match result {
            EngineResponse::SimulationResults(results) => {
                assert_eq!(results.timestep, 5);
                assert_eq!(results.probes.len(), 1);
                assert_eq!(results.probes[0].name, "probe1");
            },
            other => panic!("Expected SimulationResults, got {:?}", other),
        }
    }

    #[test]
    fn test_simulation_reset() {
        let mut engine = CochaviraEngine::new_cpu();
        
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (10, 10, 10),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        engine.request(EngineRequest::RunFDTDSteps { num_steps: 10 });
        
        // Reset
        let result = engine.request(EngineRequest::ResetSimulation);
        
        match result {
            EngineResponse::Ok => {},
            other => panic!("Expected Ok, got {:?}", other),
        }
        
        // Check results show reset state
        let result = engine.request(EngineRequest::GetSimulationResults);
        if let EngineResponse::SimulationResults(results) = result {
            assert_eq!(results.timestep, 0);
            assert_eq!(results.current_time, 0.0);
        }
    }

    #[test]
    fn test_device_name_query() {
        let mut engine = CochaviraEngine::new_cpu();
        
        match engine.request(EngineRequest::GetDeviceName) {
            EngineResponse::DeviceName(name) => {
                assert!(name.contains("CPU"));
            },
            other => panic!("Expected DeviceName, got {:?}", other),
        }
    }

    #[test]
    fn test_full_pipeline_integration() {
        let mut engine = CochaviraEngine::new_cpu();
        
        // 1. Initialize grid
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (30, 30, 30),
            cell_size: (1e-9, 1e-9, 1e-9),
        });
        
        // 2. Add probes
        engine.request(EngineRequest::AddProbe {
            name: "center_probe".to_string(),
            position: (15, 15, 15),
        });
        
        engine.request(EngineRequest::AddProbe {
            name: "corner_probe".to_string(),
            position: (5, 5, 5),
        });
        
        // 3. Run simulation
        engine.request(EngineRequest::RunFDTDSteps { num_steps: 50 });
        
        // 4. Get results
        let result = engine.request(EngineRequest::GetSimulationResults);
        
        match result {
            EngineResponse::SimulationResults(results) => {
                assert_eq!(results.timestep, 50);
                assert_eq!(results.probes.len(), 2);
                
                // Check that field slices exist
                assert!(!results.field_slices.e_xy.is_empty());
                assert!(!results.field_slices.e_xz.is_empty());
                assert!(!results.field_slices.e_yz.is_empty());
                
                // Check that probes have data
                for probe in &results.probes {
                    assert!(!probe.data.is_empty());
                }
            },
            other => panic!("Expected SimulationResults, got {:?}", other),
        }
    }
}
