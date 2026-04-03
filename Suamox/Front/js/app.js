// app.js - Application entry point
console.log("[APP] app.js loaded");

// Initialize console forwarder FIRST
import './core/console-forwarder.js';
console.log("[APP] console forwarder initialized");

import { boot } from "./core/boot.js";

console.log("[APP] calling boot()...");
boot().catch(err => {
  console.error("[APP] boot() failed:", err);
  const statusEl = document.getElementById('debug-status');
  if (statusEl) {
    statusEl.textContent = '❌ Error: ' + err.message;
    statusEl.style.color = '#f00';
  }
});
