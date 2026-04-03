// Application entry point

import "./core/console-forwarder.js";
import { boot } from "./core/boot.js";
import { error } from "./logger.js";

const APP_MODULE = "APP";

error(APP_MODULE, "Application starting");

boot().catch((err) => {
  error(APP_MODULE, "Boot failed:", err);

  const statusEl = document.getElementById("debug-status");
  if (statusEl) {
    statusEl.textContent = `Error: ${err.message}`;
    statusEl.style.color = "#f00";
  }
});
