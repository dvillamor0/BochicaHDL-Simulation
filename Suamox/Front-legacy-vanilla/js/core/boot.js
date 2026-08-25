// boot.js
import { log, error } from "./logger.js";
import { initState } from "./state.js";
import { initModeSwitcher, setMode, MODES } from "./mode-manager.js";
import { initTauriMenu } from "../tauri/menu.js";
import { startEditorController } from "../ui/editor/editor-controller.js";
import { initFilesPanel } from "../ui/files.js";
import { initFDTDController } from "../ui/fdtd/fdtd-controller.js";

export async function boot() {
  log("[BOOT] [1/6] State");
  initState();

  log("[BOOT] [2/6] Mode");
  initModeSwitcher();
  setMode(MODES.EDITOR);

  log("[BOOT] [3/6] Menu");
  initTauriMenu();

  log("[BOOT] [4/6] Editor");
  startEditorController();

  log("[BOOT] [5/6] Files");
  initFilesPanel();

  log("[BOOT] [6/6] FDTD");
  await initFDTDController();

  log("[BOOT] ✅ BOOT COMPLETE");
}
