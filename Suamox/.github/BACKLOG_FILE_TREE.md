# Implementation Backlog - File Tree & Open Folder

**Date**: 2026-04-03  
**Priority**: HIGH  
**Estimated Effort**: 2-3 hours  
**Status**: READY FOR IMPLEMENTATION

---

## 📋 Context & Current State

### What Works ✅
- Editor displays files when opened via File > Open
- Syntax highlighting for Verilog works
- Mode switching (Editor/Simulation/Analysis/Debug) works
- Console forwarding to Tauri stdout works
- File state management (`State.openFile()`, `State.getActiveFile()`) works

### What's Missing ❌
1. **File tree panel is empty** - No directory tree visualization
2. **Open Folder doesn't work** - Menu item exists but no implementation
3. **No file navigation** - Can't browse project structure
4. **No workspace concept** - No "current folder" state

---

## 🎯 Requirements

### Feature 1: Open Folder
**User Story**: As a user, I want to open a folder so I can see all my project files in a tree view.

**Acceptance Criteria**:
- [ ] File > Open Folder opens native directory picker
- [ ] Selected folder becomes "workspace"
- [ ] File tree populates with folder contents
- [ ] Recursive file listing (all subdirectories)
- [ ] Filter to show only relevant files (.v, .sv, .vh, .fdtg, .stl, etc.)

### Feature 2: File Tree Display
**User Story**: As a user, I want to see a hierarchical file tree so I can navigate my project.

**Acceptance Criteria**:
- [ ] Tree shows folders (collapsible) and files
- [ ] Icons for folders and files (MDI icons)
- [ ] Click file → opens in editor
- [ ] Active file highlighted in tree
- [ ] Right-click context menu (future stretch goal)

### Feature 3: Workspace Management
**User Story**: As a user, I want the app to remember my workspace so I don't have to reopen it every time.

**Acceptance Criteria**:
- [ ] Current workspace path stored in state
- [ ] Display workspace name in titlebar or files panel header
- [ ] "Close Workspace" option (future)

---

## 🏗️ Architecture Context

### Existing Code Structure

**State Management** (`Suamox/Front/js/core/state.js`):
```javascript
const state = {
  files: {},           // { path: { content } }
  activeFile: null,    // Current file path
  workspace: null,     // ← NEEDS TO BE USED (currently unused)
  fileTree: [],        // ← NEEDS TO BE POPULATED
  listeners: {},
  currentMode: 'editor',
};

// Available functions:
export function openFile(path, content)  // ✅ Works
export function setActiveFile(path)      // ✅ Works
export function getActiveFile()          // ✅ Works
export function setWorkspace(path)       // ⚠️ Exists but not used
export function getWorkspace()           // ⚠️ Exists but not used
export function setFileTree(tree)        // ⚠️ Exists but not used
export function getFileTree()            // ⚠️ Exists but not used
export function on(event, fn)            // ✅ Works
export function emit(event, payload)     // ✅ Works
```

**Tauri Commands** (`Suamox/Front/js/tauri/commands.js`):
```javascript
// Already implemented:
export async function openDir() {
  // Opens directory picker
  // Reads directory recursively
  // Emits 'workspace:loaded' event
  // BUT: Not connected to UI!
}
```

**Editor Controller** (`Suamox/Front/js/ui/editor/editor-controller.js`):
- Listens to `file:opened`, `file:activated`, `file:updated` events
- Renders files in editor when state changes

**Files Panel HTML** (`Suamox/Front/components/files.html`):
```html
<div class="files-header">
  <input id="file-search" type="text" placeholder="Buscar archivo..." />
</div>
<div id="file-tree" class="file-tree">
  <div class="hint">Seleccione una carpeta raíz</div>
</div>
```

---

## 🔧 Implementation Plan

### Step 1: Fix Open Folder Command (15 min)

**File**: `Suamox/Front/js/tauri/commands.js`

**Current Issue**: `openDir()` exists but doesn't populate state.fileTree

**Fix**:
```javascript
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
    const tree = await readDir(dir, { recursive: true });
    console.log(`[CMD] Read ${tree.length} items from directory`);

    // Sanitize tree (remove BigInt, circular refs)
    const safeTree = JSON.parse(JSON.stringify(tree));

    // Populate state
    State.setFileTree(safeTree);
    State.emit('workspace:loaded', { dir, tree: safeTree });

    console.log("[CMD] Workspace loaded successfully");
  } catch (err) {
    console.error("[CMD] Failed to read directory:", err);
  }
}
```

---

### Step 2: Create File Tree Renderer (45 min)

**File**: `Suamox/Front/js/ui/files.js` (CREATE NEW)

**Purpose**: Render file tree from state.fileTree into the files panel

