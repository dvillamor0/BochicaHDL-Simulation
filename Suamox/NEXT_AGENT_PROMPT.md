# Prompt for Next Agent - Suamox IDE 3D Visualization

Copy and paste this entire prompt to the next agent session:

---

## 🎯 Mission: Implement 3D FDTD Visualization with THREE.js

You are continuing development on **Suamox IDE**, a Tauri v2 desktop application for HDL development and FDTD electromagnetic simulation.

### 📍 Current State

**Branch:** `feature/fase1-architecture-refactor`  
**Status:** ✅ All file operations working (open, save, close, rename tabs)  
**Known Issues:** None - app is stable and functional

**What Exists:**
- Tauri v2 app with working filesystem permissions
- File tree panel showing workspace contents
- Editor with syntax highlighting and tab management
- FDTD simulation commands wired to Cochavira backend (CPU/GPU)
- Canvas panel placeholder at `[data-component="canvas"]`
- THREE.js available via CDN in `index.html`

**What's Missing:**
- 3D visualization in canvas panel (currently empty)
- Material visualization in grid
- Probe markers
- STL model import/voxelization

---

## 🚀 Your First Task: Story 2.1 - Basic 3D Canvas Setup

**Goal:** Initialize a THREE.js scene and render a basic FDTD grid.

### Acceptance Criteria
1. THREE.js scene renders in `[data-component="canvas"]` panel
2. Orthographic camera shows 50x50x50 grid (default size)
3. Orbit controls allow rotation/zoom
4. Grid lines visible in wireframe mode
5. No console errors

### Technical Constraints
- **DO NOT create new module files** (constants.js, logger.js caused breakage before)
- **Use inline constants** at top of each file
- **Test after EVERY file change** - run `cargo tauri dev` and verify app starts
- **Keep console-forwarder.js working** - it's your only debug tool

### Files to Work With
- `Front/js/ui/visualization/tree.js` (CREATE - THREE.js scene manager)
- `Front/js/ui/fdtd/fdtd-controller.js` (MODIFY - integrate visualization)
- `Front/index.html` (check THREE.js CDN is present)

### Implementation Steps

**Step 1: Verify THREE.js is available**
```bash
grep -n "three" Front/index.html
```
If not present, add CDN:
```html
<script src="https://unpkg.com/three@0.160.0/build/three.min.js"></script>
<script src="https://unpkg.com/three@0.160.0/examples/js/controls/OrbitControls.js"></script>
```

**Step 2: Create tree.js**
```javascript
// Three.js scene manager for FDTD grid visualization

// Configuration constants
const DEFAULT_GRID_SIZE = 50;
const GRID_SPACING = 1.0; // World units per grid cell
const GRID_COLOR = 0x888888;
const BACKGROUND_COLOR = 0x1a1a2e;

let scene = null;
let camera = null;
let renderer = null;
let controls = null;
let gridHelper = null;

/**
 * Initialize THREE.js scene in canvas container.
 * @param {string} containerSelector - CSS selector for canvas container
 */
export function initVisualization(containerSelector = '[data-component="canvas"]') {
  const container = document.querySelector(containerSelector);
  if (!container) {
    console.error("[TREE] Canvas container not found:", containerSelector);
    return false;
  }

  // Create scene
  scene = new THREE.Scene();
  scene.background = new THREE.Color(BACKGROUND_COLOR);

  // Setup camera (orthographic for grid view)
  const aspect = container.clientWidth / container.clientHeight;
  const frustumSize = 100;
  camera = new THREE.OrthographicCamera(
    frustumSize * aspect / -2,
    frustumSize * aspect / 2,
    frustumSize / 2,
    frustumSize / -2,
    0.1,
    1000
  );
  camera.position.set(50, 50, 50);
  camera.lookAt(0, 0, 0);

  // Create renderer
  renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setSize(container.clientWidth, container.clientHeight);
  container.appendChild(renderer.domElement);

  // Add orbit controls
  controls = new THREE.OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;
  controls.dampingFactor = 0.05;

  // Create grid helper
  gridHelper = new THREE.GridHelper(
    DEFAULT_GRID_SIZE * GRID_SPACING,
    DEFAULT_GRID_SIZE,
    GRID_COLOR,
    GRID_COLOR
  );
  scene.add(gridHelper);

  // Add axes
  const axesHelper = new THREE.AxesHelper(10);
  scene.add(axesHelper);

  // Start render loop
  animate();

  // Handle resize
  window.addEventListener('resize', onWindowResize);

  console.log("[TREE] Visualization initialized");
  return true;
}

/**
 * Animation loop
 */
function animate() {
  requestAnimationFrame(animate);
  controls.update();
  renderer.render(scene, camera);
}

/**
 * Handle window resize
 */
function onWindowResize() {
  const container = document.querySelector('[data-component="canvas"]');
  if (!container) return;

  const aspect = container.clientWidth / container.clientHeight;
  const frustumSize = 100;

  camera.left = frustumSize * aspect / -2;
  camera.right = frustumSize * aspect / 2;
  camera.top = frustumSize / 2;
  camera.bottom = frustumSize / -2;
  camera.updateProjectionMatrix();

  renderer.setSize(container.clientWidth, container.clientHeight);
}

/**
 * Update grid size
 * @param {number} size - Grid dimension (cubic)
 */
export function updateGridSize(size) {
  if (gridHelper) {
    scene.remove(gridHelper);
  }
  
  gridHelper = new THREE.GridHelper(
    size * GRID_SPACING,
    size,
    GRID_COLOR,
    GRID_COLOR
  );
  scene.add(gridHelper);
}

/**
 * Clear the scene
 */
export function clearScene() {
  if (scene) {
    while(scene.children.length > 0) {
      scene.remove(scene.children[0]);
    }
  }
}
```

