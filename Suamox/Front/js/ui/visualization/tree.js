// tree.js - THREE.js scene manager for FDTD grid visualization
import * as THREE from 'three';
import { OrbitControls } from 'three/addons/controls/OrbitControls.js';

let scene = null;

export function initVisualization(containerSelector = '[data-component="canvas"]') {
  const container = document.querySelector(containerSelector);
  if (!container) {
    console.error("[TREE] Container not found");
    return false;
  }

  if (scene !== null) return true;

  scene = new THREE.Scene();
  scene.background = new THREE.Color(0x1a1a2e);

  const aspect = container.clientWidth / container.clientHeight || 1;
  const camera = new THREE.OrthographicCamera(-50*aspect, 50*aspect, 50, -50, 0.1, 1000);
  camera.position.set(50, 50, 50);
  camera.lookAt(0, 0, 0);

  const renderer = new THREE.WebGLRenderer({ antialias: true });
  renderer.setSize(container.clientWidth || 400, container.clientHeight || 400);
  container.innerHTML = '';
  container.appendChild(renderer.domElement);

  const controls = new OrbitControls(camera, renderer.domElement);
  controls.enableDamping = true;

  const grid = new THREE.GridHelper(50, 50, 0x888888, 0x444444);
  scene.add(grid);
  scene.add(new THREE.AxesHelper(10));

  function animate() {
    requestAnimationFrame(animate);
    controls.update();
    renderer.render(scene, camera);
  }
  animate();

  console.log("[TREE] ✅ Visualization initialized");
  return true;
}
