// Application boot sequence: initializes all subsystems

import { initState } from "./state.js";
import { initModeSwitcher, setMode, MODES } from "./mode-manager.js";
import { initTauriMenu } from "../tauri/menu.js";
import { startEditorController } from "../ui/editor/editor-controller.js";
import { initFilesPanel } from "../ui/files.js";
import { info } from "../logger.js";

const BOOT_MODULE = "BOOT";

/**
 * Initialize the application.
 * Sets up state, mode switcher, menu, editor, and file panel.
 */
export async function boot() {
  info(BOOT_MODULE, "Starting Suamox IDE");

  info(BOOT_MODULE, "Initializing state");
  initState();

  info(BOOT_MODULE, "Initializing mode switcher");
  initModeSwitcher();
  setMode(MODES.EDITOR);

  info(BOOT_MODULE, "Initializing Tauri menu");
  initTauriMenu();

  info(BOOT_MODULE, "Starting editor controller");
  startEditorController();

  info(BOOT_MODULE, "Starting files panel");
  initFilesPanel();

  info(BOOT_MODULE, "Application ready");

  // Update debug overlay status
  const statusEl = document.getElementById("debug-status");
  if (statusEl) {
    statusEl.textContent = "Application initialized | Mode: Editor";
  }
}
