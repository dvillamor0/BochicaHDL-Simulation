// Editor controller: manages editor view, semantic analysis, and tab interactions

import * as State from "../core/state.js";
import { createEditorView } from "./editor-view.js";
import { analyzeSV } from "../tauri/commands.js";
import { DEBOUNCE_DELAY_MS, DOM_READY_TIMEOUT_MS } from "../../constants.js";
import { info, debug, warn, error } from "../logger.js";

const EDITOR_MODULE = "EDITOR";

/**
 * Start the editor controller.
 * Waits for DOM to be ready before initializing.
 */
export function startEditorController() {
  debug(EDITOR_MODULE, "Controller start requested - checking DOM");

  const existing = document.getElementById("editor");
  if (existing) {
    initController();
    return;
  }

  // Wait for DOM to be injected via dynamic component loading
  const observer = new MutationObserver((mutations, obs) => {
    if (document.getElementById("editor")) {
      obs.disconnect();
      initController();
    }
  });
  observer.observe(document.body, { childList: true, subtree: true });

  // Fallback timeout in case editor element never appears
  setTimeout(() => {
    if (!document.getElementById("editor")) {
      warn(EDITOR_MODULE, "Editor element missing after timeout");
    }
  }, DOM_READY_TIMEOUT_MS);
}

/**
 * Safely parse semantic analysis result from backend.
 * Handles both string JSON and pre-parsed object responses.
 *
 * @param {*} result - Raw result from backend
 * @returns {{tokens: Array} | null} Parsed semantic data or null
 */
function parseSemanticResult(result) {
  if (!result) return null;

  try {
    // Backend may return JSON string or already-parsed object
    const parsed = typeof result === "string" ? JSON.parse(result) : result;

    // Normalize response format
    if (Array.isArray(parsed)) {
      return { tokens: parsed };
    }
    if (parsed.tokens) {
      return parsed;
    }
    return parsed;
  } catch (err) {
    warn(EDITOR_MODULE, "Failed to parse semantic result:", err);
    return null;
  }
}

/**
 * Initialize the editor controller with view and event handlers.
 */
function initController() {
  info(EDITOR_MODULE, "DOM ready, initializing controller");

  const view = createEditorView();

  // Semantic analysis cache: path -> semantic data
  const semanticCache = Object.create(null);
  let debounceTimer = null;
  let pendingAnalysisPath = null;

  /**
   * Handle editor input changes with debounced semantic analysis.
   *
   * @param {string} code - Current editor content
   */
  view.onInput((code) => {
    // Auto-create untitled file if no file is active
    let activeFile = State.getActiveFile();
    if (!activeFile) {
      State.openFile("untitled.v", "");
      activeFile = State.getActiveFile();
    }

    // Update state and render immediately
    State.updateContent(code);
    view.renderContent(code, semanticCache[activeFile.path] ?? null);

    // Cancel any pending analysis for the previous file
    if (debounceTimer) {
      clearTimeout(debounceTimer);
    }

    // Track which file we're analyzing
    pendingAnalysisPath = activeFile.path;

    // Debounce semantic analysis to avoid excessive backend calls
    debounceTimer = setTimeout(async () => {
      const raw = await analyzeSV(code);
      const semantic = parseSemanticResult(raw);

      // Store in cache
      semanticCache[pendingAnalysisPath] = semantic;

      // Only update view if user hasn't switched to a different file
      const currentFile = State.getActiveFile();
      if (currentFile && currentFile.path === pendingAnalysisPath) {
        view.renderContent(currentFile.content, semantic);
      }
    }, DEBOUNCE_DELAY_MS);
  });

  // Tab click: switch active file (cancel pending analysis)
  view.onTabClick((path) => {
    if (debounceTimer) {
      clearTimeout(debounceTimer);
      debounceTimer = null;
    }
    State.setActiveFile(path);
  });

  // Tab close: remove file from state and switch to another tab
  view.onTabClose((path) => {
    info(EDITOR_MODULE, `Closing tab: ${path}`);

    State.closeFile(path);
    view.removeTab(path);

    // If no file is active (closed the active tab), switch to another or create untitled
    const activeFile = State.getActiveFile();
    if (!activeFile) {
      const remainingTabs = document.querySelectorAll(".editor-tabs .tab");
      if (remainingTabs.length > 0) {
        // Activate first remaining tab
        const nextPath = remainingTabs[0].dataset.path;
        State.setActiveFile(nextPath);
      } else {
        // No tabs left: create new untitled file
        State.openFile("untitled.v", "");
      }
    }
  });

  // State event handlers

  State.on("file:opened", ({ path, content }) => {
    view.addTab(path);
    view.activateTab(path);
    view.renderContent(content, semanticCache[path] ?? null);
  });

  State.on("file:activated", ({ path, content }) => {
    view.activateTab(path);
    view.renderContent(content, semanticCache[path] ?? null);
  });

  State.on("file:updated", ({ path, content }) => {
    const activeFile = State.getActiveFile();
    if (activeFile && activeFile.path === path) {
      view.renderContent(content, semanticCache[path] ?? null);
    }
  });

  State.on("file:renamed", ({ oldPath, newPath }) => {
    info(EDITOR_MODULE, `Renamed tab: ${oldPath} -> ${newPath}`);
    view.renameTab(oldPath, newPath);

    // Migrate semantic cache to new path
    if (semanticCache[oldPath]) {
      semanticCache[newPath] = semanticCache[oldPath];
      delete semanticCache[oldPath];
    }
  });

  // Bootstrap: ensure at least one file is open
  if (!State.getActiveFile()) {
    info(EDITOR_MODULE, "Bootstrapping initial untitled file");
    State.openFile("untitled.v", "");
  }

  info(EDITOR_MODULE, "Controller fully initialized");
}
