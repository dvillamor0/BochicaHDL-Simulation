// console-forwarder.js
// Forwards JavaScript console logs to Tauri backend (stdout)
// This allows seeing JS logs in the terminal where `tauri dev` runs

const originalConsole = {
  log: window.console.log.bind(window.console),
  error: window.console.error.bind(window.console),
  warn: window.console.warn.bind(window.console),
  info: window.console.info.bind(window.console),
  debug: window.console.debug.bind(window.console),
};

function formatArgs(args) {
  return args
    .map(arg => {
      if (typeof arg === 'object') {
        try {
          return JSON.stringify(arg, null, 2);
        } catch (e) {
          return String(arg);
        }
      }
      return String(arg);
    })
    .join(' ');
}

let messageBuffer = [];
let flushTimer = null;

function flushBuffer() {
  if (messageBuffer.length === 0) return;
  
  const messages = [...messageBuffer];
  messageBuffer = [];
  
  // Send batch to Tauri
  messages.forEach(msg => {
    try {
      window.__TAURI__.core.invoke('log_to_stdout', {
        level: msg.level,
        message: msg.text,
      }).catch(err => {
        // Fallback to original console if invoke fails
        originalConsole.log('[FORWARDER ERROR]', err);
      });
    } catch (e) {
      // Tauri not available yet, use original console
      originalConsole.log(`[${msg.level.toUpperCase()}]`, msg.text);
    }
  });
}

function scheduleFlush() {
  if (flushTimer) clearTimeout(flushTimer);
  flushTimer = setTimeout(flushBuffer, 100); // Batch every 100ms
}

function createForwarder(level) {
  return (...args) => {
    // Always log to browser console first
    originalConsole[level](...args);
    
    // Buffer for Tauri forwarding
    messageBuffer.push({
      level,
      text: formatArgs(args),
      timestamp: Date.now(),
    });
    
    // Flush immediately for errors, batch for others
    if (level === 'error') {
      flushBuffer();
    } else {
      scheduleFlush();
    }
  };
}

// Override console methods
window.console.log = createForwarder('log');
window.console.error = createForwarder('error');
window.console.warn = createForwarder('warn');
window.console.info = createForwarder('info');
window.console.debug = createForwarder('debug');

// Flush remaining messages on page unload
window.addEventListener('beforeunload', () => {
  flushBuffer();
});

console.log('[CONSOLE] Forwarder initialized - JS logs will appear in Tauri stdout');
