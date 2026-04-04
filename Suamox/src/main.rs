use tauri::{Emitter, State};
mod menu;
use suamox_lib::{AppState, sv_analyze_impl};
use std::sync::Mutex;
use cochavira_core::api::CochaviraEngine;

/// Find XAUTHORITY file by scanning common locations
fn find_xauthority() -> Option<std::path::PathBuf> {
    // Method 1: Scan /run/user/$UID/ for xauth_* files
    if let Ok(uid) = std::env::var("UID") {
        let xauth_dir = format!("/run/user/{}/", uid);
        if let Ok(entries) = std::fs::read_dir(&xauth_dir) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let name_str = name.to_string_lossy();
                if name_str.starts_with("xauth_") {
                    return Some(entry.path());
                }
            }
        }
    }

    // Method 2: Try hardcoded path for dvill's system
    let hardcoded = std::path::PathBuf::from("/run/user/1000/xauth_yJnEAb");
    if hardcoded.exists() {
        return Some(hardcoded);
    }

    // Method 3: Try generic patterns via read_dir
    if let Ok(entries) = std::fs::read_dir("/run/user/1000/") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str.starts_with("xauth_") {
                return Some(entry.path());
            }
        }
    }

    // Method 4: Common fallback locations
    for path in &["/home/dvill/.Xauthority", "/root/.Xauthority"] {
        let p = std::path::PathBuf::from(path);
        if p.exists() {
            return Some(p);
        }
    }

    None
}

/// Auto-detect and set GTK backend for Wayland/X11 compatibility
fn init_gtk_backend() {
    // Check if we're on Wayland
    let is_wayland = std::env::var("WAYLAND_DISPLAY").is_ok()
        || std::env::var("XDG_SESSION_TYPE")
            .map(|v| v == "wayland")
            .unwrap_or(false);

    if is_wayland {
        // Try Wayland first, fallback to X11
        unsafe {
            std::env::set_var("GDK_BACKEND", "wayland,x11");
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        eprintln!("[GTK] Detected Wayland session, using wayland,x11 backend");
    } else {
        // X11 session - ensure DISPLAY is set
        if std::env::var("DISPLAY").is_err() {
            if std::path::Path::new("/tmp/.X11-unix/X1").exists() {
                unsafe { std::env::set_var("DISPLAY", ":1") };
            } else if std::path::Path::new("/tmp/.X11-unix/X0").exists() {
                unsafe { std::env::set_var("DISPLAY", ":0") };
            }
        }

        // Auto-detect XAUTHORITY
        if std::env::var("XAUTHORITY").is_err() {
            if let Some(xauth_path) = find_xauthority() {
                unsafe { std::env::set_var("XAUTHORITY", &xauth_path) };
                eprintln!("[GTK] Found XAUTHORITY: {:?}", xauth_path);
            } else {
                eprintln!("[GTK WARNING] Could not find XAUTHORITY file");
            }
        }

        unsafe {
            std::env::set_var("GDK_BACKEND", "x11");
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        eprintln!("[GTK] Detected X11 session");
    }

    eprintln!(
        "[GTK] GDK_BACKEND={}",
        std::env::var("GDK_BACKEND").unwrap_or_default()
    );
    if let Ok(display) = std::env::var("DISPLAY") {
        eprintln!("[GTK] DISPLAY={}", display);
    }
    if let Ok(xauth) = std::env::var("XAUTHORITY") {
        eprintln!("[GTK] XAUTHORITY={}", xauth);
    }
}

fn main() {
    // Initialize GTK backend with auto-detection
    init_gtk_backend();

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
