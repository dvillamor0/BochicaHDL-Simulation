// mode-manager.js
// Blender-style mode switching for Suamox IDE
// Modes: Editor, Simulation, Analysis, Debug

import * as State from './state.js';

export const MODES = {
  EDITOR: 'editor',
  SIMULATION: 'simulation',
  ANALYSIS: 'analysis',
  DEBUG: 'debug',
};

const MODE_CONFIG = {
  [MODES.EDITOR]: {
    label: '<i class="mdi mdi-file-document-edit"></i> Editor',
    panels: {
      'topbar': true,
      'files': true,
      'editor': true,
      'canvas': true,
      'fdtd-control': false,
      'testbench': false,
      'simulation-results': true,
    },
    layout: 'editor',
  },
  [MODES.SIMULATION]: {
    label: '<i class="mdi mdi-lightning-bolt"></i> Simulate',
    panels: {
      'topbar': true,
      'files': false,
      'editor': true,
      'canvas': true,
      'fdtd-control': true,
      'testbench': true,
    },
    layout: 'simulation',
  },
  [MODES.ANALYSIS]: {
    label: '<i class="mdi mdi-chart-bell-curve"></i> Analyze',
    panels: {
      'topbar': true,
      'files': false,
      'editor': false,
      'canvas': true,
      'fdtd-control': false,
      'testbench': true,
    },
    layout: 'analysis',
  },
  [MODES.DEBUG]: {
    label: '<i class="mdi mdi-bug"></i> Debug',
    panels: {
      'topbar': true,
      'files': true,
      'editor': true,
      'canvas': true,
      'fdtd-control': true,
      'testbench': true,
    },
    layout: 'debug',
  },
};

let currentMode = MODES.EDITOR;

export function getCurrentMode() {
  return currentMode;
}

export function setMode(mode) {
  if (!MODE_CONFIG[mode]) {
    console.error(`[MODE] Invalid mode: ${mode}`);
    return;
  }

  console.log(`[MODE] Switching to ${mode}`);
  currentMode = mode;
  State.setState('currentMode', mode);

  const config = MODE_CONFIG[mode];
  
  // Show/hide panels based on mode
  Object.entries(config.panels).forEach(([component, visible]) => {
    const el = document.querySelector(`[data-component="${component}"]`);
    if (el) {
      if (visible) {
        el.style.display = '';
        el.classList.remove('hidden');
      } else {
        el.style.display = 'none';
        el.classList.add('hidden');
      }
    }
  });

  // Update layout class on .wm
  const wm = document.querySelector('.wm');
  if (wm) {
    wm.className = `wm layout-${config.layout}`;
  }

  // Update mode tabs UI
  updateModeTabs(mode);
  
  // Update topbar mode indicator
  updateTopbarIndicator(mode);

  // Emit event
  State.emit('mode:changed', mode);

  console.log(`[MODE] ✓ Now in ${mode} mode`);
}

function updateModeTabs(activeMode) {
  document.querySelectorAll('.mode-tab').forEach(tab => {
    const mode = tab.dataset.mode;
    if (mode === activeMode) {
      tab.classList.add('active');
    } else {
      tab.classList.remove('active');
    }
  });
}

function updateTopbarIndicator(mode) {
  const iconEl = document.getElementById('current-mode-icon');
  const textEl = document.getElementById('current-mode-text');
  
  if (iconEl && textEl) {
    const modeNames = {
      'editor': 'Editor',
      'simulation': 'Simulation',
      'analysis': 'Analysis',
      'debug': 'Debug',
    };
    
    const modeIcons = {
      'editor': 'mdi-file-document-edit',
      'simulation': 'mdi-lightning-bolt',
      'analysis': 'mdi-chart-bell-curve',
      'debug': 'mdi-bug',
    };
    
    textEl.textContent = modeNames[mode] || mode;
    iconEl.className = `mdi ${modeIcons[mode] || 'mdi-help'}`;
  }
}

export function initModeSwitcher() {
  console.log('[MODE] Creating mode switcher UI...');

  // Create mode switcher bar
  const modeBar = document.createElement('div');
  modeBar.className = 'mode-switcher';
  modeBar.innerHTML = `
    ${Object.values(MODES).map(mode => `
      <div class="mode-tab ${mode === currentMode ? 'active' : ''}" data-mode="${mode}">
        ${MODE_CONFIG[mode].label}
      </div>
    `).join('')}
  `;

  // Insert after topbar
  const topbar = document.querySelector('[data-component="topbar"]');
  if (topbar) {
    topbar.parentNode.insertBefore(modeBar, topbar.nextSibling);
  } else {
    document.body.insertBefore(modeBar, document.body.firstChild);
  }

  // Add click handlers
  modeBar.querySelectorAll('.mode-tab').forEach(tab => {
    tab.addEventListener('click', () => {
      const mode = tab.dataset.mode;
      setMode(mode);
    });
  });

  // Keyboard shortcuts: Ctrl+1/2/3/4
  document.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey) {
      const modeKeys = ['1', '2', '3', '4'];
      const mode = MODES[Object.keys(MODES)[modeKeys.indexOf(e.key)]];
      
      if (mode) {
        e.preventDefault();
        setMode(mode);
      }
    }
  });

  console.log('[MODE] Mode switcher initialized');
}
