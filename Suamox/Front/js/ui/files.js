import * as State from "../core/state.js";

// Configuration constants
const DOM_RETRY_INTERVAL_MS = 100; // Poll interval for DOM element detection
const TREE_INDENT_PX = 16; // Indentation per nesting level in file tree
const LOG_PREVIEW_LENGTH = 500; // Max characters for tree debug logging

let fileTreeEl = null;
let searchInput = null;

export function initFilesPanel() {
  console.log("[FilesPanel] Initializing...");

  // Wait for DOM to be ready (components loaded via fetch)
  const tryInit = () => {
    fileTreeEl = document.getElementById("file-tree");
    searchInput = document.getElementById("file-search");

    if (!fileTreeEl) {
      console.warn("[FilesPanel] file-tree element not found, retrying...");
      setTimeout(tryInit, DOM_RETRY_INTERVAL_MS);
      return;
    }

    // Listen for workspace loaded
    State.on("workspace:loaded", ({ dir, tree }) => {
      console.log(`[FilesPanel] Workspace loaded: ${dir}`);
      console.log(`[FilesPanel] Tree:`, JSON.stringify(tree, null, 2).substring(0, LOG_PREVIEW_LENGTH));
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
  };

  tryInit();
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

function renderTreeItem(item, depth = 0, parentPath = "") {
  const li = document.createElement("li");
  li.className = "tree-item";
  
  // Build full relative path
  const relPath = parentPath ? `${parentPath}/${item.name}` : item.name;
  li.dataset.path = relPath;
  li.style.paddingLeft = `${depth * TREE_INDENT_PX}px`;

  if (item.isDirectory || (item.children && item.children.length > 0)) {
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

    const children = item.children || [];
    children.forEach(child => {
      const childLi = renderTreeItem(child, depth + 1, relPath);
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
      openFileFromTree(relPath);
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

async function openFileFromTree(relativePath) {
  console.log(`[FilesPanel] Opening file from tree: ${relativePath}`);

  const { readTextFile } = window.__TAURI__.fs;
  if (!readTextFile) {
    console.error("[FilesPanel] Tauri fs API not available");
    return;
  }

  // Build absolute path from workspace
  const workspace = State.getWorkspace();
  if (!workspace) {
    console.error("[FilesPanel] No workspace set");
    return;
  }

  const absolutePath = `${workspace}/${relativePath}`;
  console.log(`[FilesPanel] Absolute path: ${absolutePath}`);

  try {
    const content = await readTextFile(absolutePath);
    const name = relativePath.split(/[/\\]/).pop();

    State.openFile(name, content);
    State.setActiveFile(name);

    console.log(`[FilesPanel] File opened: ${name}`);
  } catch (err) {
    console.error(`[FilesPanel] Failed to open file ${absolutePath}:`, err);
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
