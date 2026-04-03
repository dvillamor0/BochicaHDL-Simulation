
const state = {
  files: {},          
  activeFile: null,   
  workspace: null,
  fileTree: [],
  listeners: {},
  currentMode: 'editor',
};

// Setter for immutable state properties
export function setState(key, value) {
  if (key in state) {
    state[key] = value;
    emit(`state:${key}`, value);
  } else {
    console.warn(`[STATE] Unknown state key: ${key}`);
  }
}

// Getter
export function getState(key) {
  return state[key];
}

export function on(event, fn) {
  if (!state.listeners[event]) state.listeners[event] = [];
  state.listeners[event].push(fn);
}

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
