import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtemp, mkdir, writeFile, rm, access } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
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

test('ADT-06: real Axum / React profile, evidence, jobs and revocation flow', { timeout: 90000 }, async t => {
  const directory = await mkdtemp(join(tmpdir(), 'adt-browser-'));
  const port = await unusedPort();
  const origin = `http://127.0.0.1:${port}`;
  const token = 'synthetic-browser-administrator-only';
  const restrictedToken = 'synthetic-browser-restricted-only';
  const binary = process.env.ADT_SERVER_BINARY || resolve(root, 'target', 'debug', process.platform === 'win32' ? 'adt-server.exe' : 'adt-server');
  await access(binary);
  await access(resolve(root, 'apps/admin/dist/index.html'));
  const config = {
    bind: `127.0.0.1:${port}`,
    data_root: join(directory, 'data'),
    admin_root: resolve(root, 'apps/admin/dist'),
    allowed_hosts: [`127.0.0.1:${port}`],
    allowed_origins: [origin],
    principals: [
      { token_sha256: createHash('sha256').update(token).digest('hex'), principal: { tenant_id: 'browser-tenant', subject: 'browser-operator', profile_ids: ['*'], can_create_profiles: true } },
      { token_sha256: createHash('sha256').update(restrictedToken).digest('hex'), principal: { tenant_id: 'browser-tenant', subject: 'browser-restricted', profile_ids: ['00000000-0000-4000-8000-000000000000'], can_create_profiles: false } },
    ],
    adapters: {},
  };
  const configFile = join(directory, 'server.json');
  await writeFile(configFile, JSON.stringify(config));
  const server = spawn(binary, ['--config', configFile], { cwd: root, shell: false, stdio: ['ignore', 'pipe', 'pipe'] });
  let output = '';
  let spawnError;
  server.once('error', error => { spawnError = error; });
  server.stdout.on('data', data => { output = (output + data.toString()).slice(-6000); });
  server.stderr.on('data', data => { output = (output + data.toString()).slice(-6000); });
  const serverClosed = new Promise(accept => server.once('close', accept));
  let browser;
  let page;
  let flowCompleted = false;
  const artifacts = process.env.ADT_BROWSER_ARTIFACTS ? resolve(process.env.ADT_BROWSER_ARTIFACTS) : join(directory, 'captures');
  await mkdir(artifacts, { recursive: true });
  t.after(async () => {
    if (!flowCompleted && page && !page.isClosed()) {
      const captures = await Promise.allSettled([
        page.screenshot({ path: join(artifacts, 'admin-failure.png'), fullPage: true, timeout: 5000 }),
        page.locator('body').ariaSnapshot({ timeout: 5000 }).then(snapshot => writeFile(join(artifacts, 'admin-failure.aria.txt'), snapshot)),
      ]);
      for (const capture of captures) if (capture.status === 'rejected') t.diagnostic(`Failure capture unavailable: ${capture.reason}`);
      t.diagnostic(`Browser failure captures: ${artifacts}`);
    }
    if (browser) await browser.close();
    if (server.exitCode === null) server.kill('SIGTERM');
    await serverClosed;
    if (flowCompleted || process.env.ADT_BROWSER_ARTIFACTS) await rm(directory, { recursive: true, force: true });
    else t.diagnostic(`Retained synthetic failure staging: ${directory}`);
  });
  let ready = false;
  for (let attempt = 0; attempt < 80; attempt++) {
    if (spawnError) throw spawnError;
    if (server.exitCode !== null) throw new Error(`Server exited before browser acceptance: ${output}`);
    try { const response = await fetch(origin, { signal: AbortSignal.timeout(600) }); if (response.ok) { ready = true; break; } } catch { /* Local process startup only; bounded below. */ }
    await delay(100);
  }
  assert.ok(ready, `Axum did not serve the built admin: ${output}`);
  browser = await chromium.launch({ channel: process.env.ADT_BROWSER_CHANNEL || 'chrome', headless: true });
  const context = await browser.newContext({ viewport: { width: 1440, height: 1100 }, reducedMotion: 'reduce' });
  page = await context.newPage();
  const consoleErrors = [];
  page.on('pageerror', error => consoleErrors.push(error.message));
  await page.goto(origin);
  await page.getByLabel('Access token').fill('synthetic-invalid-token');
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByRole('alert').waitFor();
  assert.match(await page.getByRole('alert').innerText(), /token was not accepted/i);
  await page.getByLabel('Access token').fill(restrictedToken);
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByRole('button', { name: 'Create your first profile' }).click();
  await page.getByLabel('Profile name').fill('Forbidden synthetic profile');
  const deniedCreate = page.waitForResponse(response => response.url() === `${origin}/api/v1/profiles` && response.request().method() === 'POST');
  await page.getByRole('button', { name: 'Create profile', exact: true }).click();
  assert.equal((await deniedCreate).status(), 404, 'real service rejects a restricted principal mutation with its non-disclosing authorization response');
  await page.getByRole('alert').waitFor();
  assert.match(await page.getByRole('alert').innerText(), /unavailable for your access/i);
  assert.equal(await page.locator('.notice').count(), 0, 'failed mutation displays no success notice');
  assert.equal(await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button').count(), 0, 'failed mutation adds no profile to the rail');
  assert.ok(await page.getByRole('heading', { name: 'Create a profile', exact: true }).isVisible(), 'failed mutation retains the form for recovery');
  await page.screenshot({ path: join(artifacts, 'admin-denied-mutation.png'), fullPage: true });
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Access token').fill(token);
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByRole('button', { name: 'Create your first profile' }).waitFor();
  assert.equal(await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button').count(), 0, 'administrator confirms denied creation made no persistent profile');
  await page.screenshot({ path: join(artifacts, 'admin-empty.png'), fullPage: true });
  await page.getByRole('button', { name: 'Create your first profile' }).click();
  await page.getByLabel('Profile name').fill('Mira — synthetic author');
  await page.getByLabel('Description').fill('Synthetic acceptance profile. No real author evidence.');
  await page.getByRole('button', { name: 'Create profile', exact: true }).click();
  await page.getByRole('heading', { name: 'Mira — synthetic author', exact: true }).waitFor();
  await page.getByRole('button', { name: 'Add evidence', exact: true }).click();
  await page.getByLabel('Source identifier').fill('synthetic-interview-001');
  await page.getByLabel('Authorship', { exact: true }).selectOption('uncertain');
  const original = 'Original ideas need context.';
  const text = `${original} A quoted passage follows.`;
  await page.getByLabel('Source text', { exact: true }).fill(text);
  await page.getByLabel('Channel', { exact: true }).fill('synthetic interview');
  await page.getByLabel('Audience', { exact: true }).fill('test reviewers');
  await page.getByText('Review original passages', { exact: false }).click();
  await page.getByLabel('Source text', { exact: true }).evaluate((element, length) => { element.focus(); element.setSelectionRange(0, length); }, original.length);
  await page.getByRole('button', { name: 'Add selected passage' }).click();
  await page.getByLabel('I reviewed these passages and confirm the recorded authorship.').check();
  await page.getByLabel('Authorization basis').fill('Synthetic fixture created for local acceptance; no private source.');
  await page.getByLabel('Voice analysis', { exact: true }).check();
  await page.getByLabel('I confirm that collection and the selected uses are authorized for this profile.').check();
  await page.getByRole('button', { name: 'Save evidence' }).click();
  await page.getByRole('heading', { name: 'synthetic-interview-001', exact: true }).waitFor();
  await page.getByText('Inspect source and provenance', { exact: true }).click();
  assert.equal(await page.locator('.source-details pre').innerText(), text);
  assert.ok(await page.getByText('1 reviewed passages', { exact: true }).isVisible());
  await page.getByRole('button', { name: 'Rebuild inventory', exact: true }).click();
  await page.locator('.job-state .state-completed').waitFor({ timeout: 15000 });
  await page.getByRole('list', { name: 'Persisted job events' }).locator('li').first().waitFor();
  assert.ok((await page.getByRole('list', { name: 'Persisted job events' }).locator('li').count()) >= 2);

  await page.screenshot({ path: join(artifacts, 'admin-desktop.png'), fullPage: true });
  await page.setViewportSize({ width: 320, height: 900 });
  await page.screenshot({ path: join(artifacts, 'admin-narrow.png'), fullPage: true });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), '320px layout has no horizontal overflow');
  await page.setViewportSize({ width: 1440, height: 1100 });
  await page.getByRole('button', { name: '+ New profile', exact: true }).click();
  await page.getByLabel('Profile name').fill('Sol — synthetic author');
  await page.getByRole('button', { name: 'Create profile', exact: true }).click();
  await page.getByRole('heading', { name: 'Sol — synthetic author', exact: true }).waitFor();
  await page.getByRole('heading', { name: 'No evidence yet', exact: true }).waitFor();
  assert.equal(await page.getByRole('heading', { name: 'synthetic-interview-001', exact: true }).count(), 0);
  const mira = page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Mira/ });
  await mira.focus();
  await page.keyboard.press('Enter');
  await page.getByRole('heading', { name: 'synthetic-interview-001', exact: true }).waitFor();
  const remove = page.getByRole('button', { name: 'Remove evidence synthetic-interview-001', exact: true });
  await remove.focus();
  assert.notEqual(await remove.evaluate(element => getComputedStyle(element).outlineStyle), 'none', 'keyboard focus is visible');
  await page.keyboard.press('Enter');
  await page.getByRole('dialog').waitFor();
  await page.getByRole('button', { name: 'Remove evidence', exact: true }).click();
  await page.getByRole('heading', { name: 'No evidence yet', exact: true }).waitFor();
  assert.equal(await page.locator('.source-details pre').count(), 0);
  assert.deepEqual(await page.evaluate(() => ({ local: Object.keys(localStorage), session: Object.keys(sessionStorage) })), { local: [], session: [] });
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Access token').waitFor();
  assert.equal(await page.getByLabel('Access token').inputValue(), '');
  assert.deepEqual(consoleErrors, []);
  flowCompleted = true;
  t.diagnostic(`Real Axum + React + Chrome flow completed; screenshots ${artifacts}; external adapters not contacted.`);
});
