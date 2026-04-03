// Application state management with event-driven architecture

import { UNTITLED_FILE_NAME } from "../constants.js";
import { debug, info, error, warn } from "../logger.js";

const STATE_MODULE = "STATE";

/**
 * Central application state object.
 * Contains file registry, active file tracking, workspace path, and event listeners.
 */
const state = {
  files: {},
  activeFile: null,
  workspace: null,
  fileTree: [],
  listeners: {},
  currentMode: "editor",
};

/**
 * Set a state property value and emit a change event.
 *
 * @param {string} key - State property name
 * @param {*} value - New value
 */
export function setState(key, value) {
  if (key in state) {
    state[key] = value;
    emit(`state:${key}`, value);
    debug(STATE_MODULE, `Set state.${key}`);
  } else {
    warn(STATE_MODULE, `Unknown state key: ${key}`);
  }
}

/**
 * Get a state property value.
 *
 * @param {string} key - State property name
 * @returns {*} The property value
 */
export function getState(key) {
  return state[key];
}

/**
 * Register an event listener.
 *
 * @param {string} event - Event name
 * @param {Function} fn - Callback function
 */
export function on(event, fn) {
  if (!state.listeners[event]) state.listeners[event] = [];
  state.listeners[event].push(fn);
  debug(STATE_MODULE, `Listener registered for '${event}'`);
}

/**
 * Emit an event with payload to all registered listeners.
 *
 * @param {string} event - Event name
 * @param {*} payload - Event payload
 */
export function emit(event, payload) {
  const listeners = state.listeners[event] || [];

  listeners.forEach((fn, idx) => {
    try {
      fn(payload);
    } catch (err) {
      error(STATE_MODULE, `Listener ${idx} for '${event}' failed:`, err);
    }
  });
}

/* ================= FILE MANAGEMENT ================= */

/**
 * Open a file and set it as the active file.
 * Creates a new file entry if it doesn't exist.
 *
 * @param {string} path - File path or name
 * @param {string} [content=""] - Initial file content
 * @throws {Error} If path is invalid
 * @emits file:opened - When a new file is created
 * @emits file:activated - When file becomes active
 */
export function openFile(path, content = "") {
  if (!path || typeof path !== "string") {
    throw new Error(`Invalid file path: ${path}`);
  }

  if (!state.files[path]) {
    state.files[path] = { content, path };
    emit("file:opened", { path, content });
    debug(STATE_MODULE, `Created new file: ${path}`);
  } else {
    debug(STATE_MODULE, `File already exists: ${path}`);
  }

  state.activeFile = path;
  emit("file:activated", { path, content: state.files[path].content });
}

/**
 * Set the active file by path.
 *
 * @param {string} path - File path
 * @returns {boolean} True if file exists and was activated
 */
export function setActiveFile(path) {
  if (!state.files[path]) {
    warn(STATE_MODULE, `Cannot activate non-existent file: ${path}`);
    return false;
  }

  state.activeFile = path;
  emit("file:activated", { path, content: state.files[path].content });
  return true;
}

/**
 * Update the content of the active file.
 *
 * @param {string} content - New file content
 * @emits file:updated - With updated path and content
 */
export function updateContent(content) {
  if (!state.activeFile) {
    warn(STATE_MODULE, "No active file to update");
    return;
  }

  state.files[state.activeFile].content = content;
  emit("file:updated", { path: state.activeFile, content });
}

/**
 * Rename a file (update its path in state).
 *
 * @param {string} oldPath - Current file path
 * @param {string} newPath - New file path
 * @emits file:renamed - With old and new paths
 */
export function renameFile(oldPath, newPath) {
  if (!state.files[oldPath]) {
    warn(STATE_MODULE, `Cannot rename non-existent file: ${oldPath}`);
    return;
  }

  if (!newPath || typeof newPath !== "string") {
    throw new Error(`Invalid new path: ${newPath}`);
  }

  state.files[newPath] = { ...state.files[oldPath], path: newPath };
  delete state.files[oldPath];

  if (state.activeFile === oldPath) {
    state.activeFile = newPath;
  }

  emit("file:renamed", { oldPath, newPath });
  info(STATE_MODULE, `Renamed: ${oldPath} -> ${newPath}`);
}

/**
 * Close a file and remove it from state.
 *
 * @param {string} path - File path to close
 * @returns {boolean} True if file was closed
 * @emits file:closed - With closed file path
 */
export function closeFile(path) {
  if (!state.files[path]) {
    warn(STATE_MODULE, `Cannot close non-existent file: ${path}`);
    return false;
  }

  delete state.files[path];

  if (state.activeFile === path) {
    state.activeFile = null;
  }

  emit("file:closed", { path });
  info(STATE_MODULE, `Closed file: ${path}`);
  return true;
}

/**
 * Get the currently active file.
 *
 * @returns {{path: string, content: string} | null} Active file or null
 */
export function getActiveFile() {
  if (!state.activeFile) return null;
  return {
    path: state.activeFile,
    content: state.files[state.activeFile].content,
  };
}

/* ================= WORKSPACE MANAGEMENT ================= */

/**
 * Set the current workspace directory.
 *
 * @param {string} path - Workspace directory path
 * @emits workspace:set - With workspace path
 */
export function setWorkspace(path) {
  state.workspace = path;
  emit("workspace:set", path);
  info(STATE_MODULE, `Workspace set: ${path}`);
}

/**
 * Get the current workspace directory.
 *
 * @returns {string | null} Workspace path or null
 */
export function getWorkspace() {
  return state.workspace;
}

/**
 * Set the file tree structure.
 *
 * @param {Array} tree - File tree array
 * @emits tree:updated - With new tree
 */
export function setFileTree(tree) {
  state.fileTree = tree;
  emit("tree:updated", tree);
  debug(STATE_MODULE, `File tree updated: ${tree.length} root items`);
}

/**
 * Get the current file tree.
 *
 * @returns {Array} File tree array
 */
export function getFileTree() {
  return state.fileTree;
}

/* ================= INITIALIZATION ================= */

/**
 * Initialize the application state.
 * Resets all state to default values.
 */
export function initState() {
  state.files = {};
  state.activeFile = null;
  state.workspace = null;
  state.fileTree = [];
  state.listeners = {};
  state.currentMode = "editor";
  info(STATE_MODULE, "State initialized");
}

export default state;
