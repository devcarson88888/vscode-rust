// Headless validation that the real Microsoft VS Code workbench boots with
// the Rust-core-backed base/common modules swapped in. Opens several real
// files and reports console/page/network errors plus any notification toasts.
import { chromium } from 'file:///C:/vscode-1.150.0/node_modules/.pnpm/playwright@1.57.0/node_modules/playwright/index.mjs';

const URL = process.env.VSCODE_WEB_URL || 'http://127.0.0.1:8080/';
const SHOT = process.env.VSCODE_WEB_SHOT || 'C:/Users/Administrator/WorkBuddy/2026-12-13-21-25-01/vscode-rust/demo/workbench.png';
const FILES = ['README.md', 'Cargo.toml', 'src/lib.rs', 'bridge/wire.mjs', 'docs/RUN_REAL_EDITOR.md'];

const browser = await chromium.launch({ headless: true });
const context = await browser.newContext({ viewport: { width: 1400, height: 900 } });
await context.route('**/*', (route) => route.continue());
const page = await context.newPage();
await page.setExtraHTTPHeaders({ 'Cache-Control': 'no-cache', 'Pragma': 'no-cache' });
const cdp = await context.newCDPSession(page);
await cdp.send('Network.setCacheDisabled', { cacheDisabled: true });

const errors = [];
const failedRequests = [];
page.on('console', (m) => { if (m.type() === 'error') errors.push(m.text()); });
page.on('pageerror', (e) => errors.push('PAGEERROR: ' + e.message + '\n' + (e.stack || '').split('\n').slice(0, 6).join('\n')));
page.on('response', (r) => { if (r.status() >= 400) failedRequests.push(r.status() + ' ' + r.url()); });

await page.goto(URL, { waitUntil: 'domcontentloaded', timeout: 60000 });

let shell = false;
try {
  await page.waitForSelector('#workbench', { timeout: 45000 });
  shell = true;
} catch {}
await page.waitForTimeout(6000);

const openReports = [];
for (const name of FILES) {
  try {
    await page.keyboard.press('Escape');
    await page.keyboard.press('Control+p');
    await page.waitForTimeout(250);
    await page.keyboard.press('Control+a');
    await page.keyboard.press('Backspace');
    await page.keyboard.type(name, { delay: 30 });
    await page.waitForTimeout(800);
    const matches = await page.locator('.quick-input-list .monaco-list-row').count();
    if (matches > 0) await page.locator('.quick-input-list .monaco-list-row').first().click();
    else await page.keyboard.press('Enter');
    await page.waitForTimeout(1800);
    const state = await page.evaluate(() => ({
      activeTab: document.querySelector('.tabs-container .tab.active .label-name')?.textContent || '',
      firstLines: (document.querySelector('.monaco-editor .view-lines')?.innerText || '').slice(0, 90).replace(/\n/g, ' | '),
      toast: (document.querySelector('.notifications-toasts')?.innerText || '').slice(0, 200).replace(/\n/g, ' | '),
    }));
    openReports.push({ file: name, matches, ...state, opened: !!state.activeTab && !!state.firstLines });
  } catch (e) {
    openReports.push({ file: name, opened: false, error: e.message.split('\n')[0] });
    errors.push('OPEN FILE ' + name + ': ' + e.message.split('\n')[0]);
  }
}

const info = await page.evaluate(() => {
  const q = (s) => !!document.querySelector(s);
  return {
    title: document.title,
    workbench: q('.monaco-workbench'),
    activityBar: q('#workbench .activitybar'),
    editor: q('.monaco-editor'),
    sideBar: q('.monaco-workbench .part.sidebar'),
    commandCenter: (document.querySelector('.command-center')?.innerText || '').slice(0, 200).replace(/\n/g, ' | '),
    statusBar: (document.querySelector('.part.statusbar')?.innerText || '').slice(0, 300).replace(/\n/g, ' | '),
    bodyText: (document.body.innerText || '').slice(0, 300).replace(/\n/g, ' | '),
  };
});

await page.screenshot({ path: SHOT });

console.log('=== WORKBENCH VALIDATION ===');
console.log('url:', URL);
console.log('shell(#workbench):', shell);
console.log(JSON.stringify(info, null, 2));
console.log('--- file opens ---');
for (const r of openReports) console.log(JSON.stringify(r));
console.log('console errors:', errors.length);
for (const e of errors.slice(0, 20)) console.log('  ERR:', e.slice(0, 300));
console.log('failed requests:', failedRequests.length);
for (const f of failedRequests.slice(0, 20)) console.log('  HTTP:', f.slice(0, 240));

await browser.close();
