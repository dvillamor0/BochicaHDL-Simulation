const T = window.__TAURI__;
if (!T) {
  console.error("TAURI API NOT FOUND");
}

// Configuration constants
const LOG_PREVIEW_LENGTH = 500; // Max characters for tree debug logging

// core
const invoke = T?.core?.invoke;
const getCurrent = () => T?.window?.getCurrentWindow?.();

// plugins
const fs = T?.fs;
const dialog = T?.dialog;

const open = dialog?.open;
const save = dialog?.save;

const readTextFile = fs?.readTextFile;
const writeTextFile = fs?.writeTextFile;
const writeFile = fs?.writeFile;
const readDir = fs?.readDir;

import * as State from "../core/state.js";

/* ================= UTILS ================= */
function assertAPI(name, fn) {
  if (!fn) {
    console.error(`[TAURI] Missing API: ${name}`);
    return false;
  }
  return true;
}

/* ================= FILE ================= */

export async function newFile() {
  console.log("[CMD] newFile called");
  console.log("[CMD] Calling State.openFile...");
  State.openFile("untitled.v", "// TODO: new file template\n");
  console.log("[CMD] State.openFile completed");
  
  // Verify file was created
  const active = State.getActiveFile();
  console.log("[CMD] Active file after newFile:", active);
}

export async function openFile() {
  console.log("[CMD] openFile");

  if (!assertAPI("dialog.open", open)) return;

  const path = await open({
    filters: [
      { name: "All Supported Files", extensions: ["v", "sv", "vh", "svh", "fdtg", "stl", "txt"] },
      { name: "Verilog/SystemVerilog", extensions: ["v", "sv", "vh", "svh"] },
      { name: "FDTDG Models", extensions: ["fdtg"] },
      { name: "STL Models", extensions: ["stl"] },
      { name: "Text Files", extensions: ["txt"] },
      { name: "All Files", extensions: ["*"] },
    ]
  });

  if (!path) return;

  if (!assertAPI("fs.readTextFile", readTextFile)) return;

  try {
    const data = await readTextFile(path);
    // normalize name as basename
    const name = path.split(/[/\\]/).pop();
    State.openFile(name, data);
    console.log(`[CMD] Opened file: ${name} (${data.length} bytes)`);
  } catch (err) {
    console.error(`[CMD] Failed to read file ${path}:`, err);
  }
}

/**
 * Recursively read a directory and build a nested tree.
 * Tauri v2 readDir({ recursive: true }) returns a flat list,
 * so we manually recurse to build proper hierarchy.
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
        console.warn(`[CMD] Failed to read subdir ${subPath}:`, err);
        node.children = [];
      }
    } else {
      node.children = [];
    }

    result.push(node);
  }

  return result;
}

export async function openDir() {
  console.log("[CMD] openDir called");

  if (!assertAPI("dialog.open", open)) return;
  if (!assertAPI("fs.readDir", readDir)) return;

  const dir = await open({ directory: true });
  if (!dir) {
    console.log("[CMD] Directory selection cancelled");
    return;
  }

  console.log(`[CMD] Opening directory: ${dir}`);
  State.setWorkspace(dir);

  try {
    const tree = await readDirRecursive(dir);
    console.log(`[CMD] Read tree with ${tree.length} root items`);

    // Sanitize tree (remove BigInt, circular refs)
    const safeTree = JSON.parse(JSON.stringify(tree));
    console.log(`[CMD] Tree structure:`, JSON.stringify(safeTree, null, 2).substring(0, LOG_PREVIEW_LENGTH));

    // Populate state
    State.setFileTree(safeTree);
    State.emit("workspace:loaded", { dir, tree: safeTree });

    console.log("[CMD] Workspace loaded successfully");
  } catch (err) {
    console.error("[CMD] Failed to read directory:", err);
  }
}

export async function saveFile() {
  console.log("[CMD] saveFile");

  const f = State.getActiveFile();
  if (!f) return;

  if (!assertAPI("dialog.save", save)) return;
  if (!assertAPI("fs.writeTextFile", writeTextFile)) return;

  // Use workspace as default directory
  const workspace = State.getWorkspace();
  const defaultPath = workspace ? `${workspace}/${f.path}` : f.path;

  const result = await save({ defaultPath });
  console.log(`[CMD] save dialog result:`, result, typeof result);
  if (!result) return;

  // Tauri v2 dialog.save returns string path or null
  const path = typeof result === 'string' ? result : result.path;
  console.log(`[CMD] Resolved path: ${path}`);
  if (!path) return;

  await writeTextFile(path, f.content);
  
  // Update file name if path changed (Save As scenario)
  const newPath = path.replace(workspace ? `${workspace}/` : '', '');
  if (newPath !== f.path) {
    State.renameFile(f.path, newPath);
  }
  
  console.log(`[CMD] File saved: ${path}`);
}

export async function saveFileAs() {
  console.log("[CMD] saveFileAs");

  const f = State.getActiveFile();
  if (!f) return;

  if (!assertAPI("dialog.save", save)) return;
  if (!assertAPI("fs.writeTextFile", writeTextFile)) return;

  const path = await save();
  if (!path) return;

  await writeTextFile(path, f.content);
  console.log(`[CMD] File saved as: ${path}`);
}

export function exit() {
  console.log("[CMD] exit");

  const win = getCurrent();
  if (!win) {
    console.warn("[TAURI] getCurrentWindow not available");
    return;
  }

  win.close();
}

/* ================= EDIT ================= */

