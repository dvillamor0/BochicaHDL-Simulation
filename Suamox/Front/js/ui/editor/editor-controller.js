import * as State from "../../core/state.js";

// Configuration constants
const DOM_READY_TIMEOUT_MS = 2000; // Timeout for DOM readiness check
import { createEditorView } from "./editor-view.js";
import { analyzeSV } from "../../tauri/commands.js";

/**
 * Start the editor controller.
 * Waits for DOM to be ready before initializing.
 */
export function startEditorController() {
  console.log("[EditorController] start called — checking DOM now");

  const existing = document.getElementById("editor");
  if (existing) {
    initController();
    return;
  }

  const observer = new MutationObserver((m, o) => {
    if (document.getElementById("editor")) {
      o.disconnect();
      initController();
    }
  });
  observer.observe(document.body, { childList: true, subtree: true });

  setTimeout(() => {
    if (!document.getElementById("editor")) {
      console.warn("[EditorController] editor element still missing after 2s");
    }
  }, DOM_READY_TIMEOUT_MS);
}

function safeParseSemantic(result) {
  // Result may already be an object (if backend returned JSON)
  // or it may be a JSON string (current case)
  if (!result) return null;
  try {
    if (typeof result === "string") {
      const parsed = JSON.parse(result);
      // Normalize response: if parsed is array of tokens, wrap in { tokens: [...] }
      if (Array.isArray(parsed)) return { tokens: parsed };
      if (parsed.tokens) return parsed;
      return parsed;
    }
    // Already an object
    return result;
  } catch (e) {
    console.warn("[EditorController] parse semantic failed:", e, result);
    return null;
  }
}

function initController() {
  console.log("[EditorController] DOM ready, initializing");
  const view = createEditorView();
  const semanticByFile = Object.create(null);
  let debounceTimer = null;

  view.onInput(code => {
    console.log("[EDITOR INPUT] length=", code.length);

    // autocreate file if none
    let active = State.getActiveFile();
    if (!active) {
      State.openFile("untitled.v", "");
      active = State.getActiveFile();
    }

    State.updateContent(code);
    view.renderContent(code, semanticByFile[active.path] ?? null);

    if (debounceTimer) clearTimeout(debounceTimer);
    debounceTimer = setTimeout(async () => {
      console.log("[SV_ANALYZE] invoking backend");
      const raw = await analyzeSV(code);
      console.log("[SV_ANALYZE] raw result:", raw);

      const semantic = safeParseSemantic(raw);
      semanticByFile[active.path] = semantic;

      const nowActive = State.getActiveFile();
      if (nowActive && nowActive.path === active.path) {
        view.renderContent(nowActive.content, semantic);
      }
    }, 220); // Debounce delay in ms - balances responsiveness vs backend load
  });

  view.onTabClick(path => {
    // Cancel pending analysis to avoid race condition
    if (debounceTimer) clearTimeout(debounceTimer);
    State.setActiveFile(path);
  });
  
  view.onTabClose(path => {
    console.log(`[EditorController] Closing tab: ${path}`);
    
    // Close file in state
    State.closeFile(path);
    view.removeTab(path);
    
    // If closing the active file, switch to another or create untitled
    const active = State.getActiveFile();
    if (!active) {
      // Get remaining open files from tabs
      const tabs = document.querySelectorAll(".editor-tabs .tab");
      if (tabs.length > 0) {
        // Activate the first remaining tab
        const nextPath = tabs[0].dataset.path;
        State.setActiveFile(nextPath);
      } else {
        // No tabs left, create untitled
        State.openFile("untitled.v", "");
      }
    }
  });

  State.on("file:opened", ({ path, content }) => {
    view.addTab(path);
    view.activateTab(path);
    view.renderContent(content, semanticByFile[path] ?? null);
  });

  State.on("file:activated", ({ path, content }) => {
    view.activateTab(path);
    view.renderContent(content, semanticByFile[path] ?? null);
  });

  State.on("file:updated", ({ path, content }) => {
    const active = State.getActiveFile();
    if (active && active.path === path) view.renderContent(content, semanticByFile[path] ?? null);
  });

  State.on("file:renamed", ({ oldPath, newPath }) => {
    console.log(`[EditorController] Renamed tab: ${oldPath} -> ${newPath}`);
    view.renameTab(oldPath, newPath);
    
    // Migrate semantic data
    if (semanticByFile[oldPath]) {
      semanticByFile[newPath] = semanticByFile[oldPath];
      delete semanticByFile[oldPath];
    }
  });

  // boot file if none (idempotent)
  if (!State.getActiveFile()) {
    console.log("[EditorController] bootstrapping initial untitled file");
    State.openFile("untitled.v", "");
  }

  console.log("[EditorController] fully wired");
}
