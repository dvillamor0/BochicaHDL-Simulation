// tree.js - THREE.js scene manager for FDTD grid visualization
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

let scene = null;
let renderer = null;
let camera = null;

/**
 * Initialize THREE.js scene in the canvas container.
 * Respects existing layout — does NOT clear container content.
 * @param {string} containerSelector - CSS selector for container element
 * @returns {boolean} true if successful
 */
export function initVisualization(containerSelector = '[data-component="canvas"]') {
  const container = document.querySelector(containerSelector);
  if (!container) {
    console.error("[TREE] Container not found:", containerSelector);
    return false;
  }

  // Guard against double init
  if (scene !== null) {
    return true;
  }

  // Get container dimensions — use actual size, no fallbacks
  const width = container.clientWidth;
  const height = container.clientHeight;
  
  if (width === 0 || height === 0) {
    console.warn("[TREE] Container has zero size, deferring init");
    // Schedule retry after layout settles
    setTimeout(() => {
      if (scene === null) initVisualization(containerSelector);
    }, 200);
    return false;
  }

  // Create scene with theme-aware background
  scene = new THREE.Scene();
  // Use CSS custom property or default dark background
  const bg = getComputedStyle(container).backgroundColor || '#1a1a2e';
  scene.background = new THREE.Color(bg);

  // Camera — orthographic for grid view
  const aspect = width / height;
  const frustumSize = Math.max(width, height);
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

  // Renderer — append canvas, don't clear container
  renderer = new THREE.WebGLRenderer({ 
    antialias: true,
    alpha: true // Allow CSS background to show through
  });
  renderer.setSize(width, height);
  renderer.setPixelRatio(window.devicePixelRatio || 1);
  
  // Style canvas to fit container
  const canvas = renderer.domElement;
  canvas.style.display = 'block';
  canvas.style.width = '100%';
  canvas.style.height = '100%';
  canvas.style.position = 'absolute';
  canvas.style.top = '0';
  canvas.style.left = '0';
  
  // Ensure container is positioned for absolute children
  if (getComputedStyle(container).position === 'static') {
    container.style.position = 'relative';
  }
  
  container.appendChild(canvas);

  // Orbit controls
  const controls = new OrbitControls(camera, canvas);
  controls.enableDamping = true;
  controls.dampingFactor = 0.05;

  // Grid helper — neutral gray, no hard colors
  const gridSize = 50;
  const gridDivisions = 50;
  const gridColor = 0x666666; // Neutral gray
  const centerColor = 0x999999;
  const grid = new THREE.GridHelper(gridSize, gridDivisions, centerColor, gridColor);
  scene.add(grid);

  // Axes helper
  const axes = new THREE.AxesHelper(10);
  scene.add(axes);

  // Animation loop
  function animate() {
    requestAnimationFrame(animate);
    controls.update();
    renderer.render(scene, camera);
  }
  animate();

  // Handle resize — update camera and renderer
  const onResize = () => {
    const w = container.clientWidth;
    const h = container.clientHeight;
    if (w === 0 || h === 0) return;
    
    const aspect2 = w / h;
    const fs = Math.max(w, h);
    camera.left = (fs * aspect2) / -2;
    camera.right = (fs * aspect2) / 2;
    camera.top = fs / 2;
    camera.bottom = fs / -2;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  };
  
  window.addEventListener('resize', onResize);
  
  // Also observe container size changes
  if (typeof ResizeObserver !== 'undefined') {
    const observer = new ResizeObserver(onResize);
    observer.observe(container);
  }

  console.log("[TREE] ✅ Visualization initialized", width, "x", height);
  return true;
}

/**
 * Clean up resources
 */
export function disposeVisualization() {
  if (renderer) {
    renderer.dispose();
    renderer = null;
  }
  scene = null;
  camera = null;
}
