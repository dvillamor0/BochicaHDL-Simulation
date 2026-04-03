// Application constants and configuration

/* ================= TIMING ================= */

/** Debounce delay for semantic analysis (milliseconds) */
export const DEBOUNCE_DELAY_MS = 220;

/** Mutation observer timeout for DOM readiness check (milliseconds) */
export const DOM_READY_TIMEOUT_MS = 2000;

/** Retry interval for DOM element detection (milliseconds) */
export const DOM_RETRY_INTERVAL_MS = 100;

/* ================= FILE DEFAULTS ================= */

/** Default filename for new untitled files */
export const UNTITLED_FILE_NAME = "untitled.v";

/** Default content template for new Verilog files */
export const DEFAULT_VERILOG_TEMPLATE = "// TODO: new file template\n";

/** Default content template for new SystemVerilog files */
export const DEFAULT_SYSTEMVERILOG_TEMPLATE = "// TODO: new SystemVerilog module\n";

/* ================= UI LAYOUT ================= */

/** Indentation step for tree view nesting (pixels) */
export const TREE_INDENT_PX = 16;

/** Minimum editor font size (pixels) */
export const EDITOR_MIN_FONT_SIZE_PX = 10;

/** Maximum editor font size (pixels) */
export const EDITOR_MAX_FONT_SIZE_PX = 32;

/** Default editor font size (pixels) */
export const EDITOR_DEFAULT_FONT_SIZE_PX = 14;

/* ================= FILE FILTERS ================= */

/** Supported file extensions for opening */
export const SUPPORTED_FILE_EXTENSIONS = [
  "v", "sv", "vh", "svh",  // Verilog/SystemVerilog
  "fdtg",                    // FDTDG models
  "stl",                     // 3D models
  "txt",                     // Text files
];

/** Verilog/SystemVerilog file extensions */
export const VERILOG_EXTENSIONS = ["v", "sv", "vh", "svh"];

/** File filter configuration for open dialog */
export const FILE_FILTERS = [
  { name: "All Supported Files", extensions: SUPPORTED_FILE_EXTENSIONS },
  { name: "Verilog/SystemVerilog", extensions: VERILOG_EXTENSIONS },
  { name: "FDTDG Models", extensions: ["fdtg"] },
  { name: "STL Models", extensions: ["stl"] },
  { name: "Text Files", extensions: ["txt"] },
  { name: "All Files", extensions: ["*"] },
];

/* ================= LOGGING ================= */

/** Log level enumeration */
export const LOG_LEVELS = {
  DEBUG: 0,
  INFO: 1,
  WARN: 2,
  ERROR: 3,
  NONE: 4,
};

/** Current log level (change to DEBUG for development) */
export const CURRENT_LOG_LEVEL = LOG_LEVELS.INFO;

/* ================= MODES ================= */

/** Application mode identifiers */
export const APP_MODES = {
  EDITOR: "editor",
  SCHEMATIC: "schematic",
  SIMULATION: "simulation",
  TESTBENCH: "testbench",
};

/** Keyboard shortcuts for mode switching */
export const MODE_SHORTCUTS = {
  [APP_MODES.EDITOR]: "Ctrl+1",
  [APP_MODES.SCHEMATIC]: "Ctrl+2",
  [APP_MODES.SIMULATION]: "Ctrl+3",
  [APP_MODES.TESTBENCH]: "Ctrl+4",
};

/* ================= KEYBOARD SHORTCUTS ================= */

/** Debug overlay toggle shortcut */
export const DEBUG_TOGGLE_SHORTCUT = "Ctrl+D";

/** Save file shortcut */
export const SAVE_SHORTCUT = "Ctrl+S";

/** Save As shortcut */
export const SAVE_AS_SHORTCUT = "Ctrl+Shift+S";

/** Open file shortcut */
export const OPEN_FILE_SHORTCUT = "Ctrl+O";

/** Open folder shortcut */
export const OPEN_FOLDER_SHORTCUT = "Ctrl+Shift+O";

/** Find shortcut */
export const FIND_SHORTCUT = "Ctrl+F";

/** Replace shortcut */
export const REPLACE_SHORTCUT = "Ctrl+H";

/** Run simulation shortcut */
export const RUN_SIM_SHORTCUT = "F5";

/** Pause simulation shortcut */
export const PAUSE_SIM_SHORTCUT = "F6";

/** Stop simulation shortcut */
export const STOP_SIM_SHORTCUT = "Shift+F5";

/** Step simulation shortcut */
export const STEP_SIM_SHORTCUT = "F10";