**Implementation**:
```javascript
import * as State from "../core/state.js";

let fileTreeEl = null;
let searchInput = null;

export function initFilesPanel() {
  console.log("[FilesPanel] Initializing...");

  fileTreeEl = document.getElementById("file-tree");
  searchInput = document.getElementById("file-search");

  if (!fileTreeEl) {
    console.error("[FilesPanel] file-tree element not found!");
    return;
  }

  // Listen for workspace loaded
  State.on("workspace:loaded", ({ dir, tree }) => {
    console.log(`[FilesPanel] Workspace loaded: ${dir}`);
    renderTree(tree);
  });

  // Listen for state changes
  State.on("file:activated", ({ path }) => {
    highlightFileInTree(path);
  });

  // Search functionality
  if (searchInput) {
    searchInput.addEventListener("input", (e) => {
      filterTree(e.target.value);
    });
  }

  console.log("[FilesPanel] ✓ Initialized");
}

function renderTree(tree) {
  if (!fileTreeEl) return;

  fileTreeEl.innerHTML = "";

  if (!tree || tree.length === 0) {
    fileTreeEl.innerHTML = '<div class="hint">Empty directory</div>';
    return;
  }

  const rootUl = document.createElement("ul");
  rootUl.className = "tree-root";

  tree.forEach(item => {
    const li = renderTreeItem(item);
    if (li) rootUl.appendChild(li);
  });

  fileTreeEl.appendChild(rootUl);
}

function renderTreeItem(item, depth = 0) {
  const li = document.createElement("li");
  li.className = "tree-item";
  li.dataset.path = item.path || item.name;
  li.style.paddingLeft = `${depth * 16}px`;

  if (item.children && item.children.length > 0) {
    // It's a directory
    li.classList.add("tree-folder");

    const div = document.createElement("div");
    div.className = "tree-node";
    div.innerHTML = `
      <i class="mdi mdi-folder"></i>
      <span class="tree-label">${item.name}</span>
      <i class="mdi mdi-chevron-down tree-toggle"></i>
    `;

    const ul = document.createElement("ul");
    ul.className = "tree-children";

    item.children.forEach(child => {
      const childLi = renderTreeItem(child, depth + 1);
      if (childLi) ul.appendChild(childLi);
    });

    div.addEventListener("click", () => {
      ul.classList.toggle("collapsed");
      const toggle = div.querySelector(".tree-toggle");
      toggle.classList.toggle("mdi-chevron-down");
      toggle.classList.toggle("mdi-chevron-right");
    });

    li.appendChild(div);
    li.appendChild(ul);
  } else {
    // It's a file
    li.classList.add("tree-file");

    const div = document.createElement("div");
    div.className = "tree-node";

    const icon = getFileIcon(item.name);
    div.innerHTML = `
      <i class="mdi mdi-${icon}"></i>
      <span class="tree-label">${item.name}</span>
    `;

    div.addEventListener("click", () => {
      openFileFromTree(item.path || item.name);
    });

    li.appendChild(div);
  }

  return li;
}

function getFileIcon(filename) {
  const ext = filename.split(".").pop().toLowerCase();

  const iconMap = {
    "v": "file-code",
    "sv": "file-code",
    "vh": "file-code",
    "svh": "file-code",
    "fdtg": "file-document",
    "stl": "cube-outline",
    "txt": "file-text",
    "md": "language-markdown",
  };

  return iconMap[ext] || "file";
}

async function openFileFromTree(path) {
  console.log(`[FilesPanel] Opening file from tree: ${path}`);

  const { readTextFile } = window.__TAURI__.fs;
  if (!readTextFile) {
    console.error("[FilesPanel] Tauri fs API not available");
    return;
  }

  try {
    const content = await readTextFile(path);
    const name = path.split(/[/\\]/).pop();

    State.openFile(name, content);
    State.setActiveFile(name);

    console.log(`[FilesPanel] File opened: ${name}`);
  } catch (err) {
    console.error(`[FilesPanel] Failed to open file ${path}:`, err);
  }
}

function highlightFileInTree(path) {
  if (!fileTreeEl) return;

  // Remove previous highlights
  fileTreeEl.querySelectorAll(".tree-file.active").forEach(el => {
    el.classList.remove("active");
  });

  // Find and highlight matching file
  const fileNode = fileTreeEl.querySelector(`[data-path="${path}"]`);
  if (fileNode) {
    fileNode.classList.add("active");
    fileNode.scrollIntoView({ behavior: "smooth", block: "nearest" });
  }
}

function filterTree(query) {
  if (!fileTreeEl) return;

  const items = fileTreeEl.querySelectorAll(".tree-item");
  const lowerQuery = query.toLowerCase();

  items.forEach(item => {
    const label = item.querySelector(".tree-label");
    if (!label) return;

    const name = label.textContent.toLowerCase();
    if (lowerQuery === "" || name.includes(lowerQuery)) {
      item.style.display = "";
    } else {
      item.style.display = "none";
    }
  });
}
```

---

### Step 3: Connect Files Panel to Boot (10 min)

**File**: `Suamox/Front/js/core/boot.js`

