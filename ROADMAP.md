# Roadmap

This roadmap defines the planned evolution of the project with the primary goal of delivering a **fully functional, physically faithful photonic hardware simulator** suitable for experimental and academic use.
Development is driven by **physical accuracy, configurability, and usability**, rather than feature count.

---

## v0.1-alpha — Functional Photonic Verilog Simulator (Deprecated — Superseded by v1.0 FDTD Roadmap below)

> **Note:** The original v0.1-alpha scope has been restructured into the comprehensive **v1.0 FDTD + Verilog Netlist** roadmap below. The original text is preserved for historical reference but should not be used as the active development guide.

<details>
<summary>Click to expand original v0.1-alpha scope</summary>

### Primary Goal

Deliver a **fully usable desktop application** that allows users to:

- Write and simulate **basic but complete Verilog designs**
- Configure **physically accurate photonic parameters**
- Run **GPU-accelerated simulations**
- Visualize **2D optical signal propagation**
- Iterate designs prior to laboratory fabrication

This version must work end-to-end.

---

### Verilog Support (Alpha Scope)

#### Combinational Logic

- `module` / `endmodule`
- `input`, `output`, `wire`, `reg`
- `assign`
- `always @(*)`
- Arithmetic and logical operators
- Module instantiation
- Parameterized modules

Supported designs include:

- half adders
- full adders
- multiplexers
- comparators

#### Sequential Logic

- `always @(posedge clk)`
- registers
- flip-flops
- synchronous and asynchronous reset
- counters
- basic finite state machines

---

### Input and Test Definition

- Text-based Verilog editor inside the application
- Text-based definition of test stimuli
- Explicit clock and reset definition
- Clear syntax and semantic error reporting

---

### Photonic Physical Model (Core Requirement)

All physical parameters must be **explicitly defined and configurable**.

#### Material Properties

- refractive index
- loss coefficients
- dispersion parameters
- optional anisotropy

#### Photonic Waveguides

- length
- width
- curvature
- spacing
- coupling coefficients

#### Optical Source (Laser)

- wavelength
- power
- phase
- coherence

#### Environment

- temperature effects (when applicable)
- noise sources
- fabrication tolerances

No implicit defaults are allowed without being visible to the user.

---

### Simulation Engine

#### Requirements

- GPU-accelerated simulation using compute shaders
- Headless execution
- Deterministic and reproducible results
- Explicit modeling of:

  - propagation delays
  - interference
  - attenuation
  - phase evolution

#### Priorities

1. Physical fidelity
2. Configurability
3. Numerical stability
4. Performance

---

### Visualization (2D)

#### Alpha Visualization Features

- 2D layout of photonic waveguides
- Real-time visualization of optical signal propagation
- Color/intensity mapping for optical power and phase
- Layer-based visibility control
- Time-step playback and inspection

Visualization is analytical, not decorative.

---

### User Interface

#### Goals

- Minimal friction for experimentation
- Fast iteration of designs and parameters
- Clear feedback during simulation

#### Features

- Text editor for Verilog and test cases
- Parameter panels for physical configuration
- Simulation controls (run, pause, reset)
- Technical logs and diagnostics

---

### Packaging and Distribution

- Desktop application built with Tauri
- Distribution formats:

  - `.AppImage` (Linux)
  - `.exe` (Windows)

- No external runtime dependencies required

---

### Testing (Mandatory)

#### Logical Tests

- half adder
- full adder
- flip-flop
- counter

#### Simulation Tests

- determinism across runs
- sensitivity to physical parameters
- regression tests for known behaviors

#### GPU Tests

- automatic detection of GPU availability
- graceful skipping when unavailable

---

### Exit Criteria for v0.1-alpha

v0.1-alpha is considered complete when:

- A full adder can be written in Verilog
- Physical parameters can be modified
- The simulation runs on the GPU
- Optical propagation is visible in 2D
- The application can be distributed as a desktop binary

</details>

---

## v1.0 — FDTD Electromagnetic Simulator with Verilog Netlist

### 🎯 Objective

Implement an electromagnetic simulation system based on **FDTD** (Finite-Difference Time-Domain) integrated with **Verilog as a netlist** (connectivity description, SPICE-like), under the existing repository architecture, while correcting design issues and technical debt.

The system must fulfill:

- **Verilog = connectivity** (netlist, like SPICE)
- **External physical models** (FDTDG format)
- **STL geometry** per component
- **Voxelization → FDTD mesh**
- **CPU/GPU simulation** (kernel)
- **Frontend render** (Tauri + Three.js/p5.js)

