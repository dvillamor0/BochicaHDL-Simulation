// editor-view.js - Enhanced Verilog editor with syntax highlighting
import * as State from "../../core/state.js";
import { highlight, generateLineNumbers } from "./syntax-highlighter.js";

let editorEl = null;
let highlightEl = null;
let linesEl = null;
let tabsEl = null;
let debounceTimer = null;
let inputCallback = null;

export function createEditorView() {
  console.log("[EditorView] Initializing...");
  
  // Support both old IDs (from master) and new IDs
  editorEl = document.getElementById("editor") || document.getElementById("code-input");
  highlightEl = document.getElementById("highlight") || document.getElementById("code-highlight");
  linesEl = document.getElementById("lines") || document.getElementById("line-numbers");
  tabsEl = document.querySelector(".editor-tabs");

  if (!editorEl) {
    console.warn("[EditorView] Creating editor elements...");
    createEditorElements();
  }

  if (!editorEl || !highlightEl || !linesEl) {
    console.error("[EditorView] Critical elements missing!");
    return;
  }

  setupEventListeners();
  console.log("[EditorView] ✓ Initialized");
  
  // Return API object for editor-controller
  return {
    onInput: (callback) => {
      inputCallback = callback;
    },
    renderContent: (code, semantic) => {
      renderContent(code, semantic);
    },
  };
}

function createEditorElements() {
  const editorBody = document.querySelector('.editor-body') || document.querySelector('.editor');
  if (!editorBody) {
    console.error("[EditorView] No editor container found!");
    return;
  }

  // Create structure if not exists
  editorBody.innerHTML = `
    <div class="editor-body" style="position: relative; flex: 1; overflow: hidden;">
      <div id="line-numbers" class="line-numbers"></div>
      <pre id="code-highlight" class="code-layer"><code></code></pre>
      <textarea id="code-input" class="code-input" spellcheck="false"></textarea>
    </div>
  `;

  editorEl = document.getElementById("code-input");
  highlightEl = document.getElementById("code-highlight");
  linesEl = document.getElementById("line-numbers");
}

function setupEventListeners() {
  if (!editorEl) return;

  // Input handler with debounced highlighting
  editorEl.addEventListener('input', () => {
    const code = editorEl.value;
    
    // Notify controller (this triggers State.updateContent)
    if (inputCallback) {
      inputCallback(code);
    }
    
    // Debounce highlighting (wait 150ms after typing stops)
    clearTimeout(debounceTimer);
    debounceTimer = setTimeout(() => {
      updateHighlighting(code);
    }, 150);
    
    // Update line numbers immediately
    updateLineNumbers(code);
  });

  // Scroll synchronization
  editorEl.addEventListener('scroll', syncScroll);
  
  // Keyboard shortcuts
  editorEl.addEventListener('keydown', handleKeymap);
  
  // Initial highlight
  if (editorEl.value) {
    updateHighlighting(editorEl.value);
  }
}

function updateHighlighting(code) {
  if (!highlightEl) return;
  
  try {
    const highlighted = highlight(code);
    highlightEl.innerHTML = `<code>${highlighted}</code>`;
  } catch (err) {
    console.error("[EditorView] Highlighting error:", err);
  }
}

function updateLineNumbers(code) {
  if (!linesEl) return;
  
  const lineCount = code.split('\n').length;
  const numbers = Array.from({ length: lineCount }, (_, i) => i + 1).join('\n');
  linesEl.textContent = numbers;
}

function syncScroll() {
  if (!editorEl || !highlightEl || !linesEl) return;
  
  highlightEl.scrollTop = editorEl.scrollTop;
  highlightEl.scrollLeft = editorEl.scrollLeft;
  linesEl.scrollTop = editorEl.scrollTop;
}