**Add**:
```javascript
import { initFilesPanel } from "../ui/files.js";
console.log("[BOOT] imported files panel");

// In boot() function, after startEditorController():
console.log("[BOOT] Starting files panel...");
initFilesPanel();
```

---

### Step 4: Add CSS for File Tree (20 min)

**File**: `Suamox/Front/css/components.css`

**Add**:
```css
/* File Tree Styles */
.files-header {
  padding: 8px 12px;
  background: rgba(10, 12, 18, 0.95);
  border-bottom: 1px solid rgba(255, 255, 255, 0.05);
}

#file-search {
  width: 100%;
  padding: 6px 10px;
  background: rgba(20, 24, 32, 0.8);
  border: 1px solid rgba(255, 255, 255, 0.1);
  border-radius: 6px;
  color: var(--text);
  font-size: 12px;
  outline: none;
}

#file-search:focus {
  border-color: var(--green);
}

.file-tree {
  flex: 1;
  overflow-y: auto;
  padding: 8px 0;
}

.file-tree .hint {
  padding: 20px;
  text-align: center;
  color: var(--muted);
  font-size: 12px;
}

.tree-root {
  list-style: none;
  margin: 0;
  padding: 0;
}

.tree-item {
  margin: 0;
  padding: 0;
}

.tree-node {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  cursor: pointer;
  font-size: 13px;
  color: var(--text);
  transition: background 0.15s ease;
}

.tree-node:hover {
  background: rgba(255, 255, 255, 0.05);
}

.tree-folder .tree-node {
  font-weight: 600;
  color: var(--cyan);
}

.tree-file .tree-node {
  color: var(--text);
}

.tree-file.active .tree-node {
  background: linear-gradient(90deg, rgba(127, 29, 29, 0.3), rgba(6, 78, 59, 0.3));
  border-left: 3px solid var(--green);
}

.tree-label {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.tree-toggle {
  font-size: 16px;
  transition: transform 0.2s ease;
}

.tree-children {
  list-style: none;
  margin: 0;
  padding: 0;
}

.tree-children.collapsed {
  display: none;
}

.tree-item i.mdi {
  font-size: 16px;
  color: var(--muted);
}

.tree-folder > .tree-node > i.mdi-folder {
  color: var(--yellow);
}
```

---

### Step 5: Update Menu Handler (5 min)

**File**: `Suamox/Front/js/tauri/menu.js`

**Verify** this case exists in the switch statement:
```javascript
case "file_open_folder": Actions.openDir(); break;
```

---

## 🧪 Testing Checklist

After implementation, verify:

- [ ] File > Open Folder opens native dialog
- [ ] Selecting a folder populates the file tree
- [ ] Folders are collapsible/expandable
- [ ] Clicking a file opens it in the editor
- [ ] Active file is highlighted in tree
- [ ] Search filters the tree
- [ ] Tree shows correct icons for file types
- [ ] Workspace path is stored in state
- [ ] No console errors

---

## 📦 Files to Create/Modify

**Create**:
- `Suamox/Front/js/ui/files.js` (NEW - file tree renderer)

**Modify**:
- `Suamox/Front/js/tauri/commands.js` (fix openDir)
- `Suamox/Front/js/core/boot.js` (init files panel)
- `Suamox/Front/css/components.css` (tree styles)
- `Suamox/Front/js/tauri/menu.js` (verify handler)

---

## 🔗 Dependencies & APIs

**Tauri APIs Used**:
- `window.__TAURI__.dialog.open()` - Directory picker
- `window.__TAURI__.fs.readDir(path, { recursive: true })` - Read directory

**State Events**:
- `workspace:loaded` - Emitted when folder is opened
- `file:activated` - Emitted when file is selected

**MDI Icons**:
- `mdi-folder` - Folder icon
- `mdi-file-code` - Verilog files
- `mdi-file-document` - FDTDG files
- `mdi-cube-outline` - STL files

---

## 🚨 Common Pitfalls

1. **BigInt serialization error**: `JSON.parse(JSON.stringify(tree))` fixes this
2. **Tauri API not available**: Check `window.__TAURI__` exists before using
3. **File tree not rendering**: Verify `#file-tree` element exists in DOM
4. **Files not opening**: Check `readTextFile` is imported in commands.js
5. **Icons not showing**: Ensure MDI font is loaded (already in index.html)

---

## 📚 Reference Code

**Similar implementation**: `editor-controller.js` shows pattern for:
- State event listening
- DOM element queries
- Error handling

**State management**: See `state.js` for:
- `setWorkspace()`, `setFileTree()` functions
- Event emission pattern

---

## ✅ Definition of Done

- [ ] File tree renders correctly
- [ ] Open Folder works end-to-end
- [ ] Clicking files opens them in editor
- [ ] Search filters work
- [ ] All commits atomic with clear messages
- [ ] No console errors
- [ ] Code documented in English
- [ ] Tested on real directory with .v files

---

**Ready for implementation. All context provided.**