---

### 🧩 Phase 1 — Architecture Diagnosis & Refactor (Mandatory)

**Goal:** Validate and correct the existing layered architecture before adding new functionality.

#### Valid Layer Separation:

| Layer | Responsibility | Must NOT contain |
|-------|---------------|-----------------|
| `model` | Physical data structures only | Execution logic |
| `kernel` | Simulation execution (CPU/GPU) | Data definitions |
| `backend` | Hardware abstraction (wgpu) | Physics logic |
| `api` | Public types & requests | Implementation details |
| `hdl` | Parsing + semantic analysis | Simulation state |
| `Suamox` | UI visualization | Any simulation logic |

#### 🚫 Detect and Fix:

1. Logic in wrong layers (e.g., `Simulation` struct with execution logic instead of pure state)
2. Strong coupling between UI and core
3. Incorrect use of `Simulation` as logic container instead of state holder
4. Duplicated or non-modular code
5. Missing CPU/GPU separation in kernel
6. Unclear data pipeline from Verilog → simulation

**Deliverable:** Clean architecture audit pass with all violations resolved.

---

### 🧠 Phase 2 — Conceptual Model Implementation

#### 2.1 Verilog → Connectivity Graph

Extract from Verilog:
- Components (module instances)
- Nets (wire connections)
- Ports (I/O interfaces)

#### 2.2 Model Binding (External Mapping)

Map logical components to physical models:

```
nand → CMOS_NAND_45nm.fdtg
waveguide_straight → WG_STRAIGHT_500nm.fdtg
```

#### 2.3 FDTDG Model Format (JSON/YAML)

```json
{
  "name": "WG_STRAIGHT_500nm",
  "geometry": { "type": "stl", "file": "wg_straight_500nm.stl" },
  "materials": [
    { "name": "Si", "epsilon": 11.7, "mu": 1.0, "sigma": 0.0 },
    { "name": "SiO2", "epsilon": 3.9, "mu": 1.0, "sigma": 0.0 }
  ],
  "ports": [
    { "name": "in", "position": [0, 0, 0], "direction": [1, 0, 0] },
    { "name": "out", "position": [10, 0, 0], "direction": [-1, 0, 0] }
  ],
  "readout": {
    "type": "field_slice",
    "plane": "xy",
    "z": 0
  }
}
```

#### 2.4 Geometry Assembly

- Load STL per component
- Apply spatial transforms (translation, rotation)
- Assemble global scene

#### 2.5 Material Field Definition

Define ε(x), μ(x), σ(x) across the grid:

**Rule:**
- Inside component volume → assigned material
- Outside all components → vacuum (ε=1, μ=1, σ=0)
- No volume intersections allowed: V_i ∩ V_j = ∅

---

### ⚙️ Phase 3 — Technical Implementation

#### 3.1 Create `model/physics` Module

```
model/
 └── physics/
      ├── mod.rs
      ├── model.rs        # FDTDG model definition
      ├── material.rs     # Material properties (ε, μ, σ)
      ├── port.rs         # Optical port definitions
      ├── loader.rs       # FDTDG file loader (JSON/YAML)
      └── mapping.rs      # Component → FDTDG binding
```

#### 3.2 Extend `Simulation` Struct

```rust
pub struct Simulation {
    pub grid: Option<FDTDGrid>,
    pub components: Vec<ComponentInstance>,
    pub probes: Vec<Probe>,
    pub time: f64,
}
```

#### 3.3 Implement `FDTDGrid`

```rust
pub struct FDTDGrid {
    pub e: Vec<[f32; 3]>,       // Electric field (Ex, Ey, Ez)
    pub h: Vec<[f32; 3]>,       // Magnetic field (Hx, Hy, Hz)
    pub epsilon: Vec<f32>,       // Permittivity
    pub mu: Vec<f32>,            // Permeability
    pub sigma: Vec<f32>,         // Conductivity
    pub dims: (usize, usize, usize), // Grid dimensions
}
```

#### 3.4 STL Voxelization

Implement:
- STL file loader
- AABB Tree (simple BVH)
- Point-in-mesh test (ray casting)
- Material assignment per voxel

**Target complexity:** O(N_voxels log N_triangles)

#### 3.5 Kernel (CPU/GPU)

**CPU Implementation:**

```rust
fn step_fdtd_cpu(grid: &mut FDTDGrid) {
    // Yee grid update: E-field half-step, H-field full-step
}
```

