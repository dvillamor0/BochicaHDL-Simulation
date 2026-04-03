# Suamox IDE - Agent Handoff & Backlog

## 📋 Project Overview

**Suamox IDE** is a Tauri v2-based desktop application for hardware description language (HDL) development and FDTD electromagnetic simulation. Built with vanilla JavaScript frontend and Rust backend, using Cochavira Engine for simulation computation.

**Current State:**
- ✅ Tauri v2 filesystem permissions working (read/write in $HOME)
- ✅ File operations: open, save, save-as, close, rename tabs
- ✅ Syntax highlighting for Verilog/SystemVerilog
- ✅ Tab management with race condition fix
- ✅ FDTD simulation commands wired to backend
- ⚠️ FDTD UI incomplete (no tree.js visualization yet)
- ⚠️ No GPU backend selection implemented in UI

---

## 🎯 Epic 1: File Management ✅ COMPLETE

### Stories Completed
- [x] Open folder and display file tree
- [x] Open files from tree with tab management
- [x] Edit files with syntax highlighting
- [x] Save files (Ctrl+S)
- [x] Save As with new filename
- [x] Close tabs with proper state cleanup
- [x] Rename tabs when saving with new path
- [x] Fix tab close event bubbling
- [x] Extract magic numbers to named constants
- [x] Add JSDoc documentation

### Files Modified
- `Front/js/ui/files.js` - File tree rendering
- `Front/js/ui/editor/editor-view.js` - Tab UI
- `Front/js/ui/editor/editor-controller.js` - Tab logic
- `Front/js/core/state.js` - File state management
- `Front/js/tauri/commands.js` - File I/O commands
- `capabilities/default.json` - Tauri v2 permissions

---

## 🎨 Epic 2: 3D Visualization with THREE.js (tree.js)

### Story 2.1: Basic 3D Canvas Setup
**As a** simulation engineer  
**I want** to see a 3D grid representation of my FDTD model  
**So that** I can visualize the simulation space

**Acceptance Criteria:**
- [ ] Initialize THREE.js scene in canvas panel
- [ ] Create orthographic camera for grid view
- [ ] Add orbit controls for rotation/zoom
- [ ] Render empty grid (50x50x50 default)
- [ ] Grid lines visible in wireframe mode

**Technical Notes:**
- THREE.js already available via CDN in `index.html`
- Canvas panel exists at `[data-component="canvas"]`
- Use `WebGLRenderer` with alpha background
- Grid size from FDTD controller state

**Files to Create/Modify:**
- `Front/js/ui/visualization/tree.js` (new) - THREE.js scene manager
- `Front/js/ui/visualization/grid-renderer.js` (new) - Grid geometry
- `Front/js/ui/fdtd/fdtd-controller.js` - Integrate with visualization

**Estimated Effort:** 4-6 hours

---

### Story 2.2: Material Visualization
**As a** simulation engineer  
**I want** to see different materials colored in the 3D grid  
**So that** I can verify material assignments

**Acceptance Criteria:**
- [ ] Color-code grid cells by material type
- [ ] Legend showing material → color mapping
- [ ] Update colors when material changes
- [ ] Support vacuum, silicon, silica, gold (default materials)

**Technical Notes:**
- Material definitions in `crates/cochavira-core/src/model/physics/material.rs`
- Use `BoxGeometry` with `MeshLambertMaterial` per material ID
- Batch geometry for performance (>1000 cells)
- Color palette: vacuum=white, silicon=blue, silica=green, gold=yellow

**Files to Modify:**
- `Front/js/ui/visualization/grid-renderer.js` - Material coloring
- `Front/js/ui/fdtd/fdtd-controller.js` - Material change handler

**Estimated Effort:** 6-8 hours

---

### Story 2.3: Probe Visualization
**As a** simulation engineer  
**I want** to see probe locations as markers in 3D space  
**So that** I can verify probe placement

**Acceptance Criteria:**
- [ ] Render probes as colored spheres at grid positions
- [ ] Label probes with names
- [ ] Input probes: red, Output probes: green
- [ ] Click probe to view data (future)

**Technical Notes:**
- Use `SphereGeometry` (radius = 0.5 cells)
- Position from probe coordinates (convert grid → world space)
- Add `Sprite` for text labels
- Subscribe to `fdtd:probe-added` event

**Files to Modify:**
- `Front/js/ui/visualization/probe-renderer.js` (new)
- `Front/js/ui/fdtd/fdtd-controller.js` - Probe event handler

**Estimated Effort:** 3-4 hours

---

### Story 2.4: Field Strength Heatmap
**As a** simulation engineer  
**I want** to see E/H field intensity as a heatmap overlay  
**So that** I can identify hotspots during simulation

