// Headless Chromium screenshot driver for `cargo xtask e2e`.
//
// Playwright's `screenshot` CLI forwards no launch flags, so headless
// Chromium never sees `--enable-unsafe-webgpu` and hands out no WebGPU
// adapter (the solid-red canvas in docs/WASM_PIXEL_E2E.md). This driver
// launches Chromium itself with the flags and drives it over the Chrome
// DevTools Protocol using `--remote-debugging-pipe`: Node's child_process
// only, no npm packages, and no WebSocket client to hand-roll.
//
// Chain: create a page target → wait for the viewport's readiness hook →
// let the renderer produce frames → capture a PNG.
//
// Usage: node e2e_screenshot.mjs <chromium> <url> <out.png> [viewport]
// Exits 0 only when the PNG was written.
import { spawn } from 'node:child_process';
import { writeFileSync, writeSync } from 'node:fs';

const [chromium, url, out, viewportArg] = process.argv.slice(2);
if (!chromium || !url || !out) {
  console.error('usage: e2e_screenshot.mjs <chromium> <url> <out.png> [viewport]');
  process.exit(2);
}
// Fixed viewport so runs stay comparable (docs/WASM_PIXEL_E2E.md).
const [viewportWidth, viewportHeight] = (viewportArg ?? '800,600').split(',').map(Number);
// Time the renderer gets after it reports ready, so the shot pins a drawn
// frame rather than the first presented one.
const settleMs = 3000;
// How long the page gets to mount `#canvas` and finish booting.
const readyDeadlineMs = 30000;
const pollMs = 250;
// Chromium's WebGPU adapter needs `--enable-unsafe-webgpu` in headless;
// the SwiftShader flags select the software adapter ANGLE ships.
// `CDPScreenshotNewSurface` is what lets `Page.captureScreenshot` see the
// WebGPU canvas at all (Playwright enables it by default).
const FLAGS = [
  '--headless',
  '--no-sandbox',
  '--disable-gpu-sandbox',
  '--enable-unsafe-webgpu',
  '--use-angle=swiftshader',
  '--enable-unsafe-swiftshader',
  '--enable-features=CDPScreenshotNewSurface',
  '--hide-scrollbars',
  `--window-size=${viewportWidth},${viewportHeight}`,
  '--remote-debugging-pipe',
];

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

// Chromium speaks CDP over fd 3 (in) and fd 4 (out), one JSON message per
// NUL-terminated chunk. The parent's writable stdio[3] feeds the child's
// fd 3; the child's fd 4 is the readable stdio[4].
const chrome = spawn(chromium, FLAGS, {
  stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'],
});

let buffered = Buffer.alloc(0);
const pending = new Map();
let nextId = 1;

// Forward page console and exceptions: a renderer that fails silently is
// exactly how a solid-red canvas went unnoticed.
function logEvent(message) {
  const { method, params } = message;
  if (method === 'Runtime.consoleAPICalled') {
    const text = (params.args ?? [])
      .map((arg) => (arg.value !== undefined ? String(arg.value) : arg.description ?? ''))
      .join(' ');
    console.log(`[page] ${text}`);
  } else if (method === 'Runtime.exceptionThrown') {
    const details = params.exceptionDetails ?? {};
    console.error(`[page] exception: ${details.exception?.description ?? details.text}`);
  }
}

function dispatch(message) {
  if (message.id === undefined) {
    logEvent(message);
    return;
  }
  const entry = pending.get(message.id);
  if (!entry) return;
  pending.delete(message.id);
  if (message.error) entry.reject(new Error(message.error.message));
  else entry.resolve(message.result ?? {});
}

chrome.stdio[4].on('data', (chunk) => {
  buffered = Buffer.concat([buffered, chunk]);
  let end;
  while ((end = buffered.indexOf(0)) !== -1) {
    const raw = buffered.subarray(0, end).toString('utf8');
    buffered = buffered.subarray(end + 1);
    try {
      dispatch(JSON.parse(raw));
    } catch {
      // A malformed message cannot be matched to a request; drop it.
    }
  }
});