**Step 3: Integrate with FDTD controller**

Add to `Front/js/ui/fdtd/fdtd-controller.js`:
```javascript
import { initVisualization, updateGridSize } from "../visualization/tree.js";

// In initFDTDController():
const canvasInitialized = initVisualization();
if (!canvasInitialized) {
  console.warn("[FDTD] Visualization failed to initialize");
}
```

**Step 4: Test**
```bash
cd /home/dvill/BochicaHDL-Simulation/Suamox
cargo tauri dev
```

Expected: App starts, canvas panel shows gray background with grid lines.

---

## ⚠️ CRITICAL SAFETY RULES

### DO:
1. ✅ Test after EVERY file change with `cargo tauri dev`
2. ✅ Use inline constants (e.g., `const GRID_SIZE = 50;`)
3. ✅ Keep commits small (one feature per commit)
4. ✅ Check terminal output for `[JS]` logs (console forwarding)
5. ✅ Read `AGENT Backlog.md` for full context
6. ✅ Revert immediately if app doesn't start

### DON'T:
1. ❌ NEVER create `constants.js` or `logger.js` module files (caused circular dependencies)
2. ❌ NEVER batch multiple file changes without testing
3. ❌ NEVER assume import paths - verify they're correct
4. ❌ NEVER remove `console-forwarder.js`
5. ❌ NEVER modify `MEMORY.md`, `SOUL.md`, `TOOLS.md`, `AGENTS.md`

### If Something Breaks:
```bash
# Check what changed
git diff HEAD~1 --stat

# Revert last commit
git reset --hard HEAD~1

# Or revert specific file
git checkout HEAD~1 -- <file>
```

---

## 📚 Resources

**Full Backlog:** `/home/dvill/.openclaw/workspace/AGENT Backlog.md`  
**Lessons Learned:** `/home/dvill/.openclaw/workspace/memory/2026-04-03.md`  
**Current Branch:** `feature/fase1-architecture-refactor`

**Next Stories After 2.1:**
- Story 2.2: Material Visualization (color-code grid cells)
- Story 2.3: Probe Visualization (markers in 3D space)
- Story 3.1: Backend Selection UI (CPU/GPU dropdown)

---

## 🎬 Starting Commands

```bash
# 1. Navigate to project
cd /home/dvill/BochicaHDL-Simulation/Suamox

# 2. Verify current state
git status
git log --oneline -3

# 3. Read backlog
cat /home/dvill/.openclaw/workspace/AGENT\ Backlog.md

# 4. Start implementing Story 2.1
# Create Front/js/ui/visualization/ directory if needed
mkdir -p Front/js/ui/visualization

# 5. Create tree.js (use content above)
# 6. Modify fdtd-controller.js to call initVisualization()
# 7. Test: cargo tauri dev
```

---

**Good luck! Remember: test after EVERY change, keep commits small, and don't create new module files unless absolutely necessary.** 🚀

---

End of prompt for next agent.