export function find() {
  console.warn("TODO: implement Find dialog");
}

export function replace() {
  console.warn("TODO: implement Replace dialog");
}

export async function analyzeSV(source) {
  if (!invoke) {
    console.warn("[EDITOR] invoke not available");
    return null;
  }

  try {
    const result = await invoke("sv_analyze", { source });
    console.log("[SV_ANALYZE RESULT]", result);
    return result;
  } catch (err) {
    console.error("[EDITOR] sv_analyze failed:", err);
    return null;
  }
}

/* ================= SIMULATION ================= */

export async function runSim() {
  console.log("[CMD] runSim");

  if (!assertAPI("core.invoke", invoke)) return;

  const f = State.getActiveFile();
  if (!f) return;

  await invoke("run_simulation", { code: f.content });
}

export function pauseSim() {
  console.warn("TODO: implement simulation pause");
  if (invoke) invoke("pause_simulation");
}

export function stopSim() {
  console.log("[CMD] stopSim");
  if (invoke) invoke("stop_simulation");
}

export function stepSim() {
  console.warn("TODO: implement step simulation");
  if (invoke) invoke("step_simulation");
}

/* ================= FDTD SIMULATION ================= */

export async function initFDTD(dims, cellSize) {
  console.log("[FDTD] initFDTD", { dims, cellSize });

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("init_fdtd", { dims, cellSize });
    console.log("[FDTD] Grid initialized:", result);
    State.emit("fdtd:grid-initialized", { dims, cellSize });
    return result;
  } catch (err) {
    console.error("[FDTD] init_fdtd failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

export async function runFDTDSteps(numSteps) {
  console.log("[FDTD] runFDTDSteps", numSteps);

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("run_fdtd_steps", { numSteps });
    console.log("[FDTD] Steps completed:", result);
    State.emit("fdtd:steps-completed", { numSteps });
    return result;
  } catch (err) {
    console.error("[FDTD] run_fdtd_steps failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

export async function getSimulationResults() {
  console.log("[FDTD] getSimulationResults");

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("get_simulation_results");
    const data = JSON.parse(result);
    console.log("[FDTD] Results:", data);
    State.emit("fdtd:results", data);
    return data;
  } catch (err) {
    console.error("[FDTD] get_simulation_results failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

export async function addProbe(name, position) {
  console.log("[FDTD] addProbe", { name, position });

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    const result = await invoke("add_probe", { name, position });
    console.log("[FDTD] Probe added:", result);
    State.emit("fdtd:probe-added", { name, position });
    return result;
  } catch (err) {
    console.error("[FDTD] add_probe failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}

export async function selectBackend(backend) {
  console.log("[FDTD] selectBackend", backend);

  if (!assertAPI("core.invoke", invoke)) return;

  try {
    // Need to add this command to backend first
    const result = await invoke("select_backend", { backend });
    console.log("[FDTD] Backend selected:", result);
    State.emit("fdtd:backend-selected", backend);
    return result;
  } catch (err) {
    console.error("[FDTD] select_backend failed:", err);
    State.emit("fdtd:error", err);
    throw err;
  }
}