**Acceptance Criteria:**
- [ ] Toggle heatmap visibility
- [ ] Color scale: blue (low) → red (high)
- [ ] Update every N timesteps (configurable)
- [ ] Slice view: XY, XZ, YZ planes

**Technical Notes:**
- Fetch field data via `get_simulation_results()` command
- Use `ShaderMaterial` for GPU-accelerated heatmap
- Normalize values to [0, 1] range
- Slice selector UI in FDTD control panel

**Files to Create:**
- `Front/js/ui/visualization/heatmap-renderer.js`
- `Front/js/ui/visualization/shaders/heatmap.frag` (GLSL)

**Dependencies:**
- Story 2.1 (basic canvas)
- Backend: `get_simulation_results` returns field arrays

**Estimated Effort:** 8-12 hours

---

### Story 2.5: STL Model Import & Voxelize
**As a** simulation engineer  
**I want** to import STL geometry and voxelize it into the grid  
**So that** I can simulate realistic structures

**Acceptance Criteria:**
- [ ] Open STL file via dialog
- [ ] Display STL mesh as wireframe overlay
- [ ] Voxelize mesh into FDTD grid
- [ ] Assign material to voxels
- [ ] Show voxelized result in grid view

**Technical Notes:**
- Use `STLLoader` from THREE.js examples
- Backend has `voxelize_mesh()` in `crates/cochavira-core/src/model/geometry/stl.rs`
- Call via new Tauri command: `voxelize_stl(path, material_id)`
- Update grid materials based on voxel occupancy

**Files to Create:**
- `Front/js/ui/visualization/stl-loader.js`
- New Tauri command in `src/main.rs`

**Estimated Effort:** 6-8 hours

---

## ⚡ Epic 3: GPU Acceleration with Cochavira

### Story 3.1: Backend Selection UI
**As a** simulation engineer  
**I want** to choose between CPU and GPU backends  
**So that** I can optimize simulation speed

**Acceptance Criteria:**
- [ ] Dropdown in FDTD control panel: "CPU" / "GPU"
- [ ] Display current backend status
- [ ] Show GPU device name if available
- [ ] Disable selection during running simulation

**Technical Notes:**
- Backend already supports selection via `select_backend` command
- Backend types: `"cpu"` or `"gpu"`
- GPU uses `wgpu` (WebGPU) via `cochavira-core`
- Call `selectBackend(backend)` from `commands.js`

**Files to Modify:**
- `Front/index.html` - Add backend selector UI
- `Front/js/ui/fdtd/fdtd-controller.js` - Handle selection
- `Front/js/tauri/commands.js` - Already has `selectBackend()`

**Backend Integration:**
```rust
// src/main.rs - Already exists
#[tauri::command]
fn select_backend(backend: String, state: State<AppState>) -> Result<String, String> {
    let mut engine = state.engine.lock().map_err(...)?;
    match backend.as_str() {
        "cpu" => engine.select_cpu_backend(),
        "gpu" => engine.select_gpu_backend(),
        _ => Err("Invalid backend".into()),
    }
}
```

**Estimated Effort:** 2-3 hours

---

### Story 3.2: GPU Memory Monitoring
**As a** simulation engineer  
**I want** to see GPU memory usage during simulation  
**So that** I can avoid out-of-memory errors

**Acceptance Criteria:**
- [ ] Display GPU VRAM used/total in status bar
- [ ] Warning if usage > 80%
- [ ] Update every 5 seconds during simulation

**Technical Notes:**
- Query GPU adapter info via `wgpu::Adapter::get_info()`
- Expose via new command: `get_gpu_info()`
- Return: `{ device_name, vram_used_mb, vram_total_mb }`

**Files to Create:**
- New Tauri command in `src/main.rs`
- UI element in FDTD control panel

**Backend Code:**
```rust
#[tauri::command]
fn get_gpu_info(state: State<AppState>) -> Result<String, String> {
    let engine = state.engine.lock().map_err(...)?;
    let info = engine.get_gpu_info(); // Returns struct
    serde_json::to_string(&info).map_err(...)
}
```

**Estimated Effort:** 3-4 hours

---

### Story 3.3: Automatic Backend Fallback
**As a** simulation engineer  
**I want** the app to automatically fall back to CPU if GPU fails  
**So that** simulations don't crash

**Acceptance Criteria:**
- [ ] Detect GPU initialization failure
- [ ] Auto-switch to CPU backend
- [ ] Show warning notification to user
- [ ] Log error details for debugging

**Technical Notes:**
- Already implemented in `CochaviraEngine::new()` (see `src/main.rs` line 9)
- Engine constructor uses automatic GPU/CPU fallback
- Just need to notify user when fallback occurs

