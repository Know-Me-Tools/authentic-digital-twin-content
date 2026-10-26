import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtemp, mkdir, writeFile, readFile, rm, access } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { createServer } from 'node:net';
import { setTimeout as delay } from 'node:timers/promises';

const root = fileURLToPath(new URL('../../', import.meta.url));
const require = createRequire(new URL('../../apps/admin/package.json', import.meta.url));
const { chromium } = require('playwright');

async function unusedPort() {
  const server = createServer();
  await new Promise((accept, reject) => server.once('error', reject).listen(0, '127.0.0.1', accept));
  const { port } = server.address();
  await new Promise((accept, reject) => server.close(error => error ? reject(error) : accept()));
  return port;
}

test('AX07 real Axum / React / compiled discovery: explicit host access and truthful inventory states', { timeout: 90000 }, async t => {
  const directory = await mkdtemp(join(tmpdir(), 'adt-discovery-browser-'));
  const port = await unusedPort();
  const origin = `http://127.0.0.1:${port}`;
  const token = 'synthetic-discovery-operator';
  const ordinaryToken = 'synthetic-profile-admin-not-host-operator';
  const binary = process.env.ADT_SERVER_BINARY || resolve(root, 'target/debug', process.platform === 'win32' ? 'adt-server.exe' : 'adt-server');
  await access(binary);
  await access(resolve(root, 'apps/admin/dist/index.html'));
  const fixturePath = join(directory, 'fixture.json');
  const callsPath = join(directory, 'calls.txt');
  const wrapperPath = join(directory, 'fixture-helper.mjs');
  const helperUrl = pathToFileURL(resolve(root, 'scripts/service-discovery/discover.mjs')).href;
  await writeFile(callsPath, '');
  await writeFile(wrapperPath, `import { appendFileSync } from 'node:fs';\nimport { main } from ${JSON.stringify(helperUrl)};\nappendFileSync(${JSON.stringify(callsPath)}, 'called\\n');\nmain(['--fixture', ${JSON.stringify(fixturePath)}]);\n`);
  const service = { filename: 'synthetic.uar.plist', domain: 'user', label: 'synthetic.uar', program: '/synthetic/secret-path/uar', arguments: ['uar', '--host', '127.0.0.1', '--port', '1906', '--token', 'SECRET_DISCOVERY_BROWSER_CANARY'], loaded: true, pid: 123, executable_exists: true };
  const fixture = (platform = 'darwin', services = [service]) => ({ inventory: { platform, services, available: true } });
  await writeFile(fixturePath, JSON.stringify(fixture()));
  const principal = (subject, secret) => ({ token_sha256: createHash('sha256').update(secret).digest('hex'), principal: { tenant_id: 'discovery-test', subject, profile_ids: ['*'], can_create_profiles: true } });
  const config = {
    bind: `127.0.0.1:${port}`, data_root: join(directory, 'data'), admin_root: resolve(root, 'apps/admin/dist'),
    allowed_hosts: [`127.0.0.1:${port}`], allowed_origins: [origin],
    principals: [principal('operator', token), principal('ordinary', ordinaryToken)], adapters: {},
    discovery: { node_executable: process.execPath, helper_path: wrapperPath, allowed_operators: [{ tenant_id: 'discovery-test', subject: 'operator' }], overrides: [] },
  };
  const configPath = join(directory, 'server.json');
  await writeFile(configPath, JSON.stringify(config));
  const server = spawn(binary, ['--config', configPath], { cwd: root, shell: false, stdio: ['ignore', 'pipe', 'pipe'] });
  let spawnError;
  let output = '';
  server.once('error', error => { spawnError = error; });
  server.stdout.on('data', data => { output = (output + data.toString()).slice(-6000); });
  server.stderr.on('data', data => { output = (output + data.toString()).slice(-6000); });
  const closed = new Promise(accept => server.once('close', accept));
  let browser;
  let page;
  let finished = false;
  const artifacts = process.env.ADT_BROWSER_ARTIFACTS ? resolve(process.env.ADT_BROWSER_ARTIFACTS) : join(directory, 'captures');
  await mkdir(artifacts, { recursive: true });
  t.after(async () => {
    if (!finished && page && !page.isClosed()) {
      await page.screenshot({ path: join(artifacts, 'discovery-failure.png'), fullPage: true, timeout: 5000 }).catch(() => {});
      t.diagnostic(`Discovery failure capture: ${artifacts}`);
    }
    if (browser) await browser.close();
    if (server.exitCode === null) server.kill('SIGTERM');
    await closed;
    if (finished || process.env.ADT_BROWSER_ARTIFACTS) await rm(directory, { recursive: true, force: true });
    else t.diagnostic(`Retained synthetic staging: ${directory}`);
  });
  let ready = false;
  for (let attempt = 0; attempt < 80; attempt++) {
    if (spawnError) throw spawnError;
    if (server.exitCode !== null) throw new Error(`Axum exited before discovery acceptance: ${output}`);
    try { if ((await fetch(origin, { signal: AbortSignal.timeout(600) })).ok) { ready = true; break; } } catch { /* Bounded local startup wait. */ }
    await delay(100);
  }
  assert.ok(ready, `Axum did not serve admin: ${output}`);
  browser = await chromium.launch({ channel: process.env.ADT_BROWSER_CHANNEL || 'chrome', headless: true });
  page = await browser.newPage({ viewport: { width: 1440, height: 1100 }, reducedMotion: 'reduce' });
  const errors = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto(origin);
  await page.getByLabel('Access token').fill(ordinaryToken);
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByText('Integration status', { exact: true }).click();
  const button = page.getByRole('button', { name: 'Inspect installed services', exact: true });
  await button.waitFor();
  assert.equal(await readFile(callsPath, 'utf8'), '', 'opening admin does not invoke host discovery');
  // Enter keyboard navigation from the opened summary; programmatic focus after a mouse
  // click intentionally need not match :focus-visible in the browser.
  await page.keyboard.press('Tab');
  assert.ok(await button.evaluate(element => document.activeElement === element), 'Tab reaches the inspection action');
  assert.notEqual(await button.evaluate(element => getComputedStyle(element).outlineStyle), 'none', 'keyboard focus has a visible outline');
  const denied = page.waitForResponse(response => response.url() === `${origin}/api/service-discovery`);
  await page.keyboard.press('Enter');
  assert.equal((await denied).status(), 403);
  await page.getByRole('alert').waitFor();
  assert.match(await page.getByRole('alert').innerText(), /does not have host discovery permission/);
  assert.equal(await readFile(callsPath, 'utf8'), '', 'profile administration does not authorize helper execution');
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Access token').fill(token);
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByText('Integration status', { exact: true }).click();
  await page.getByRole('button', { name: 'Inspect installed services', exact: true }).click();
  await page.getByText('Synthetic acceptance inventory.', { exact: false }).waitFor();
  const uar = page.getByRole('article', { name: 'UAR discovery', exact: true });
  assert.match(await uar.innerText(), /requires verification/i);
  await uar.getByText('synthetic.uar', { exact: true }).click();
  assert.equal(await uar.locator('dt', { hasText: /^Running$/ }).locator('+ dd').innerText(), 'running · PID 123');
  for (const key of ['Health', 'Compatibility']) assert.equal(await uar.locator('dt', { hasText: new RegExp(`^${key}$`) }).locator('+ dd').innerText(), 'unknown');
  assert.equal(await uar.locator('dt', { hasText: /^Authorization$/ }).locator('+ dd').innerText(), 'not granted');
  const body = await page.locator('body').innerText();
  assert.ok(!body.includes('SECRET_DISCOVERY_BROWSER_CANARY') && !body.includes('secret-path'));
  assert.equal((await readFile(callsPath, 'utf8')).trim().split('\n').length, 1);
  await page.screenshot({ path: join(artifacts, 'discovery-desktop.png'), fullPage: true });
  await page.setViewportSize({ width: 320, height: 900 });
  await page.screenshot({ path: join(artifacts, 'discovery-narrow.png'), fullPage: true });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'discovery fits 320px viewport');
  await writeFile(fixturePath, JSON.stringify(fixture('darwin', [service, { ...service, filename: 'other.uar.plist', label: 'other.uar' }])));
  await page.getByRole('button', { name: 'Refresh service inventory', exact: true }).click();
  await uar.getByText('ambiguous', { exact: true }).waitFor();
  await writeFile(fixturePath, JSON.stringify(fixture('linux')));
  await page.getByRole('button', { name: 'Refresh service inventory', exact: true }).click();
  await page.getByText('Automatic launch-agent discovery is unavailable on this platform.', { exact: false }).waitFor();
  await writeFile(fixturePath, '{invalid synthetic fixture');
  await page.getByRole('button', { name: 'Refresh service inventory', exact: true }).click();
  await page.getByRole('alert').waitFor();
  assert.match(await page.getByRole('alert').innerText(), /could not be inspected/);
  assert.equal(await page.getByRole('article', { name: 'UAR discovery', exact: true }).count(), 0, 'failed refresh clears obsolete receipt');
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Access token').waitFor();
  assert.deepEqual(errors, []);
  finished = true;
  t.diagnostic(`Real Axum / React / compiled helper acceptance complete; synthetic inventory only; screenshots ${artifacts}.`);
});
