// Drift gate between the `ornis_gpu` stub and the wasm bundle's imports.
//
// The editor's viewport imports the `ornis_gpu` shader-guest ABI. The
// browser resolves the module through the importmap in `index.html`, and a
// missing export fails at instantiation with a cryptic "Failed to resolve
// module specifier" — the browser never names the symbol that is missing.
// A new ABI import without a matching stub export would break the viewport
// the same way, so the stub has to track the module's import section.
//
// The check compares the stub's exports with the import section of the wasm
// module the page loads: the wasm-pack pack when it is there, the cargo
// build of the same crate otherwise (both carry the same imports).
//
// Run: `node --test editor-v2/tests/ornis_gpu_stub.test.js` (CI: `cargo xtask
// quality`, stage `wasm-check` — the stage builds the wasm first).
'use strict';

const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { test } = require('node:test');

const ROOT = path.join(__dirname, '..', '..');
const STUB = path.join(ROOT, 'editor-v2', 'ornis_gpu.js');

// The wasm module the browser loads: the wasm-pack pack if it is there, the
// cargo build of the same crate otherwise.
const WASM_CANDIDATES = [
  path.join(ROOT, 'editor-v2', 'pkg', 'ornis_wasm_bg.wasm'),
  path.join(ROOT, 'target', 'wasm32-unknown-unknown', 'debug', 'ornis_wasm.wasm'),
];

/// The wasm module to check, or a readable failure.
function wasmPath() {
  const found = WASM_CANDIDATES.find((candidate) => fs.existsSync(candidate));
  assert.ok(
    found,
    `no wasm module found — build it first: cargo build -p ornis-wasm --target wasm32-unknown-unknown (looked in: ${WASM_CANDIDATES.join(', ')})`,
  );
  return found;
}

/// The names the stub exports. The stub is an ES module, so its exports are
/// read from the source: Node would treat the file as CommonJS and refuse
/// to import it.
function stubExports() {
  const source = fs.readFileSync(STUB, 'utf8');
  const names = [...source.matchAll(/^export const ([A-Za-z0-9_]+)/gm)].map((match) => match[1]);
  assert.ok(names.length > 0, `the stub exports nothing: ${STUB}`);
  return new Set(names);
}

/// The names the wasm module imports from the `ornis_gpu` module.
function wasmImports() {
  const module = new WebAssembly.Module(fs.readFileSync(wasmPath()));
  return new Set(
    WebAssembly.Module.imports(module)
      .filter((entry) => entry.module === 'ornis_gpu')
      .map((entry) => entry.name),
  );
}

test('the ornis_gpu stub covers every import of the wasm module', () => {
  const imports = wasmImports();
  const exports = stubExports();

  const missing = [...imports].filter((name) => !exports.has(name)).sort();
  assert.deepEqual(
    missing,
    [],
    `the stub does not export: ${missing.join(', ')} — the viewport would fail with "Failed to resolve module specifier"`,
  );

  // The other way round is harmless (the browser only asks for the imports),
  // but it is drift worth seeing.
  const extra = [...exports].filter((name) => !imports.has(name)).sort();
  if (extra.length > 0) {
    console.log(`note: the stub exports names the wasm module does not import: ${extra.join(', ')}`);
  }
});
