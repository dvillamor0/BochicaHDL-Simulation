/**
 * @module diagnostic
 * @description Extensive diagnostic logging for debugging UI loading issues
 */

import { forwardConsole } from './console-forwarder.js';
forwardConsole();

console.log("[DIAG] ===== STARTING DIAGNOSTIC CHECK =====");
console.log("[DIAG] Timestamp:", new Date().toISOString());
console.log("[DIAG] User Agent:", navigator.userAgent);
console.log("[DIAG] document.readyState:", document.readyState);

// Check if core DOM elements exist
function checkElement(selector, expected = true) {
  const el = document.querySelector(selector);
  const exists = el !== null;
  const status = exists ? "✅" : "❌";
  const match = exists === expected ? "" : " ⚠️ MISMATCH";
  console.log(`%c[DIAG] ${status} ${selector}${match}`, 
    exists === expected ? "color: #0f0" : "color: #f00; font-weight: bold");
  
  if (!exists && expected) {
    console.warn(`[DIAG] MISSING ELEMENT: ${selector}`);
    console.warn(`[DIAG] Parent:`, el?.parentElement);
    console.warn(`[DIAG] Full DOM dump:`, document.body.innerHTML.substring(0, 500));
  }
  
  return el;
}

// Check all critical elements
console.log("\n[DIAG] ===== CHECKING CRITICAL ELEMENTS =====");
const topbar = checkElement('[data-component="topbar"]');
const filesPanel = checkElement('[data-component="files"]');
const editorPanel = checkElement('[data-component="editor"]');
const canvasPanel = checkElement('[data-component="canvas"]');
const testbenchPanel = checkElement('[data-component="testbench"]');
const fdtdPanel = checkElement('[data-component="fdtd-control"]');

console.log("\n[DIAG] ===== CHECKING EDITOR SUB-ELEMENTS =====");
const editorTabs = checkElement('.editor-tabs');
const editorBody = checkElement('.editor-body');
const textarea = checkElement('#editor');
const highlightEl = checkElement('#highlight');
const linesEl = checkElement('#lines');
const fileTree = checkElement('#file-tree');

console.log("\n[DIAG] ===== CHECKING CSS CLASSES =====");
const wm = checkElement('.wm');
const sidebar = checkElement('.panel.sidebar');
const editorSection = checkElement('.panel.editor');
const canvasSection = checkElement('.panel.canvas');
const terminal = checkElement('.panel.terminal');
const simulationResults = checkElement('.panel.simulation-results');

console.log("\n[DIAG] ===== CHECKING WINDOW STATE =====");
console.log("[DIAG] window.tauuri:", typeof window.__TAURI__);
console.log("[DIAG] window.tauuriCore:", typeof window.__TAURI_CORE__);
console.log("[DIAG] DEBUG_MODE:", window.DEBUG_MODE);

console.log("\n[DIAG] ===== CHECKING STYLES =====");
if (textarea) {
  const cs = window.getComputedStyle(textarea);
  console.log("[DIAG] textarea styles:");
  console.log("  font-family:", cs.fontFamily);
  console.log("  font-size:", cs.fontSize);
  console.log("  line-height:", cs.lineHeight);
  console.log("  padding:", cs.padding);
  console.log("  display:", cs.display);
  console.log("  visibility:", cs.visibility);
  console.log("  opacity:", cs.opacity);
}

console.log("\n[DIAG] ===== CHECKING COMPONENTS LOADED =====");
const filesHeader = checkElement('.files-header');
const fileSearch = checkElement('#file-search');

console.log("\n[DIAG] ===== DIAGNOSTIC COMPLETE =====");
console.log("[DIAG] If you see ❌ marks, those elements are MISSING");
console.log("[DIAG] Check if components HTML was loaded correctly");

export function runDiagnostic() {
  console.log("[DIAG] Manual diagnostic triggered");
  return {
    topbar: !!document.querySelector('[data-component="topbar"]'),
    files: !!document.querySelector('[data-component="files"]'),
    editor: !!document.querySelector('#editor'),
    canvas: !!document.querySelector('[data-component="canvas"]'),
    testbench: !!document.querySelector('#term'),
    fdtd: !!document.querySelector('[data-component="fdtd-control"]'),
  };
}
