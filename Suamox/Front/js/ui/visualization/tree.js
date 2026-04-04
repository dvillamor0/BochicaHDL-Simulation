// tree.js - THREE.js scene manager for FDTD grid visualization

// Configuration constants (inline to avoid circular dependencies)
const DEFAULT_GRID_SIZE = 50;
const GRID_SPACING = 1.0; // World units per grid cell
const GRID_COLOR = 0x888888;
const BACKGROUND_COLOR = 0x1a1a2e;

let scene = null;
let camera = null;
let renderer = null;
let controls = null;
let gridHelper = null;
let axesHelper = null;

/**
 * Initialize THREE.js scene in canvas container.
 * @param {string} containerSelector - CSS selector for canvas container
 * @returns {boolean} true if initialization succeeded
 */
export function initVisualization(containerSelector = '[data-component="canvas"]') {
  const container = document.querySelector(containerSelector);
  if (!container) {
    console.error("[TREE] Canvas container not found:", containerSelector);
    return false;
  }

  // Guard against double init
  if (scene !== null) {
    console.warn("[TREE] Visualization already initialized, skipping");
    return true;
  }

  // Create scene
  scene = new THREE.Scene();
  scene.background = new THREE.Color(BACKGROUND_COLOR);

  // Setup camera (orthographic for grid view)
  const aspect = container.clientWidth / container.clientHeight || 1;
  const frustumSize = 100;
  camera = new THREE.OrthographicCamera(
    (frustumSize * aspect) / -2,
    (frustumSize * aspect) / 2,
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
  axesHelper = new THREE.AxesHelper(10);
  scene.add(axesHelper);

  // Start render loop
  animate();

  // Handle resize
  window.addEventListener('resize', onWindowResize);

  console.log("[TREE] Visualization initialized successfully");
  return true;
}

/**
 * Animation loop
 */
function animate() {
  requestAnimationFrame(animate);
  if (controls) controls.update();
  if (renderer && scene && camera) {
    renderer.render(scene, camera);
  }
}

/**
 * Handle window resize
 */
function onWindowResize() {
  const container = document.querySelector('[data-component="canvas"]');
  if (!container) return;

  const aspect = container.clientWidth / container.clientHeight || 1;
  const frustumSize = 100;

  camera.left = (frustumSize * aspect) / -2;
  camera.right = (frustumSize * aspect) / 2;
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
  if (!scene || !gridHelper) {
    console.warn("[TREE] Scene not initialized, cannot update grid");
    return;
  }

  scene.remove(gridHelper);

  gridHelper = new THREE.GridHelper(
    size * GRID_SPACING,
    size,
    GRID_COLOR,
    GRID_COLOR
  );
  scene.add(gridHelper);

  console.log("[TREE] Grid size updated to", size);
}

/**
 * Clear the scene (keep camera and renderer)
 */
export function clearScene() {
  if (!scene) return;

  while (scene.children.length > 0) {
    scene.remove(scene.children[0]);
  }

  console.log("[TREE] Scene cleared");
}

/**
 * Get the THREE scene instance (for advanced renderers)
 * @returns {THREE.Scene|null}
 */
export function getScene() {
  return scene;
}

/**
 * Get the camera instance
 * @returns {THREE.Camera|null}
 */
export function getCamera() {
  return camera;
}
