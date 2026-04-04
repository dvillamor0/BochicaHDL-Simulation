// boot.js - Main application initialization
console.log("[BOOT] boot.js loaded");

import { initState } from "./state.js";
console.log("[BOOT] imported initState");

import { initModeSwitcher, setMode, MODES } from "./mode-manager.js";
console.log("[BOOT] imported mode manager");

import { initTauriMenu } from "../tauri/menu.js";
console.log("[BOOT] imported Tauri menu");

import { startEditorController } from "../ui/editor/editor-controller.js";
console.log("[BOOT] imported editor controller");

import { initFilesPanel } from "../ui/files.js";
console.log("[BOOT] imported files panel");

import { initFDTDController } from "../ui/fdtd/fdtd-controller.js";
console.log("[BOOT] imported FDTD controller");

export async function boot() {
  console.log("[BOOT] Starting Suamox frontend");

  console.log("[BOOT] Initializing state...");
  initState();

  console.log("[BOOT] Initializing mode switcher...");
  initModeSwitcher();
  setMode(MODES.EDITOR); // Default mode

  console.log("[BOOT] Initializing Tauri menu...");
  initTauriMenu();

  console.log("[BOOT] Starting editor controller...");
  startEditorController();

  console.log("[BOOT] Starting files panel...");
  initFilesPanel();

  console.log("[BOOT] Initializing FDTD controller...");
  initFDTDController();

  console.log("[BOOT] ✅ Ready!");
  console.log("[BOOT] UI rendering complete");
  
  // Update debug overlay if enabled
  const statusEl = document.getElementById('debug-status');
  if (statusEl) {
    statusEl.textContent = '✅ Application initialized | Mode: Editor';
  }
  
  console.log("[BOOT] Tip: Press Ctrl+D or click button to toggle debug mode");
  console.log("[BOOT] Tip: Use Ctrl+1/2/3/4 to switch modes");
}
