/* FDTD Simulation Controller */

import * as Cmd from "../tauri/commands.js";
import * as State from "../../core/state.js";
import { initVisualization } from "../visualization/tree.js";

// Default simulation parameters
const DEFAULT_GRID_SIZE = 50; // Default grid dimension (nx, ny, nz)
const DEFAULT_TIMESTEPS = 100; // Default number of simulation steps
const DEFAULT_PROBE_POSITION = 25; // Default probe X/Y position

export function initFDTDController() {
  console.log("[FDTD] Initializing controller");

  // Initialize 3D visualization
  const canvasInitialized = initVisualization();
  if (!canvasInitialized) {
    console.warn("[FDTD] Visualization failed to initialize");
  }

  // DOM should be ready since loadUI() completed in boot
  bindControls();
  registerEventListeners();
}

function bindControls() {
  // Init Grid button
  const initBtn = document.getElementById("fdtd-init-btn");
  if (initBtn) {
    initBtn.addEventListener("click", handleInitGrid);
  }

  // Add Probe button
  const addProbeBtn = document.getElementById("fdtd-add-probe-btn");
  if (addProbeBtn) {
    addProbeBtn.addEventListener("click", handleAddProbe);
  }

  // Run button
  const runBtn = document.getElementById("fdtd-run-btn");
  if (runBtn) {
    runBtn.addEventListener("click", handleRunFDTD);
  }

  // Get Results button
  const resultsBtn = document.getElementById("fdtd-results-btn");
  if (resultsBtn) {
    resultsBtn.addEventListener("click", handleGetResults);
  }
}

function registerEventListeners() {
  State.on("fdtd:grid-initialized", (data) => {
    updateStatus(`Grid initialized: ${data.dims[0]}×${data.dims[1]}×${data.dims[2]}`, "success");
  });

  State.on("fdtd:steps-completed", (data) => {
    updateStatus(`Completed ${data.numSteps} timesteps`, "success");
  });

  State.on("fdtd:results", (data) => {
    updateStatus("Results retrieved successfully", "success");
    displayResults(data);
  });

  State.on("fdtd:probe-added", (data) => {
    updateStatus(`Probe "${data.name}" added at ${JSON.stringify(data.position)}`, "success");
    addProbeToList(data);
  });

  State.on("fdtd:error", (err) => {
    updateStatus(`Error: ${err}`, "error");
  });
}

async function handleInitGrid() {
  const nx = parseInt(document.getElementById("fdtd-nx").value) || DEFAULT_GRID_SIZE;
  const ny = parseInt(document.getElementById("fdtd-ny").value) || DEFAULT_GRID_SIZE;
  const nz = parseInt(document.getElementById("fdtd-nz").value) || 1;

  const dx = parseFloat(document.getElementById("fdtd-dx").value) || 1e-9;
  const dy = parseFloat(document.getElementById("fdtd-dy").value) || 1e-9;
  const dz = parseFloat(document.getElementById("fdtd-dz").value) || 1e-9;

  updateStatus("Initializing FDTD grid...", "info");

  try {
    await Cmd.initFDTD([nx, ny, nz], [dx, dy, dz]);
  } catch (err) {
    console.error("[FDTD] Failed to init grid:", err);
  }
}

async function handleRunFDTD() {
  const numSteps = parseInt(document.getElementById("fdtd-steps").value) || DEFAULT_TIMESTEPS;

  updateStatus(`Running ${numSteps} timesteps...`, "info");

  try {
    await Cmd.runFDTDSteps(numSteps);
  } catch (err) {
    console.error("[FDTD] Failed to run:", err);
  }
}

async function handleGetResults() {
  updateStatus("Retrieving simulation results...", "info");

  try {
    await Cmd.getSimulationResults();
  } catch (err) {
    console.error("[FDTD] Failed to get results:", err);
  }
}

async function handleAddProbe() {
  const name = prompt("Probe name:", `probe_${Date.now()}`);
  if (!name) return;

  const x = parseInt(prompt("X position:", String(DEFAULT_PROBE_POSITION))) || DEFAULT_PROBE_POSITION;
  const y = parseInt(prompt("Y position:", String(DEFAULT_PROBE_POSITION))) || DEFAULT_PROBE_POSITION;
  const z = parseInt(prompt("Z position:", "0")) || 0;

  try {
    await Cmd.addProbe(name, [x, y, z]);
  } catch (err) {
    console.error("[FDTD] Failed to add probe:", err);
  }
}

function updateStatus(message, type = "info") {
  const statusBar = document.getElementById("fdtd-status");
  if (!statusBar) return;

  statusBar.className = `status-bar ${type}`;
  statusBar.innerHTML = `<i class="mdi mdi-${getStatusIcon(type)}"></i> ${message}`;
}

function getStatusIcon(type) {
  switch (type) {
    case "success":
      return "check-circle";
    case "error":
      return "alert-circle";
    case "info":
    default:
      return "information";
  }
}

function displayResults(data) {
  console.log("[FDTD] Displaying results:", data);

  // Update probe list with latest data
  if (data.probes && data.probes.length > 0) {
    const probeList = document.getElementById("fdtd-probes");
    if (probeList) {
      probeList.innerHTML = "";
      data.probes.forEach((probe) => {
        addProbeDataToList(probe);
      });
    }
  }

  // TODO: Add visualization of field slices
  if (data.field_slices) {
    console.log("[FDTD] Field slices available:", data.field_slices.dims);
    // Future: render slices in canvas component
  }
}

function addProbeToList(data) {
  const probeList = document.getElementById("fdtd-probes");
  if (!probeList) return;

  const probeItem = document.createElement("div");
  probeItem.className = "probe-item";
  probeItem.innerHTML = `
    <div class="probe-name"><i class="mdi mdi-chart-line"></i> ${data.name}</div>
    <div class="probe-data">Position: [${data.position.join(", ")}]</div>
  `;

  probeList.appendChild(probeItem);
}

function addProbeDataToList(probe) {
  const probeList = document.getElementById("fdtd-probes");
  if (!probeList) return;

  const existingItem = probeList.querySelector(`[data-probe-name="${probe.name}"]`);
  if (existingItem) {
    // Update existing
    const maxValue = probe.data.length > 0 ? Math.max(...probe.data) : 0;
    const rmsValue = calculateRMS(probe.data);
    existingItem.innerHTML = `
      <div class="probe-name"><i class="mdi mdi-chart-line"></i> ${probe.name}</div>
      <div class="probe-data">Samples: ${probe.data.length} | Max: ${maxValue.toFixed(4)} | RMS: ${rmsValue.toFixed(4)}</div>
    `;
  }
}

function calculateRMS(data) {
  if (data.length === 0) return 0;
  const sumSq = data.reduce((sum, val) => sum + val * val, 0);
  return Math.sqrt(sumSq / data.length);
}