**Files to Modify:**
- `src/main.rs` - Emit event on fallback
- `Front/js/app.js` - Listen for fallback event, show toast

**Estimated Effort:** 1-2 hours

---

## 🧪 Epic 4: Testbench & Verification

### Story 4.1: Testbench Editor
**As a** verification engineer  
**I want** to write testbenches in SystemVerilog  
**So that** I can verify my designs

**Acceptance Criteria:**
- [ ] Separate testbench editor tab
- [ ] Syntax highlighting for SV testbench constructs
- [ ] Template generator for common test patterns
- [ ] Run testbench against current design

**Technical Notes:**
- Use existing editor component with different template
- Testbench templates in `DEFAULT_TESTBENCH_TEMPLATE`
- Backend needs `run_testbench(dut_code, tb_code)` command

**Files to Create:**
- `Front/js/ui/testbench/testbench-editor.js`
- New Tauri command for testbench execution

**Estimated Effort:** 6-8 hours

---

## 🛠️ Agent Tools & Recommendations

### Available Tools for Agents

#### 1. **Console Forwarding** ✅ ACTIVE
- **Location:** `Front/js/core/console-forwarder.js`
- **Purpose:** Forwards JS console logs to Tauri stdout
- **Usage:** All `console.log/warn/error` appear in terminal running `cargo tauri dev`
- **Critical:** This is your primary debugging tool. If it breaks, you're blind.

**How to Verify It Works:**
```bash
cargo tauri dev  # Look for [JS], [DEBUG], [ERROR] prefixes in output
```

**Common Failure Modes:**
- Circular module dependencies → app doesn't start → no logs
- Wrong import paths → 404 → HTML served as JS → MIME error
- **Fix:** Always test after EACH file change, revert if broken

---

#### 2. **State Management** 
- **Location:** `Front/js/core/state.js`
- **Pattern:** Event-driven pub/sub
- **Key Functions:**
  ```javascript
  State.on("event-name", callback)   // Subscribe
  State.emit("event-name", payload)  // Publish
  State.openFile(path, content)      // Open file
  State.closeFile(path)              // Close file
  State.getActiveFile()              // Get current file
  ```

**Events Available:**
- `file:opened`, `file:closed`, `file:activated`, `file:updated`, `file:renamed`
- `workspace:loaded`, `tree:updated`
- `mode:changed`
- `fdtd:grid-initialized`, `fdtd:steps-completed`, `fdtd:results`, `fdtd:error`

---

#### 3. **Tauri Commands** (Backend → Frontend)
- **Location:** `Front/js/tauri/commands.js`
- **Pattern:** `await invoke("command_name", { args })`

**Available Commands:**
```javascript
// File I/O
await invoke("sv_analyze", { source })      // Semantic analysis
await invoke("init_fdtd", { dims, cellSize })
await invoke("run_fdtd_steps", { numSteps })
await invoke("get_simulation_results")
await invoke("add_probe", { name, position })
await invoke("select_backend", { backend })  // "cpu" or "gpu"
```

---

#### 4. **Cochavira Engine** (Rust Backend)
- **Location:** `crates/cochavira-core/`
- **API:** `EngineRequest` / `EngineResponse` enum pattern
- **Key Modules:**
  - `api.rs` - Public API for Tauri commands
  - `kernel/fdtd_cpu.rs` - CPU FDTD implementation
  - `backend/gpu/` - GPU backend (wgpu)
  - `model/simulation/mod.rs` - FDTD grid, probes, materials
  - `model/geometry/stl.rs` - STL parsing and voxelization

**How to Add New Commands:**
1. Add variant to `EngineRequest` enum in `api.rs`
2. Handle in `CochaviraEngine::request()` match
3. Expose via `#[tauri::command]` in `src/main.rs`
4. Add to `invoke_handler` in `main()`
5. Call from frontend via `invoke("command_name", args)`

---

### 🚨 Critical Recommendations for Next Agent

#### DO:
1. **Test after EVERY file change** - Run `cargo tauri dev` and verify app starts
2. **Keep commits small** - One logical change per commit
3. **Use inline constants first** - Before creating new module files
4. **Verify console forwarding works** - Check terminal output for `[JS]` logs
5. **Read memory/2026-04-03.md** - Contains lessons from previous failures
6. **Use `git checkout <known-good-commit> -- <file>`** to revert broken changes

#### DON'T:
1. **NEVER create circular dependencies** - `a.js` imports `b.js` imports `a.js` = BREAK
2. **NEVER batch multiple file changes without testing** - Test after EACH file
3. **NEVER assume import paths** - Verify relative to importing file
4. **NEVER remove console-forwarder.js** - It's your only debugging tool
5. **DON'T create new module files unless absolutely necessary** - Inline is safer