// A request that never answers (a hung browser, a lost navigation) must not
// hang the harness forever.
const requestTimeoutMs = 60000;

function send(method, params = {}, sessionId) {
  const id = nextId++;
  const message = { id, method, params };
  if (sessionId) message.sessionId = sessionId;
  chrome.stdio[3].write(`${JSON.stringify(message)}\0`);
  return new Promise((resolve, reject) => {
    const timer = setTimeout(
      () => fail(`${method} got no answer in ${requestTimeoutMs} ms`),
      requestTimeoutMs,
    );
    pending.set(id, {
      resolve: (value) => {
        clearTimeout(timer);
        resolve(value);
      },
      reject: (error) => {
        clearTimeout(timer);
        reject(error);
      },
    });
  });
}

function fail(reason) {
  // Synchronous write: `process.exit` would drop a buffered stderr message
  // when the harness pipes our output.
  writeSync(2, `e2e_screenshot: ${reason}\n`);
  chrome.kill();
  process.exit(1);
}

chrome.on('exit', (code) => {
  if (pending.size > 0) fail(`chromium exited early (code ${code})`);
});

try {
  const { targetId } = await send('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await send('Target.attachToTarget', { targetId, flatten: true });
  await send('Page.enable', {}, sessionId);
  await send('Runtime.enable', {}, sessionId);
  // The window size includes headless window furniture; pin the layout
  // viewport so the frame is exactly the documented 800x600.
  await send(
    'Emulation.setDeviceMetricsOverride',
    { width: viewportWidth, height: viewportHeight, deviceScaleFactor: 1, mobile: false },
    sessionId,
  );
  await send('Page.navigate', { url }, sessionId);

  // Wait for the viewport's own readiness hook instead of a fixed sleep:
  // under SwiftShader the WASM renderer takes seconds to get a device, and
  // a shot taken too early is exactly the blank canvas this harness must
  // not turn into a golden. `OrnisViewport.onReady` fires once the renderer
  // has started (editor-v2/viewport.js); the JS-side deadline keeps a
  // never-booting page from hanging the driver.
  const readiness = `new Promise((resolve) => {
    let done = false;
    const finish = (verdict) => { if (!done) { done = true; resolve(verdict); } };
    const deadline = setTimeout(() => finish('timeout'), ${readyDeadlineMs});
    const poll = () => {
      const canvas = document.querySelector('#canvas');
      const notice = document.querySelector('#viewport-notice');
      if (canvas && canvas.classList.contains('failed')) return finish('failed');
      if (canvas && canvas.hidden && notice && !notice.hidden) return finish('unavailable');
      if (window.OrnisViewport) {
        // No clearTimeout: the deadline stays armed so a boot that fails
        // after the API exists still resolves as a timeout, not a hang.
        window.OrnisViewport.onReady(() => finish('ready'));
        return;
      }
      setTimeout(poll, ${pollMs});
    };
    poll();
  })`;
  const { result } = await send(
    'Runtime.evaluate',
    { expression: readiness, awaitPromise: true, returnByValue: true },
    sessionId,
  );
  if (result.value !== 'ready') {
    const state = await send(
      'Runtime.evaluate',
      {
        expression: `JSON.stringify({
          canvas: document.querySelector('#canvas')?.title ?? null,
          failed: !!document.querySelector('#canvas')?.classList.contains('failed'),
          notice: document.querySelector('#viewport-notice')?.innerText ?? null,
        })`,
        returnByValue: true,
      },
      sessionId,
    );
    fail(`viewport not ready (${result.value}): ${state.result.value}`);
  }

  await sleep(settleMs);
  const { data } = await send('Page.captureScreenshot', { format: 'png' }, sessionId);
  writeFileSync(out, Buffer.from(data, 'base64'));
} catch (error) {
  fail(String(error && error.message ? error.message : error));
}

chrome.kill();
process.exit(0);
