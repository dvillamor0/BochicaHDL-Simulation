// Tauri command handlers for file operations, editing, and simulation

import * as State from "../core/state.js";
import {
  FILE_FILTERS,
  UNTITLED_FILE_NAME,
  DEFAULT_VERILOG_TEMPLATE,
} from "../constants.js";
import { info, error, warn } from "../logger.js";

const CMD_MODULE = "CMD";
const FDTD_MODULE = "FDTD";

/* ================= TAURI API INITIALIZATION ================= */

const T = window.__TAURI__;
if (!T) {
  error(CMD_MODULE, "Tauri API not found - running outside Tauri context?");
}

// Core Tauri APIs
const invoke = T?.core?.invoke;
const getCurrentWindow = () => T?.window?.getCurrentWindow?.();

// Plugin APIs
const fs = T?.fs;
const dialog = T?.dialog;

const openDialog = dialog?.open;
const saveDialog = dialog?.save;
const readTextFile = fs?.readTextFile;
const writeTextFile = fs?.writeTextFile;
const readDir = fs?.readDir;

/* ================= UTILITIES ================= */

/**
 * Assert that a Tauri API function is available.
 *
 * @param {string} name - API name for error message
 * @param {Function} fn - API function reference
 * @returns {boolean} True if API is available
 */
function assertAPI(name, fn) {
  if (!fn) {
    error(CMD_MODULE, `Missing Tauri API: ${name}`);
    return false;
  }
  return true;
}

/**
 * Extract basename from a file path.
 *
 * @param {string} path - Full file path
 * @returns {string} Filename without directory
 */
function getBasename(path) {
  return path.split(/[/\\]/).pop();
}

/**
 * Extract relative path from workspace.
 *
 * @param {string} fullPath - Absolute file path
 * @param {string} workspace - Workspace directory
 * @returns {string} Relative path or original if not in workspace
 */
function getRelativePath(fullPath, workspace) {
  if (workspace && fullPath.startsWith(workspace + "/")) {
    return fullPath.slice(workspace.length + 1);
  }
  return fullPath;
}

/* ================= FILE OPERATIONS ================= */

/**
 * Create a new untitled file.
 */
export async function newFile() {
  info(CMD_MODULE, "Creating new file");
  State.openFile(UNTITLED_FILE_NAME, DEFAULT_VERILOG_TEMPLATE);
  info(CMD_MODULE, `New file created: ${UNTITLED_FILE_NAME}`);
}

/**
 * Open a file via dialog and load its content.
 */
export async function openFile() {
  info(CMD_MODULE, "Opening file dialog");

  if (!assertAPI("dialog.open", openDialog)) return;

  const path = await openDialog({ filters: FILE_FILTERS });
  if (!path) {
    info(CMD_MODULE, "File open cancelled");
    return;
  }

  if (!assertAPI("fs.readTextFile", readTextFile)) return;

  try {
    const content = await readTextFile(path);
    const name = getBasename(path);
    State.openFile(name, content);
    info(CMD_MODULE, `Opened file: ${name} (${content.length} bytes)`);
  } catch (err) {
    error(CMD_MODULE, `Failed to read file ${path}:`, err);
  }
}

/**
 * Recursively read a directory and build a nested tree structure.
 * Tauri v2 readDir returns flat list, so we manually recurse.
 *
 * @param {string} dirPath - Directory path to read
 * @returns {Promise<Array>} Nested tree structure
 */
async function readDirRecursive(dirPath) {
  const entries = await readDir(dirPath);
  const result = [];

  for (const entry of entries) {
    const node = { ...entry };

    if (entry.isDirectory) {
      const subPath = `${dirPath}/${entry.name}`;
      try {
        node.children = await readDirRecursive(subPath);
      } catch (err) {
        warn(CMD_MODULE, `Failed to read subdir ${subPath}:`, err);
        node.children = [];
      }
    } else {
      node.children = [];
    }

    result.push(node);
  }

  return result;
}

/**
 * Open a directory via dialog and populate the file tree.
 */
