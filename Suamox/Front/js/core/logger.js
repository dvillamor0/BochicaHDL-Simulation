/**
 * @module logger
 * @description Centralized logging with Tauri stdout forwarding
 * 
 * Usage:
 *   import { log, error, warn } from '../core/logger.js';
 *   log("[MYMODULE] something happened");
 *   error("[MYMODULE] something broke", err);
 * 
 * Why not console.log?
 *   ES6 modules have isolated scope. Overriding window.console doesn't
 *   affect console inside imported modules. This logger is the clean
 *   alternative — explicit imports, clear call sites, full stack traces.
 */

// Store original console to avoid recursion
const _console = {
  log: console.log.bind(console),
  error: console.error.bind(console),
  warn: console.warn.bind(console),
  info: console.info.bind(console),
  debug: console.debug.bind(console),
};

/**
 * Send log message to Tauri stdout (best effort, fire-and-forget)
 */
function _sendToTauri(level, message) {
  if (typeof window.__TAURI__ === 'undefined' || !window.__TAURI__.core) {
    return; // Tauri not available (development in browser)
  }
  
  try {
    // Fire-and-forget: we don't await or catch errors here
    // If invoke fails, the message is already in browser console
    window.__TAURI__.core.invoke('log_to_stdout', {
      level,
      message,
    }).catch(() => {
      // Silently ignore invoke failures
      // The message is already printed to browser console
    });
  } catch (e) {
    // Ignore invoke errors (Tauri might not be fully initialized)
  }
}

/**
 * Format log arguments into a single string
 */
function _format(args) {
  return args.map(arg => {
    if (arg === null) return 'null';
    if (arg === undefined) return 'undefined';
    if (typeof arg === 'object') {
      try {
        return JSON.stringify(arg, null, 2);
      } catch (e) {
        return String(arg);
      }
    }
    return String(arg);
  }).join(' ');
}

/**
 * Log a message (info level)
 * @param {...*} args - Values to log (same as console.log)
 */
export function log(...args) {
  const msg = _format(args);
  _console.log(msg);
  _sendToTauri('log', msg);
}

/**
 * Log an error message
 * @param {...*} args - Values to log (same as console.error)
 */
export function error(...args) {
  const msg = _format(args);
  _console.error(msg);
  _sendToTauri('error', msg);
}

/**
 * Log a warning message
 * @param {...*} args - Values to log (same as console.warn)
 */
export function warn(...args) {
  const msg = _format(args);
  _console.warn(msg);
  _sendToTauri('warn', msg);
}

/**
 * Log an info message
 * @param {...*} args - Values to log
 */
export function info(...args) {
  const msg = _format(args);
  _console.info(msg);
  _sendToTauri('info', msg);
}

/**
 * Log a debug message
 * @param {...*} args - Values to log
 */
export function debug(...args) {
  const msg = _format(args);
  _console.debug(msg);
  _sendToTauri('debug', msg);
}

// Logger init message (only if Tauri is ready)
if (typeof window.__TAURI__ !== 'undefined') {
  _console.log('[LOGGER] Initialized (Tauri ready)');
}
