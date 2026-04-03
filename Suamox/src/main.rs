use tauri::{Emitter, State};
mod menu;
use suamox_lib::{AppState, sv_analyze_impl};
use std::sync::Mutex;
use cochavira_core::api::CochaviraEngine;

fn main() {
    // Use automatic GPU/CPU fallback instead of crashing
    let engine = CochaviraEngine::new();

    tauri::Builder::default()

        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())

        .manage(AppState {
            engine: Mutex::new(engine),
        })
        .invoke_handler(tauri::generate_handler![
            sv_analyze,
            init_fdtd,
            run_fdtd_steps,
            get_simulation_results,
            add_probe,
            log_to_stdout
        ])
        .menu(|app| menu::build_menu(app))
        .on_menu_event(|app, event| {
            let id = event.id().0.clone();
            // Use unwrap_or_default() to avoid panic on menu event emission
            let _ = app.emit("menu-event", id);
        })
        .run(tauri::generate_context!())
        .unwrap_or_else(|e| {
            eprintln!("Tauri application error: {}", e);
            std::process::exit(1);
        });
}

#[tauri::command]
fn sv_analyze(
    source: String,
    state: State<AppState>,
) -> Result<String, String> {
    sv_analyze_impl(source, state)
}

#[tauri::command]
fn init_fdtd(
    dims: (usize, usize, usize),
    cell_size: (f32, f32, f32),
    state: State<AppState>,
) -> Result<String, String> {
    use cochavira_core::api::{EngineRequest, EngineResponse};
    
    let mut engine = state
        .engine
        .lock()
        .map_err(|e| format!("Engine state corrupted (mutex poisoned): {}", e))?;
    
    match engine.request(EngineRequest::InitFDTDGrid { dims, cell_size }) {
        EngineResponse::Ok => Ok("FDTD grid initialized".to_string()),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

#[tauri::command]
fn run_fdtd_steps(
    num_steps: usize,
    state: State<AppState>,
) -> Result<String, String> {
    use cochavira_core::api::{EngineRequest, EngineResponse};
    
    let mut engine = state
        .engine
        .lock()
        .map_err(|e| format!("Engine state corrupted (mutex poisoned): {}", e))?;
    
    match engine.request(EngineRequest::RunFDTDSteps { num_steps }) {
        EngineResponse::Ok => Ok(format!("Completed {} timesteps", num_steps)),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

#[tauri::command]
fn get_simulation_results(
    state: State<AppState>,
) -> Result<String, String> {
    use cochavira_core::api::{EngineRequest, EngineResponse};
    use serde_json;
    
    let mut engine = state
        .engine
        .lock()
        .map_err(|e| format!("Engine state corrupted (mutex poisoned): {}", e))?;
    
    match engine.request(EngineRequest::GetSimulationResults) {
        EngineResponse::SimulationResults(results) => {
            serde_json::to_string(&results).map_err(|e| format!("Serialization failed: {}", e))
        }
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

#[tauri::command]
fn add_probe(
    name: String,
    position: (usize, usize, usize),
    state: State<AppState>,
) -> Result<String, String> {
    use cochavira_core::api::{EngineRequest, EngineResponse};
    
    let mut engine = state
        .engine
        .lock()
        .map_err(|e| format!("Engine state corrupted (mutex poisoned): {}", e))?;
    
    match engine.request(EngineRequest::AddProbe { name, position }) {
        EngineResponse::Ok => Ok("Probe added".to_string()),
        other => Err(format!("Unexpected response: {:?}", other)),
    }
}

/// Forward JavaScript console logs to Tauri stdout
#[tauri::command]
fn log_to_stdout(level: String, message: String) {
    let prefix = match level.as_str() {
        "error" => "[JS ERROR]",
        "warn" => "[JS WARN]",
        "debug" => "[JS DEBUG]",
        _ => "[JS]",
    };
    
    match level.as_str() {
        "error" => eprintln!("{} {}", prefix, message),
        _ => println!("{} {}", prefix, message),
    }
}