function handleKeymap(e) {
  // Tab key - insert spaces
  if (e.key === 'Tab') {
    e.preventDefault();
    const start = editorEl.selectionStart;
    const end = editorEl.selectionEnd;
    
    // Insert 2 spaces
    editorEl.value = editorEl.value.substring(0, start) + '  ' + editorEl.value.substring(end);
    editorEl.selectionStart = editorEl.selectionEnd = start + 2;
    
    // Trigger input event
    editorEl.dispatchEvent(new Event('input'));
  }
  
  // Auto-indent on Enter
  if (e.key === 'Enter') {
    setTimeout(() => {
      autoIndent();
    }, 0);
  }
  
  // Ctrl+S - Save
  if ((e.ctrlKey || e.metaKey) && e.key === 's') {
    e.preventDefault();
    console.log("[EditorView] Save triggered (TODO: implement)");
  }
}

function autoIndent() {
  if (!editorEl) return;
  
  const pos = editorEl.selectionStart;
  const textBefore = editorEl.value.substring(0, pos);
  const lines = textBefore.split('\n');
  const currentLine = lines[lines.length - 1];
  
  // Count indentation
  const match = currentLine.match(/^(\s*)/);
  if (match) {
    const indent = match[1];
    
    // Add extra indent after begin, case, etc.
    const extraIndent = /(\bbegin\b|\bcase\b|\bif\b)/.test(currentLine) ? '  ' : '';
    
    const cursorPos = editorEl.selectionStart;
    editorEl.value = editorEl.value.substring(0, cursorPos) + indent + extraIndent;
    editorEl.selectionStart = editorEl.selectionEnd = cursorPos + indent.length + extraIndent.length;
    
    editorEl.dispatchEvent(new Event('input'));
  }
}

export function loadFile(path, content) {
  console.log(`[EditorView] Loading file: ${path}`);
  
  State.openFile(path, content);
  
  if (editorEl) {
    editorEl.value = content;
    updateHighlighting(content);
    updateLineNumbers(content);
    addTab(path);
    activateTab(path);
  }
}

export function getEditorContent() {
  return editorEl ? editorEl.value : '';
}

export function setActiveFile(path) {
  State.setActiveFile(path);
  activateTab(path);
}

function addTab(path) {
  if (!tabsEl) return;
  
  // Check if tab already exists
  if (tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`)) return;
  
  const tab = document.createElement('div');
  tab.className = 'tab';
  tab.dataset.path = path;
  
  const filename = path.split(/[/\\]/).pop();
  tab.innerHTML = `
    <span class="status-dot"></span>
    <span class="tab-name">${filename}</span>
  `;
  
  tab.addEventListener('click', () => {
    State.setActiveFile(path);
    activateTab(path);
    // TODO: Load file content
  });
  
  tabsEl.appendChild(tab);
}

function activateTab(path) {
  if (!tabsEl) return;
  
  tabsEl.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
  const el = tabsEl.querySelector(`[data-path="${CSS.escape(path)}"]`);
  if (el) el.classList.add('active');
}

// Export renderContent for backwards compatibility
export function renderContent(code, semantic) {
  console.log(`[EditorView] renderContent called, code length: ${code ? code.length : 0}`);
  console.log(`[EditorView] editorEl exists: ${!!editorEl}`);
  
  if (!editorEl) {
    console.error("[EditorView] ERROR: editorEl is null!");
    return;
  }
  
  console.log(`[EditorView] Setting textarea value...`);
  editorEl.value = code;
  console.log(`[EditorView] Textarea value set, length: ${editorEl.value.length}`);
  
  console.log(`[EditorView] Updating highlighting...`);
  updateHighlighting(code);
  
  console.log(`[EditorView] Updating line numbers...`);
  updateLineNumbers(code);
  
  // Sync scroll
  if (highlightEl && linesEl) {
    highlightEl.scrollTop = editorEl.scrollTop;
    linesEl.scrollTop = editorEl.scrollTop;
  }
  
  console.log(`[EditorView] renderContent completed`);
}