**GPU Implementation:**
- Use `wgpu` compute pipeline
- WGSL compute shaders for E and H field updates
- Buffer management: E, H, ε, μ, σ

#### 3.6 Kernel Integration

```rust
impl Kernel {
    pub fn step(&mut self, sim: &mut Simulation) {
        match self.backend {
            BackendType::CPU => step_fdtd_cpu(&mut sim.grid),
            BackendType::GPU => step_fdtd_gpu(&mut sim.grid, &self.gpu_context),
        }
    }
}
```

#### 3.7 Router (Syscalls)

Extend API with:

```rust
EngineRequest::RunFDTD { steps: u64 }
EngineRequest::LoadModel { path: String }
EngineRequest::SetGeometry { component: String, stl_path: String }
EngineRequest::SelectBackend { backend: BackendType }
```

---

### 🎨 Phase 4 — Frontend Integration

**Principle:** Frontend receives data, does NOT run simulation.

Input from backend:

```rust
struct SimulationResult {
    field_slices: Vec<FieldSlice>,
    probes: Vec<ProbeReading>,
    time_series: Vec<f64>,
}
```

Render with:
- **Three.js** — 3D volume/slice visualization
- **p5.js** — Time-series plots and probes

---

### ⚠️ Phase 5 — Design Rules (Non-Negotiable)

1. **Strict separation:** model = data, kernel = execution, UI = visualization
2. **No volume intersections:** V_i ∩ V_j = ∅
3. **Material per voxel:** If point ∈ mesh → material, else → vacuum
4. **Determinism:** No hidden side effects, reproducible results
5. **No logic in UI layer**
6. **No hardcoded models** — all models external (FDTDG files)

---

### 🚀 Phase 6 — Future Optimization Hooks (Not Implemented Yet)

Prepare architecture for:
- GPU-accelerated voxelization
- Subvoxel accuracy
- PML (Perfectly Matched Layer) boundaries
- Multi-resolution grids
- Streaming simulation (out-of-core)

---

### 📦 Phase 7 — Deliverables

The final system must allow:

1. ✅ Load existing Verilog netlist
2. ✅ Assign physical models (FDTDG) to components
3. ✅ Load STL geometries
4. ✅ Auto-generate FDTD mesh via voxelization
5. ✅ Execute FDTD simulation (CPU + GPU)
6. ✅ Visualize field results in frontend

---

### 🔥 Phase 8 — Success Criteria

- [ ] Code is modular with clear layer boundaries
- [ ] No incorrect coupling (e.g., UI ↔ core)
- [ ] Clear data pipeline: Verilog → Graph → FDTDG → Voxelization → FDTD → Render
- [ ] CPU + GPU backend support
- [ ] Scalable to large models
- [ ] Compatible with Tauri frontend
- [ ] All tests pass
- [ ] Deterministic simulation results

---

### 🧠 Work Mode

Execute in this strict order:

1. **Refactor existing architecture** (Phase 1)
2. **Implement FDTDG model system** (Phase 2-3.1)
3. **Implement voxelization** (Phase 3.4)
4. **Implement FDTD CPU kernel** (Phase 3.5)
5. **Integrate GPU backend** (Phase 3.5)
6. **Connect frontend** (Phase 4)

---

### ❗ Critical Constraints

- **DO NOT** break existing structure unnecessarily
- **DO NOT** put logic in UI layer
- **DO NOT** mix model definitions with kernel execution
- **DO NOT** hardcode physical models

---

### 🏁 Final Result

A system that functions as:

> **"An electromagnetic LTspice based on Maxwell's equations, using Verilog as a netlist"**

---

## v0.2 — Physical Validation and Stability

### Goals

- Improve physical accuracy
- Validate models against simplified analytical cases
- Improve numerical robustness

### Scope

- Refined material and propagation models
- Stability under parameter extremes
- Improved simulation diagnostics
- Validation test suites

---

## v0.3 — Workflow and Usability Improvements

### Goals

- Improve experimental workflow
- Reduce iteration time

### Scope

- Preset configurations
- Parameter sweep support
- Simulation comparison tools
- Improved visualization controls

---

## v0.4 — Advanced Architectures

### Goals

- Enable larger and more complex designs

### Scope

- Photonic FPGA fabrics
- Photonic CPU building blocks
- Reconfigurable interconnects
- Large-scale simulation support

---

## Long-Term Vision

The long-term objective is to establish this project as a **reference platform for physically faithful photonic hardware simulation**, enabling researchers to design, test, and validate photonic computing systems prior to physical fabrication.
