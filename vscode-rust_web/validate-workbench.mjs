// Headless validation that the real Microsoft VS Code workbench boots with
// the Rust-core-backed base/common modules swapped in.
import { chromium } from 'file:///C:/vscode-1.150.0/node_modules/.pnpm/playwright@1.57.0/node_modules/playwright/index.mjs';

const URL = 'http://127.0.0.1:8080/';
const browser = await chromium.launch({ headless: true });
const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
await context.route('**/*', (route) => route.continue());
const page = await context.newPage();
await page.setExtraHTTPHeaders({ 'Cache-Control': 'no-cache', 'Pragma': 'no-cache' });
const cdp = await context.newCDPSession(page);
await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });

const errors = [];
const rustLogs = [];
const failedRequests = [];
page.on('console', (m) => {
  const t = m.text();
  if (m.type() === 'error') errors.push(t);
  if (/rust|wasm/i.test(t)) rustLogs.push(t);
});
page.on('pageerror', (e) => errors.push('PAGEERROR: ' + e.message + '\n' + (e.stack || '').split('\n').slice(0, 6).join('\n')));
page.on('response', (r) => { if (r.status() >= 400) failedRequests.push(r.status() + ' ' + r.url()); });

await page.goto(URL, { waitUntil: 'domcontentloaded', timeout: 60000 });

// Wait for the workbench shell. VS Code renders into #workbench.
let shell = false;
try {
  await page.waitForSelector('#workbench', { timeout: 45000 });
  shell = true;
} catch {}

// Give the workbench a moment to paint, then open a real Rust file via Quick Open.
await page.waitForTimeout(6000);
try {
  // Open README.md from the explorer root to confirm the editor renders content.
  const fileItem = page.locator('.monaco-list-row', { hasText: 'README.md' }).first();
  await fileItem.dblclick({ timeout: 10000 });
  await page.waitForTimeout(3500);
} catch (e) { errors.push('OPEN FILE: ' + e.message.split('\n')[0]); }

const info = await page.evaluate(() => {
  const q = (s) => !!document.querySelector(s);
  return {
    title: document.title,
    workbench: q('.monaco-workbench'),
    activityBar: q('#workbench .activitybar'),
    editor: q('.monaco-editor'),
    sideBar: q('.monaco-workbench .part.sidebar'),
    bodyText: (document.body.innerText || '').slice(0, 300),
  };
});

await page.screenshot({ path: 'C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust/demo/workbench.png' });

console.log('=== WORKBENCH VALIDATION ===');
console.log('shell(#workbench):', shell);
console.log(JSON.stringify(info, null, 2));
console.log('console errors:', errors.length);
for (const e of errors.slice(0, 12)) console.log('  ERR:', e.slice(0, 240));
console.log('failed requests:', failedRequests.length);
for (const f of failedRequests.slice(0, 15)) console.log('  HTTP:', f.slice(0, 220));
console.log('rust/wasm logs:', rustLogs.length);
for (const l of rustLogs.slice(0, 8)) console.log('  LOG:', l.slice(0, 200));

await browser.close();
