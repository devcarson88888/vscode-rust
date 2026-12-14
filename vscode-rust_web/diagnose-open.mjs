// Explorer-only diagnosis: verify that real files in the mounted workspace
// can be opened by double-click in Microsoft's VS Code web workbench.
import { chromium } from 'file:///C:/vscode-1.150.0/node_modules/.pnpm/playwright@1.57.0/node_modules/playwright/index.mjs';

const URL = process.env.VSCODE_WEB_URL || 'http://127.0.0.1:12345/';
const browser = await chromium.launch({ headless: true });
const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
const page = await context.newPage();
const errors = [];
const failed = [];
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
page.on('pageerror', (e) => errors.push('PAGEERROR: ' + e.message));
page.on('response', (r) => { if (r.status() >= 400) failed.push(r.status() + ' ' + r.url()); });

await page.goto(URL, { waitUntil: 'domcontentloaded', timeout: 60000 });
await page.waitForSelector('.monaco-workbench', { timeout: 60000 });
await page.waitForTimeout(6000);

const row = (text) => page.locator(`.monaco-list-row[aria-label="${text}"]`).first();
const expand = async (text) => {
  const r = row(text);
  if (await r.getAttribute('aria-expanded') === 'false') {
    await r.locator('.monaco-tl-twistie').click({ timeout: 10000 });
  }
  await page.waitForTimeout(700);
};

const targets = [
  { path: 'README.md', parents: [] },
  { path: 'Cargo.toml', parents: [] },
  { path: 'src/lib.rs', parents: ['src'] },
  { path: 'bridge/wire.mjs', parents: ['bridge'] },
  { path: 'docs/RUN_REAL_EDITOR.md', parents: ['docs'] },
  { path: 'bridge/rust-core.js', parents: ['bridge'] },
  { path: 'wasm/vscode_core_bg.wasm', parents: ['wasm'] },
  { path: 'demo/workbench.png', parents: ['demo'] },
];

const reports = [];
for (const t of targets) {
  try {
    for (const p of t.parents) await expand(p);
    await row(t.path.split('/').pop()).dblclick({ timeout: 10000 });
    await page.waitForTimeout(1600);
    const state = await page.evaluate(() => ({
      activeTab: document.querySelector('.tabs-container .tab.active .label-name')?.textContent || '',
      firstLines: (document.querySelector('.monaco-editor .view-lines')?.innerText || '').slice(0, 90).replace(/\n/g, ' | '),
      toast: (document.querySelector('.notifications-toasts')?.innerText || '').slice(0, 200).replace(/\n/g, ' | '),
    }));
    reports.push({ path: t.path, ...state, opened: state.activeTab === t.path.split('/').pop() });
  } catch (e) {
    reports.push({ path: t.path, opened: false, error: e.message.split('\n')[0] });
  }
}

console.log('=== EXPLORER OPEN DIAGNOSIS ===');
console.log('url:', URL);
for (const r of reports) console.log(JSON.stringify(r));
console.log('console errors:', errors.length);
for (const e of errors.slice(0, 12)) console.log('  ERR:', e.slice(0, 240));
console.log('failed requests:', failed.length);
for (const f of failed.slice(0, 12)) console.log('  HTTP:', f.slice(0, 220));
await browser.close();
