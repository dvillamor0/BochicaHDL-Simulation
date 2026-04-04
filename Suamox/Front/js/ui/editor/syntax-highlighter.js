// syntax-highlighter.js
// Verilog/SystemVerilog syntax highlighting
// Lightweight tokenizer with regex-based highlighting

const VERILOG_KEYWORDS = new Set([
  // Module definition
  'module', 'endmodule', 'macromodule',
  
  // Ports and nets
  'input', 'output', 'inout', 'wire', 'reg', 'logic', 'tri',
  
  // Procedural
  'always', 'initial', 'begin', 'end', 'fork', 'join',
  
  // Assignment
  'assign', 'deassign', 'force', 'release',
  
  // Control flow
  'if', 'else', 'case', 'casex', 'casez', 'endcase', 'default',
  'for', 'while', 'forever', 'repeat', 'wait', 'disable',
  
  // Functions and tasks
  'function', 'endfunction', 'task', 'endtask',
  'return', 'void',
  
  // Parameters
  'parameter', 'localparam', 'defparam', 'specparam',
  
  // Types
  'integer', 'real', 'realtime', 'time', 'realvector',
  'signed', 'unsigned',
  
  // SystemVerilog additions
  'interface', 'endinterface', 'modport', 'clocking', 'endclocking',
  'property', 'endproperty', 'sequence', 'endsequence',
  'assert', 'assume', 'cover', 'expect',
  'class', 'endclass', 'extends', 'virtual',
  'enum', 'struct', 'union', 'typedef',
  'import', 'export', 'package', 'endpackage',
  
  // Generate
  'generate', 'endgenerate', 'genvar',
  
  // Timing
  'posedge', 'negedge', 'edge',
  
  // Primitives
  'and', 'or', 'not', 'nand', 'nor', 'xor', 'xnor',
  'buf', 'not', 'bufif0', 'bufif1',
  
  // Directives
  'include', 'define', 'ifdef', 'ifndef', 'else', 'endif',
  'timescale', 'resetall', 'unconnected_drive',
]);

const SYSTEM_FUNCTIONS = new Set([
  '$display', '$write', '$strobe', '$monitor',
  '$fopen', '$fclose', '$fscanf', '$fprintf',
  '$readmemb', '$readmemh',
  '$time', '$stime', '$realtime',
  '$finish', '$stop',
  '$random', '$dist_uniform',
  '$signed', '$unsigned',
]);

// Tokenizer patterns (order matters!)
const PATTERNS = [
  // Comments
  { type: 'comment', regex: /\/\/.*$/gm },
  { type: 'comment', regex: /\/\*[\s\S]*?\*\//gm },
  
  // Strings
  { type: 'string', regex: /"(?:[^"\\]|\\.)*"/g },
  
  // System functions
  { type: 'builtin', regex: /\$[a-zA-Z_]\w*/g },
  
  // Numbers (with optional base)
  { type: 'number', regex: /\b\d+'[bhdoBHDO]\s*[0-9a-fA-F_xzZ]+\b/g },
  { type: 'number', regex: /\b\d+(\.\d+)?([eE][+-]?\d+)?\b/g },
  
  // Keywords
  { type: 'keyword', regex: /\b(?:module|endmodule|input|output|inout|wire|reg|logic|assign|always|initial|begin|end|if|else|case|endcase|default|for|while|forever|repeat|posedge|negedge|function|endfunction|task|endtask|parameter|localparam|integer|real|time|and|or|not|nand|nor|xor|xnor|generate|endgenerate|genvar|include|define|ifdef|ifndef|endif|timescale)\b/g },
  
  // Operators
  { type: 'operator', regex: /===|!==|==|!=|<=|>=|<<|>>|\+\+|--|&&|\|\||[+\-*/%&|^~!<>=]/g },
  
  // Punctuation
  { type: 'punctuation', regex: /[{}()\[\].;:,]/g },
  
  // Identifiers (must be last)
  { type: 'identifier', regex: /\b[a-zA-Z_]\w*\b/g },
];

export function tokenize(code) {
  const tokens = [];
  let remaining = code;
  let globalOffset = 0;

  // Simple approach: find all matches, sort by position
  const allMatches = [];

  PATTERNS.forEach(pattern => {
    const regex = new RegExp(pattern.regex.source, pattern.regex.flags);
    let match;
    
    while ((match = regex.exec(code)) !== null) {
      allMatches.push({
        type: pattern.type,
        text: match[0],
        start: match.index,
        end: match.index + match[0].length,
      });
    }
  });

  // Sort by start position
  allMatches.sort((a, b) => a.start - b.start);

  // Remove overlaps (keep first/longest)
  const filtered = [];
  let lastEnd = 0;

  allMatches.forEach(match => {
    if (match.start >= lastEnd) {
      filtered.push(match);
      lastEnd = match.end;
    }
  });

  return filtered;
}

export function highlight(code) {
  if (!code) return '';

  const tokens = tokenize(code);
  let result = '';
  let lastIndex = 0;

  tokens.forEach(token => {
    // Add text before token
    if (token.start > lastIndex) {
      result += escapeHtml(code.slice(lastIndex, token.start));
    }

    // Add highlighted token
    const highlighted = escapeHtml(token.text);
    result += `<span class="hl-${token.type}">${highlighted}</span>`;

    lastIndex = token.end;
  });

  // Add remaining text
  if (lastIndex < code.length) {
    result += escapeHtml(code.slice(lastIndex));
  }

  return result;
}

function escapeHtml(text) {
  const map = {
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#039;',
  };
  return text.replace(/[&<>"']/g, m => map[m]);
}

// Generate line numbers
export function generateLineNumbers(code) {
  const lines = code.split('\n');
  return lines.map((_, i) => i + 1).join('\n');
}
