import { highlight } from "./lexer.js";

export function createEditorView() {
  const editor = document.getElementById("editor");
  const highlightEl = document.getElementById("highlight");
  const linesEl = document.getElementById("lines");
  const tabsEl = document.querySelector(".editor-tabs");

  if (!editor || !highlightEl || !linesEl || !tabsEl) {
    console.warn("[EditorView] DOM not ready - elements missing");
    console.log("[EditorView] editor:", !!editor, "highlight:", !!highlightEl, "lines:", !!linesEl, "tabs:", !!tabsEl);
  }
  
  let inputCallback = null;
  let tabClickCallback = null;

  // copy vital computed styles so layers align
  function syncStyles() {
    if (!editor || !highlightEl || !linesEl) return;
    const cs = window.getComputedStyle(editor);

    // properties that must match
    const props = [
      "font-family", "font-size", "line-height",
      "padding-top", "padding-right", "padding-bottom", "padding-left",
      "box-sizing", "tab-size", "white-space"
    ];
    for (const p of props) {
      highlightEl.style.setProperty(p, cs.getPropertyValue(p));
      linesEl.style.setProperty(p, cs.getPropertyValue(p));
    }

    // ensure code-layer uses same width/font metrics
    highlightEl.style.position = "absolute";
    highlightEl.style.left = editor.offsetLeft + "px";
  }

  function renderContent(code, semantic) {
    if (!editor) return;
    // set editor content first
    editor.value = code;
    // render highlight WITHOUT adding extra newlines
    highlightEl.innerHTML = highlight(code, semantic);
    renderLines(code);
    syncScroll();
    syncStyles();
  }

  function renderLines(code) {
    if (!linesEl) return;
    const count = code.split(/\r\n|\r|\n/).length;
    let out = "";
    for (let i = 1; i <= count; i++) out += i + "\n";
    linesEl.textContent = out;
  }

  function syncScroll() {
    if (!editor) return;
    highlightEl.scrollTop = editor.scrollTop;
    highlightEl.scrollLeft = editor.scrollLeft;
    linesEl.scrollTop = editor.scrollTop;
  }

  editor.addEventListener("scroll", () => requestAnimationFrame(syncScroll));
  
  // Setup input listener
  editor.addEventListener("input", () => {
    if (inputCallback) {
      inputCallback(editor.value);
    }
  });

  function addTab(path) {
    if (!tabsEl) return;
    if (tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`)) return;
    const tab = document.createElement("div");
    tab.className = "tab";
    tab.dataset.path = path;
    
    const name = path.split(/[/\\]/).pop();
    const nameLabel = document.createElement("span");
    nameLabel.className = "tab-label";
    nameLabel.textContent = name;
    tab.appendChild(nameLabel);
    
    const closeBtn = document.createElement("span");
    closeBtn.className = "tab-close";
    closeBtn.innerHTML = "&times;";
    closeBtn.title = "Close tab";
    closeBtn.addEventListener("click", (e) => {
      e.stopPropagation();
      tab.dispatchEvent(new CustomEvent("tabclose", { 
        detail: { path },
        bubbles: true 
      }));
    });
    tab.appendChild(closeBtn);
    
    const dot = document.createElement("span");
    dot.className = "status-dot";
    tab.prepend(dot);
    tabsEl.appendChild(tab);
  }

  function removeTab(path) {
    if (!tabsEl) return;
    const tab = tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`);
    if (tab) tab.remove();
  }

  function activateTab(path) {
    if (!tabsEl) return;
    tabsEl.querySelectorAll(".tab").forEach(t => t.classList.remove("active"));
    const el = tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`);
    if (el) el.classList.add("active");
  }

  function renameTab(oldPath, newPath) {
    if (!tabsEl) return;
    const tab = tabsEl.querySelector(`[data-path="${CSS.escape(oldPath)}"]`);
    if (!tab) return;
    
    // Update data-path attribute
    tab.dataset.path = newPath;
    
    // Update label
    const nameLabel = tab.querySelector(".tab-label");
    if (nameLabel) {
      const newName = newPath.split(/[/\\]/).pop();
      nameLabel.textContent = newName;
    }
  }

  function onInput(fn) {
    if (!editor) return;
    editor.addEventListener("input", () => fn(editor.value));
  }

  function onTabClick(fn) {
    if (!tabsEl) return;
    tabsEl.addEventListener("click", e => {
      const tab = e.target.closest(".tab");
      if (!tab) return;
      // Don't activate if close button was clicked
      if (e.target.closest(".tab-close")) return;
      fn(tab.dataset.path);
    });
  }

  function onTabClose(fn) {
    if (!tabsEl) return;
    tabsEl.addEventListener("tabclose", e => {
      fn(e.detail.path);
    });
  }

  // expose a method to force style sync (useful on resize or font change)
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