export async function openDir() {
  info(CMD_MODULE, "Opening directory dialog");

  if (!assertAPI("dialog.open", openDialog)) return;
  if (!assertAPI("fs.readDir", readDir)) return;

  const dir = await openDialog({ directory: true });
  if (!dir) {
    info(CMD_MODULE, "Directory selection cancelled");
    return;
  }

  info(CMD_MODULE, `Opening directory: ${dir}`);
  State.setWorkspace(dir);

  try {
    const tree = await readDirRecursive(dir);
    const safeTree = JSON.parse(JSON.stringify(tree));

    State.setFileTree(safeTree);
    State.emit("workspace:loaded", { dir, tree: safeTree });

    info(CMD_MODULE, `Workspace loaded: ${tree.length} root items`);
  } catch (err) {
    error(CMD_MODULE, "Failed to read directory:", err);
  }
}

/**
 * Save the active file to disk.
 * If the save path differs from the current path, renames the file.
 */
export async function saveFile() {
  info(CMD_MODULE, "Saving file");

  const activeFile = State.getActiveFile();
  if (!activeFile) {
    warn(CMD_MODULE, "No active file to save");
    return;
  }

  if (!assertAPI("dialog.save", saveDialog)) return;
  if (!assertAPI("fs.writeTextFile", writeTextFile)) return;

  const workspace = State.getWorkspace();
  const defaultPath = workspace
    ? `${workspace}/${activeFile.path}`
    : activeFile.path;

  const result = await saveDialog({ defaultPath });
  if (!result) {
    info(CMD_MODULE, "Save cancelled");
    return;
  }

  // Tauri v2 dialog.save returns string path or object with path property
  const path = typeof result === "string" ? result : result.path;
  if (!path) {
    error(CMD_MODULE, "Invalid save path");
    return;
  }

  await writeTextFile(path, activeFile.content);

  // Update file name in state if path changed (Save As scenario)
  const newPath = getRelativePath(path, workspace);
  if (newPath !== activeFile.path) {
    State.renameFile(activeFile.path, newPath);
    info(CMD_MODULE, `File renamed: ${activeFile.path} -> ${newPath}`);
  }

  info(CMD_MODULE, `File saved: ${path}`);
}

/**
 * Save the active file with a new name (Save As).
 */
export async function saveFileAs() {
  info(CMD_MODULE, "Save As dialog");

  const activeFile = State.getActiveFile();
  if (!activeFile) {
    warn(CMD_MODULE, "No active file to save");
    return;
  }

  if (!assertAPI("dialog.save", saveDialog)) return;
  if (!assertAPI("fs.writeTextFile", writeTextFile)) return;

  const path = await saveDialog();
  if (!path) {
    info(CMD_MODULE, "Save As cancelled");
    return;
  }

  await writeTextFile(path, activeFile.content);
  info(CMD_MODULE, `File saved as: ${path}`);
}

/**
 * Exit the application by closing the main window.
 */
export function exit() {
  info(CMD_MODULE, "Exiting application");

  const win = getCurrentWindow();
  if (!win) {
    error(CMD_MODULE, "Window API not available");
    return;
  }

  win.close();
}

/* ================= EDIT OPERATIONS ================= */

/**
 * Open find dialog (not yet implemented).
 */
export function find() {
  warn(CMD_MODULE, "Find dialog not yet implemented");
}

/**
 * Open replace dialog (not yet implemented).
 */
export function replace() {
  warn(CMD_MODULE, "Replace dialog not yet implemented");
}

/**
 * Analyze SystemVerilog source code and return semantic tokens.
 *
 * @param {string} source - SystemVerilog source code
 * @returns {Promise<Array|null>} Semantic tokens or null on error
 */
export async function analyzeSV(source) {
  if (!invoke) {
    warn(CMD_MODULE, "Invoke API not available");
    return null;
  }

  try {
    const result = await invoke("sv_analyze", { source });
    return result;
  } catch (err) {
    error(CMD_MODULE, "sv_analyze failed:", err);
    return null;
  }
}

/* ================= SIMULATION COMMANDS ================= */

