// boot.js - Main application initialization
console.log("[BOOT] boot.js loaded");

import { initState } from "./state.js";
console.log("[BOOT] imported initState");

import { initModeSwitcher, setMode, MODES } from "./mode-manager.js";
console.log("[BOOT] imported mode manager");

export async function boot() {
  console.log("[BOOT] Starting Suamox frontend");

  console.log("[BOOT] Initializing state...");
  initState();

  console.log("[BOOT] Initializing mode switcher...");
  initModeSwitcher();
  setMode(MODES.EDITOR); // Default mode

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
