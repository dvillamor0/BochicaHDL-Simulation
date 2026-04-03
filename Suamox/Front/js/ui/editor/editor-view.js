// Editor view: manages the visual editor component, tabs, and rendering

import { highlight } from "./lexer.js";
import { TREE_INDENT_PX } from "../../constants.js";
import { debug, warn } from "../../logger.js";

const VIEW_MODULE = "EDITOR_VIEW";

/**
 * Create and initialize the editor view.
 *
 * @returns {Object} Editor view API with render, tab, and event methods
 */
export function createEditorView() {
  const editor = document.getElementById("editor");
  const highlightEl = document.getElementById("highlight");
  const linesEl = document.getElementById("lines");
  const tabsEl = document.querySelector(".editor-tabs");

  if (!editor || !highlightEl || !linesEl || !tabsEl) {
    warn(VIEW_MODULE, "DOM elements missing - editor may not function");
    debug(VIEW_MODULE, "Missing elements:", {
      editor: !!editor,
      highlight: !!highlightEl,
      lines: !!linesEl,
      tabs: !!tabsEl,
    });
  }

  /**
   * Synchronize computed styles between editor layers for proper alignment.
   */
  function syncStyles() {
    if (!editor || !highlightEl || !linesEl) return;

    const computedStyle = window.getComputedStyle(editor);

    // CSS properties that must match across all editor layers
    const requiredProps = [
      "font-family",
      "font-size",
      "line-height",
      "padding-top",
      "padding-right",
      "padding-bottom",
      "padding-left",
      "box-sizing",
      "tab-size",
      "white-space",
    ];

    for (const prop of requiredProps) {
      const value = computedStyle.getPropertyValue(prop);
      highlightEl.style.setProperty(prop, value);
      linesEl.style.setProperty(prop, value);
    }

    // Ensure highlight layer is positioned absolutely over editor
    highlightEl.style.position = "absolute";
    highlightEl.style.left = editor.offsetLeft + "px";
  }

  /**
   * Render source code with syntax highlighting.
   *
   * @param {string} code - Source code to render
   * @param {*} semantic - Semantic analysis data for highlighting
   */
  function renderContent(code, semantic) {
    if (!editor) return;

    editor.value = code;
    highlightEl.innerHTML = highlight(code, semantic);
    renderLines(code);
    syncScroll();
    syncStyles();
  }

  /**
   * Render line numbers in the gutter.
   *
   * @param {string} code - Source code to count lines from
   */
  function renderLines(code) {
    if (!linesEl) return;

    const lineCount = code.split(/\r\n|\r|\n/).length;
    let lineNumbers = "";
    for (let i = 1; i <= lineCount; i++) {
      lineNumbers += i + "\n";
    }
    linesEl.textContent = lineNumbers;
  }

  /**
   * Synchronize scroll position across all editor layers.
   */
  function syncScroll() {
    if (!editor) return;

    highlightEl.scrollTop = editor.scrollTop;
    highlightEl.scrollLeft = editor.scrollLeft;
    linesEl.scrollTop = editor.scrollTop;
  }

  // Scroll synchronization
  editor.addEventListener("scroll", () => requestAnimationFrame(syncScroll));

  /**
   * Add a tab for the given file path.
   * Does nothing if tab already exists.
   *
   * @param {string} path - File path
   */
  function addTab(path) {
    if (!tabsEl) return;

    // Prevent duplicate tabs
    if (tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`)) {
      return;
    }

    const tab = document.createElement("div");
    tab.className = "tab";
    tab.dataset.path = path;

    const fileName = path.split(/[/\\]/).pop();

    const nameLabel = document.createElement("span");
    nameLabel.className = "tab-label";
    nameLabel.textContent = fileName;
    tab.appendChild(nameLabel);

    const closeBtn = document.createElement("span");
    closeBtn.className = "tab-close";
    closeBtn.innerHTML = "&times;";
    closeBtn.title = "Close tab";
    closeBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      tab.dispatchEvent(
        new CustomEvent("tabclose", {
          detail: { path },
          bubbles: true,
        })
      );
    });
    tab.appendChild(closeBtn);

    // Modified status indicator dot
    const modifiedDot = document.createElement("span");
    modifiedDot.className = "status-dot";
    tab.prepend(modifiedDot);

    tabsEl.appendChild(tab);
    debug(VIEW_MODULE, `Tab added: ${path}`);
  }

  /**
   * Remove a tab by path.
   *
   * @param {string} path - File path of tab to remove
   */
  function removeTab(path) {
    if (!tabsEl) return;

    const tab = tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`);
    if (tab) {
      tab.remove();
      debug(VIEW_MODULE, `Tab removed: ${path}`);
    }
  }

  /**
   * Activate a tab by path (highlight as current).
   *
   * @param {string} path - File path of tab to activate
   */
  function activateTab(path) {
    if (!tabsEl) return;

    tabsEl.querySelectorAll(".tab").forEach((t) => t.classList.remove("active"));
    const targetTab = tabsEl.querySelector(
      `[data-path="${CSS.escape(path)}"]`
    );
    if (targetTab) {
      targetTab.classList.add("active");
    }
  }

  /**
   * Rename a tab (update its path and label).
   *
   * @param {string} oldPath - Current file path
   * @param {string} newPath - New file path
   */
  function renameTab(oldPath, newPath) {
    if (!tabsEl) return;

    const tab = tabsEl.querySelector(`[data-path="${CSS.escape(oldPath)}"]`);
    if (!tab) {
      warn(VIEW_MODULE, `Tab not found for rename: ${oldPath}`);
      return;
    }

    // Update data attribute
    tab.dataset.path = newPath;

    // Update visible label
    const nameLabel = tab.querySelector(".tab-label");
    if (nameLabel) {
      const newFileName = newPath.split(/[/\\]/).pop();
      nameLabel.textContent = newFileName;
    }

    debug(VIEW_MODULE, `Tab renamed: ${oldPath} -> ${newPath}`);
  }

  /**
   * Register input change handler.
   *
   * @param {Function} fn - Callback receiving current editor value
   */
  function onInput(fn) {
    if (!editor) return;
    editor.addEventListener("input", () => fn(editor.value));
  }

  /**
   * Register tab click handler.
   *
   * @param {Function} fn - Callback receiving clicked tab's path
   */
  function onTabClick(fn) {
    if (!tabsEl) return;

    tabsEl.addEventListener("click", (e) => {
      const tab = e.target.closest(".tab");
      if (!tab) return;

      // Ignore clicks on close button (handled separately)
      if (e.target.closest(".tab-close")) return;

      fn(tab.dataset.path);
    });
  }

  /**
   * Register tab close handler.
   *
   * @param {Function} fn - Callback receiving closed tab's path
   */
  function onTabClose(fn) {
    if (!tabsEl) return;

    tabsEl.addEventListener("tabclose", (e) => {
      fn(e.detail.path);
    });
  }

  // Sync styles on window resize to maintain alignment
  window.addEventListener("resize", syncStyles);

  return {
    renderContent,
    addTab,
    removeTab,
    activateTab,
    renameTab,
    onInput,
    onTabClick,
    onTabClose,
    syncStyles,
  };
}