/**
 * Run simulation on the active file.
 */
export async function runSim() {
  info(CMD_MODULE, "Running simulation");

  if (!assertAPI("core.invoke", invoke)) return;

  const activeFile = State.getActiveFile();
  if (!activeFile) {
    warn(CMD_MODULE, "No active file to simulate");
    return;
  }

  await invoke("run_simulation", { code: activeFile.content });
}

/**
 * Pause the running simulation (not yet implemented).
 */
export function pauseSim() {
  warn(CMD_MODULE, "Pause simulation not yet implemented");
  if (invoke) invoke("pause_simulation");
}

/**
 * Stop the running simulation.
 */
export function stopSim() {
  info(CMD_MODULE, "Stopping simulation");
  if (invoke) invoke("stop_simulation");
}

/**
 * Step through simulation one timestep (not yet implemented).
 */
export function stepSim() {
  warn(CMD_MODULE, "Step simulation not yet implemented");
  if (invoke) invoke("step_simulation");
}

/* ================= FDTD SIMULATION ================= */

/**
 * Initialize FDTD grid with dimensions and cell size.
 *
 * @param {[number, number, number]} dims - Grid dimensions [nx, ny, nz]
 * @param {[number, number, number]} cellSize - Cell size in meters [dx, dy, dz]
 * @returns {Promise<string>} Success message
 * @throws {Error} If initialization fails
 */
export async function initFDTD(dims, cellSize) {
  info(FDTD_MODULE, "Initializing FDTD grid", { dims, cellSize });

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("init_fdtd", { dims, cellSize });
    info(FDTD_MODULE, "Grid initialized:", result);
    State.emit("fdtd:grid-initialized", { dims, cellSize });
    return result;
  } catch (err) {
    error(FDTD_MODULE, "init_fdtd failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

/**
 * Run FDTD simulation for specified number of timesteps.
 *
 * @param {number} numSteps - Number of timesteps to run
 * @returns {Promise<string>} Completion message
 * @throws {Error} If simulation fails
 */
export async function runFDTDSteps(numSteps) {
  info(FDTD_MODULE, `Running ${numSteps} FDTD steps`);

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("run_fdtd_steps", { numSteps });
    info(FDTD_MODULE, "Steps completed:", result);
    State.emit("fdtd:steps-completed", { numSteps });
    return result;
  } catch (err) {
    error(FDTD_MODULE, "run_fdtd_steps failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

/**
 * Get FDTD simulation results.
 *
 * @returns {Promise<Object>} Simulation results object
 * @throws {Error} If fetching results fails
 */
export async function getSimulationResults() {
  info(FDTD_MODULE, "Fetching simulation results");

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("get_simulation_results");
    const data = JSON.parse(result);
    info(FDTD_MODULE, "Results received");
    State.emit("fdtd:results", data);
    return data;
  } catch (err) {
    error(FDTD_MODULE, "get_simulation_results failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

/**
 * Add a probe to the FDTD simulation.
 *
 * @param {string} name - Probe name
 * @param {[number, number, number]} position - Probe position [x, y, z]
 * @returns {Promise<string>} Success message
 * @throws {Error} If adding probe fails
 */
export async function addProbe(name, position) {
  info(FDTD_MODULE, "Adding probe", { name, position });

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("add_probe", { name, position });
    info(FDTD_MODULE, "Probe added:", result);
    State.emit("fdtd:probe-added", { name, position });
    return result;
  } catch (err) {
    error(FDTD_MODULE, "add_probe failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

/**
 * Select FDTD computation backend (CPU/GPU).
 *
 * @param {string} backend - Backend identifier ("cpu" or "gpu")
 * @returns {Promise<string>} Success message
 * @throws {Error} If backend selection fails
 */
export async function selectBackend(backend) {
  info(FDTD_MODULE, `Selecting backend: ${backend}`);

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("select_backend", { backend });
    info(FDTD_MODULE, "Backend selected:", result);
    State.emit("fdtd:backend-selected", backend);
    return result;
  } catch (err) {
    error(FDTD_MODULE, "select_backend failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}
