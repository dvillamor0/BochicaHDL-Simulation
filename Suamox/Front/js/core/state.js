
/**
 * @module state
 * @description Central application state with event-driven architecture.
 * Manages files, workspace, and UI state.
 */

const state = {
  files: {},
  activeFile: null,
  workspace: null,
  fileTree: [],
  listeners: {},
  currentMode: 'editor',
};

/**
 * Set a state property and emit a change event.
 * @param {string} key - State property name
 * @param {*} value - New value
 */
export function setState(key, value) {
  if (key in state) {
    state[key] = value;
    emit(`state:${key}`, value);
  } else {
    console.warn(`[STATE] Unknown state key: ${key}`);
  }
}

/**
 * Get a state property value.
 * @param {string} key - State property name
 * @returns {*} The property value
 */
export function getState(key) {
  return state[key];
}

/**
 * Register an event listener.
 * @param {string} event - Event name
 * @param {Function} fn - Callback function
 */
export function on(event, fn) {
  if (!state.listeners[event]) state.listeners[event] = [];
  state.listeners[event].push(fn);
}

/**
 * Emit an event with payload to all registered listeners.
 * @param {string} event - Event name
 * @param {*} payload - Event payload
 */
export function emit(event, payload) {
  const listeners = state.listeners[event] || [];
  console.log(`[STATE] emit('${event}') - ${listeners.length} listeners`);
  
  listeners.forEach((fn, idx) => {
    console.log(`[STATE] Calling listener ${idx} for ${event}`);
    try { 
      fn(payload); 
      console.log(`[STATE] Listener ${idx} completed`);
    } catch (e) { 
      console.error(`[STATE] listener ${idx} error:`, e); 
    }
  });
}

/* FILES API */

/**
 * Open a file and set it as active. Creates new entry if it doesn't exist.
 * @param {string} path - File path or name
 * @param {string} [content=""] - Initial file content
 * @emits file:opened When a new file is created
 * @emits file:activated When file becomes active
 */
export function openFile(path, content = "") {
  console.log(`[STATE] openFile called: path=${path}, content length=${content.length}`);
  
  if (!state.files[path]) {
    console.log(`[STATE] Creating new file: ${path}`);
    state.files[path] = { content };
    console.log(`[STATE] File created, emitting file:opened`);
    emit("file:opened", { path, content });
  } else {
    console.log(`[STATE] File already exists: ${path}`);
  }
  
  state.activeFile = path;
  console.log(`[STATE] Active file set to: ${path}`);
  console.log(`[STATE] Emitting file:activated`);
  emit("file:activated", { path, content: state.files[path].content });
  console.log(`[STATE] openFile completed`);
}

export function setActiveFile(path) {
  if (!state.files[path]) return false;
  state.activeFile = path;
  emit("file:activated", { path, content: state.files[path].content });
  return true;
}

export function updateContent(content) {
  if (!state.activeFile) return;
  state.files[state.activeFile].content = content;
  emit("file:updated", { path: state.activeFile, content });
}

export function renameFile(oldPath, newPath) {
  if (!state.files[oldPath]) return;
  state.files[newPath] = state.files[oldPath];
  state.files[newPath].path = newPath;
  delete state.files[oldPath];
  
  if (state.activeFile === oldPath) {
    state.activeFile = newPath;
  }
  
  emit("file:renamed", { oldPath, newPath });
}

export function closeFile(path) {
  if (!state.files[path]) return false;
  
  delete state.files[path];
  
  if (state.activeFile === path) {
    state.activeFile = null;
  }
  
  emit("file:closed", { path });
  return true;
}

export function getActiveFile() {
  if (!state.activeFile) return null;
  return { path: state.activeFile, content: state.files[state.activeFile].content };
}

/* WORKSPACE */

export function setWorkspace(path) {
  state.workspace = path;
  emit("workspace:set", path);
}

export function getWorkspace() { return state.workspace; }

export function setFileTree(tree) {
  state.fileTree = tree;
  emit("tree:updated", tree);
}

export function getFileTree() { return state.fileTree; }

/* INIT */
export function initState() {
  console.log("[STATE] initialized (passive)");
}

export default state;
