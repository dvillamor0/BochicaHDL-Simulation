// Logger utility with configurable log levels
// Self-contained to avoid circular dependencies

/**
 * Log level enumeration.
 * @enum {number}
 */
export const LOG_LEVELS = {
  DEBUG: 0,
  INFO: 1,
  WARN: 2,
  ERROR: 3,
  NONE: 4,
};

/**
 * Current log level. Change to LOG_LEVELS.DEBUG for verbose output.
 * @type {number}
 */
const CURRENT_LOG_LEVEL = LOG_LEVELS.INFO;

/**
 * Log a message with the specified level.
 * Messages below the current log level are suppressed.
 *
 * @param {number} level - Log level (DEBUG, INFO, WARN, ERROR)
 * @param {string} module - Module name for prefix (e.g., "STATE", "CMD")
 * @param {string} message - Log message
 * @param  {...any} args - Optional additional arguments
 */
export function log(level, module, message, ...args) {
  if (level < CURRENT_LOG_LEVEL) return;

  const prefixes = {
    [LOG_LEVELS.DEBUG]: "[DEBUG]",
    [LOG_LEVELS.INFO]: "[INFO]",
    [LOG_LEVELS.WARN]: "[WARN]",
    [LOG_LEVELS.ERROR]: "[ERROR]",
  };

  const prefix = prefixes[level] || "[LOG]";
  const formattedMessage = `[${module}] ${message}`;

  switch (level) {
    case LOG_LEVELS.ERROR:
      console.error(prefix, formattedMessage, ...args);
      break;
    case LOG_LEVELS.WARN:
      console.warn(prefix, formattedMessage, ...args);
      break;
    default:
      console.log(prefix, formattedMessage, ...args);
  }
}

/**
 * Log a debug message (only shown when log level is DEBUG).
 *
 * @param {string} module - Module name
 * @param {string} message - Debug message
 * @param  {...any} args - Optional arguments
 */
export function debug(module, message, ...args) {
  log(LOG_LEVELS.DEBUG, module, message, ...args);
}

/**
 * Log an info message.
 *
 * @param {string} module - Module name
 * @param {string} message - Info message
 * @param  {...any} args - Optional arguments
 */
export function info(module, message, ...args) {
  log(LOG_LEVELS.INFO, module, message, ...args);
}

/**
 * Log a warning message.
 *
 * @param {string} module - Module name
 * @param {string} message - Warning message
 * @param  {...any} args - Optional arguments
 */
export function warn(module, message, ...args) {
  log(LOG_LEVELS.WARN, module, message, ...args);
}

/**
 * Log an error message.
 *
 * @param {string} module - Module name
 * @param {string} message - Error message
 * @param  {...any} args - Optional arguments
 */
export function error(module, message, ...args) {
  log(LOG_LEVELS.ERROR, module, message, ...args);
}