#### When Things Break:
1. Check terminal for Rust compilation errors
2. Check terminal for JS module errors (MIME type, 404)
3. Look for circular imports: `grep -rn "from.*<module>" Front/js`
4. Revert to last known-good commit: `git log --oneline` then `git checkout <hash> -- <files>`

---

### 📁 Project Structure

```
Suamox/
├── src/
│   ├── main.rs           # Tauri app entry, commands
│   ├── lib.rs            # AppState, sv_analyze_impl
│   └── menu.rs           # Native menu bar
├── Front/
│   ├── index.html        # UI layout, component placeholders
│   ├── css/
│   │   ├── components.css # Tab styles, tree view
│   │   └── ...
│   └── js/
│       ├── app.js        # Entry point
│       ├── constants.js  # DON'T CREATE - caused breakage
│       ├── logger.js     # DON'T CREATE - caused circular dep
│       ├── core/
│       │   ├── state.js        # App state (event-driven)
│       │   ├── boot.js         # Initialization
│       │   ├── console-forwarder.js  # CRITICAL - JS → Tauri stdout
│       │   └── mode-manager.js # Editor/Simulation/Debug modes
│       ├── tauri/
│       │   ├── commands.js # Tauri command handlers
│       │   └── menu.js     # Menu event handlers
│       └── ui/
│           ├── editor/
│           │   ├── editor-controller.js # Tab logic, debounce
│           │   ├── editor-view.js       # Tab DOM manipulation
│           │   └── lexer.js             # Syntax highlighting
│           ├── files.js      # File tree rendering
│           ├── fdtd/
│           │   └── fdtd-controller.js # FDTD UI bindings
│           └── visualization/  # TODO: THREE.js integration
│               ├── tree.js         # CREATE THIS
│               ├── grid-renderer.js
│               └── ...
├── capabilities/
│   └── default.json      # Tauri v2 permissions (fs:scope-home-recursive)
├── tauri.conf.json       # App config
└── Cargo.toml            # Rust dependencies
```

---

### 🔗 Useful Commands

```bash
# Development
cargo tauri dev                    # Start dev server with hot reload
cargo build                        # Build Rust backend only
cargo clippy                       # Lint Rust code

# Debugging
grep -rn "pattern" Front/js --include="*.js"  # Search JS files
git log --oneline -10              # Recent commits
git diff HEAD~1 --stat             # Last commit changes

# Recovery
git checkout <commit-hash> -- <file>  # Revert single file
git stash                          # Temporarily save changes
git stash pop                      # Restore stashed changes
```

---

### 🎯 Priority Order for Next Agent

1. **Story 2.1: Basic 3D Canvas** - Foundation for all visualization
2. **Story 3.1: Backend Selection UI** - Easy win, exposes existing functionality
3. **Story 2.2: Material Visualization** - Core feature for FDTD
4. **Story 2.3: Probe Visualization** - Complements material viz
5. **Story 3.2: GPU Memory Monitoring** - Nice-to-have for GPU users
6. **Story 2.4: Field Strength Heatmap** - Advanced visualization
7. **Story 2.5: STL Import** - Complex, depends on backend voxelization
8. **Epic 4: Testbench** - Separate concern, lower priority

---

### 💡 Architecture Patterns to Follow

#### 1. **Event-Driven State Management**
```javascript
// Subscribe
State.on("file:opened", ({ path, content }) => {
  // React to file open
});

// Publish (only from state.js functions)
emit("file:opened", { path, content });
```

#### 2. **Debounced Async Operations**
```javascript
let debounceTimer = null;

view.onInput(code => {
  if (debounceTimer) clearTimeout(debounceTimer);
  
  // Cancel on context change (tab switch)
  debounceTimer = setTimeout(async () => {
    const result = await analyzeSV(code);
    // Only update if context hasn't changed
    if (State.getActiveFile()?.path === currentPath) {
      updateUI(result);
    }
  }, DEBOUNCE_DELAY_MS);
});
```

#### 3. **Tauri Command Pattern**
```javascript
// Frontend
export async function myCommand(args) {
  if (!assertAPI("core.invoke", invoke)) return;
  
  try {
    const result = await invoke("my_command", args);
    return result;
  } catch (err) {
    error("MODULE", "my_command failed:", err);
    throw err;
  }
}

// Backend (src/main.rs)
#[tauri::command]
fn my_command(arg: Type, state: State<AppState>) -> Result<String, String> {
    // Implementation
}
```

---

**Last Updated:** 2026-04-03  
**Current Branch:** `feature/fase1-architecture-refactor`  
**Commits Ahead of Origin:** 24  
**Working State:** ✅ All file operations functional, tabs work, FDTD commands wired

**Good luck, next agent! 🚀**
