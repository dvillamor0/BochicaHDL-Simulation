// tree.js - THREE.js scene manager for FDTD grid visualization
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

const DEFAULT_GRID_SIZE = 50;
const GRID_SPACING = 1.0;
const GRID_COLOR = 0x888888;
const BACKGROUND_COLOR = 0x1a1a2e;

let scene = null;
let camera = null;
let renderer = null;
let controls = null;
let gridHelper = null;

export function initVisualization(containerSelector = '[data-component="canvas"]') {
  const container = document.querySelector(containerSelector);
  if (!container) {
    console.error("[TREE] Container not found:", containerSelector);
    return false;
  }

  if (scene !== null) {
    return true; // Already initialized
  }

  // Scene
  scene = new THREE.Scene();
  scene.background = new THREE.Color(BACKGROUND_COLOR);

  // Camera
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

  // Renderer
  renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setSize(container.clientWidth, container.clientHeight);
  container.appendChild(renderer.domElement);

  // Controls
  controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;

  // Grid
  gridHelper = new THREE.GridHelper(DEFAULT_GRID_SIZE * GRID_SPACING, DEFAULT_GRID_SIZE, GRID_COLOR, GRID_COLOR);
  scene.add(gridHelper);

  // Axes
  const axes = new THREE.AxesHelper(10);
  scene.add(axes);

  // Animate
  function animate() {
    requestAnimationFrame(animate);
    if (controls) controls.update();
    if (renderer && scene && camera) renderer.render(scene, camera);
  }
  animate();

  // Resize
  window.addEventListener('resize', () => {
    const w = container.clientWidth;
    const h = container.clientHeight;
    const aspect2 = w / h || 1;
    camera.left = (frustumSize * aspect2) / -2;
    camera.right = (frustumSize * aspect2) / 2;
    camera.top = frustumSize / 2;
    camera.bottom = frustumSize / -2;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  });

  console.log("[TREE] Visualization initialized");
  return true;
}
