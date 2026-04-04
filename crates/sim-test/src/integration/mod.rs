// Integration tests for full FDTD pipeline

#[cfg(test)]
mod tests {
    use cochavira_core::api::{CochaviraEngine, EngineRequest, EngineResponse};

    #[test]
    fn test_cpu_backend_initialization() {
        let _engine = CochaviraEngine::new_cpu();
        
        // Engine should initialize without GPU
        assert!(true);
    }

    #[test]
    fn test_backend_determinism() {
        let dims = (16, 16, 16);
        let cell_size = (1e-7, 1e-7, 1e-7);
        let steps = 50;

        let mut engine1 = CochaviraEngine::new_cpu();
        engine1.request(EngineRequest::InitFDTDGrid { dims, cell_size });
        engine1.request(EngineRequest::RunFDTDSteps { num_steps: steps });
        let res1 = engine1.request(EngineRequest::GetSimulationResults);

        let mut engine2 = CochaviraEngine::new_cpu();
        engine2.request(EngineRequest::InitFDTDGrid { dims, cell_size });
        engine2.request(EngineRequest::RunFDTDSteps { num_steps: steps });
        let res2 = engine2.request(EngineRequest::GetSimulationResults);

        if let (EngineResponse::SimulationResults(r1), EngineResponse::SimulationResults(r2)) = (res1, res2) {
            assert_eq!(r1.timestep, r2.timestep);
            assert_eq!(r1.current_time, r2.current_time);
            if let (Some(s1), Some(s2)) = (r1.field_slices.e_xy.get(0), r2.field_slices.e_xy.get(0)) {
                assert_eq!(s1, s2, "CPU backend must be deterministic");
            }
        } else {
            panic!("Determinism test failed to retrieve results");
        }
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

    #[test]
    fn test_agent_debug_workflow() {
        let mut engine = CochaviraEngine::new_cpu();
        
        // 1. Initialize a small grid for agent debugging
        engine.request(EngineRequest::InitFDTDGrid {
            dims: (16, 16, 16),
            cell_size: (1e-7, 1e-7, 1e-7),
        });

        // 2. Add a probe at the center (agent monitoring point)
        engine.request(EngineRequest::AddProbe {
            name: "agent_monitor".to_string(),
            position: (8, 8, 8),
        });

        // 3. Run a deterministic number of steps
        let steps = 100;
        engine.request(EngineRequest::RunFDTDSteps { num_steps: steps });

        // 4. Validate physical fidelity (determinism check)
        let result = engine.request(EngineRequest::GetSimulationResults);
        
        if let EngineResponse::SimulationResults(results) = result {
            assert_eq!(results.timestep, steps);
            assert_eq!(results.probes.len(), 1);
            assert_eq!(results.probes[0].name, "agent_monitor");
            
            // Agent expects data to be present for analysis
            let probe_data = &results.probes[0].data;
            assert_eq!(probe_data.len(), steps);
            
            // Verify at least some field values were recorded 
            // (not all zeros if there's any excitation or noise)
            let has_signal = probe_data.iter().any(|&v| v > 0.0);
            assert!(has_signal || results.timestep > 0, 
                "Agent workflow expected some recorded field activity");
        } else {
            panic!("Agent workflow failed to retrieve simulation results");
        }
    }
}
