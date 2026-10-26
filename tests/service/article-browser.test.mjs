import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtemp, mkdir, writeFile, readFile, rm, access } from 'node:fs/promises';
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

test('AR-05: real article preparation, import, evaluation, export and stale clearing', { timeout: 90000 }, async t => {
  const directory = await mkdtemp(join(tmpdir(), 'adt-article-browser-'));
  const port = await unusedPort();
  const origin = `http://127.0.0.1:${port}`;
  const token = 'synthetic-article-browser-only';
  const binary = process.env.ADT_SERVER_BINARY || resolve(root, 'target', 'debug', process.platform === 'win32' ? 'adt-server.exe' : 'adt-server');
  await access(binary);
  await access(resolve(root, 'apps/admin/dist/index.html'));
  const configPath = join(directory, 'server.json');
  await writeFile(configPath, JSON.stringify({
    bind: `127.0.0.1:${port}`, data_root: join(directory, 'data'), admin_root: resolve(root, 'apps/admin/dist'),
    allowed_hosts: [`127.0.0.1:${port}`], allowed_origins: [origin], adapters: {},
    principals: [{ token_sha256: createHash('sha256').update(token).digest('hex'), principal: { tenant_id: 'article-browser', subject: 'synthetic-operator', profile_ids: ['*'], can_create_profiles: true } }],
  }));
  const server = spawn(binary, ['--config', configPath], { cwd: root, shell: false, stdio: ['ignore', 'pipe', 'pipe'] });
  let output = ''; let spawnError;
  server.once('error', error => { spawnError = error; });
  server.stdout.on('data', chunk => { output = (output + chunk.toString()).slice(-6000); });
  server.stderr.on('data', chunk => { output = (output + chunk.toString()).slice(-6000); });
  const closed = new Promise(accept => server.once('close', accept));
  let browser; let page; let finished = false;
  const artifacts = process.env.ADT_BROWSER_ARTIFACTS ? resolve(process.env.ADT_BROWSER_ARTIFACTS) : join(directory, 'captures');
  await mkdir(artifacts, { recursive: true });
  t.after(async () => {
    if (!finished && page && !page.isClosed()) {
      await page.screenshot({ path: join(artifacts, 'article-failure.png'), fullPage: true, timeout: 5000 }).catch(() => {});
      await page.locator('body').ariaSnapshot({ timeout: 5000 }).then(value => writeFile(join(artifacts, 'article-failure.aria.txt'), value)).catch(() => {});
      t.diagnostic(`Article failure captures: ${artifacts}`);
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
    if (server.exitCode !== null) throw new Error(`Axum exited before article acceptance: ${output}`);
    try { if ((await fetch(origin, { signal: AbortSignal.timeout(600) })).ok) { ready = true; break; } } catch { /* Bounded local process startup. */ }
    await delay(100);
  }
  assert.ok(ready, `Axum did not serve admin: ${output}`);
  async function api(path, method = 'GET', body) {
    const response = await fetch(`${origin}/api/v1${path}`, { method, headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(5000) });
    assert.ok(response.ok, `Synthetic setup ${method} ${path}: HTTP ${response.status}`);
    return response.json();
  }
  const profile = await api('/profiles', 'POST', { name: 'Mira article — synthetic', description: 'AI-generated synthetic acceptance fixtures, never authentic owner samples.' });
  const other = await api('/profiles', 'POST', { name: 'Sol article — synthetic', description: 'Isolation negative control.' });
  const original = 'A shared checklist makes responsibilities visible. Give each task one owner and a due date. Ask the team to record what they observed before marking the task complete. ';
  const training = original.repeat(85);
  const holdout = 'SYNTHETIC_HOLDOUT_TEXT_NEVER_IN_ARTICLE_PACKET. The quiet pause before agreeing matters because people may be seeing different constraints. Ask them to explain those constraints first.';
  function evidence(source_id, text, split = 'training', channel = 'public article', uses = ['voice_analysis', 'generation']) {
    return { source_id, text, authorship: 'human_original', context: { channel, audience: 'small team coordinators', occurred_at: null }, permissions: { consent_confirmed: true, allowed_uses: uses, source_authority: 'Synthetic fixture authorship assertion only; no real author.' }, split, reviewed_spans: [{ start_byte: 0, end_byte: Buffer.byteLength(text), authorship: 'human_original' }], span_review_confirmed: true };
  }
  const source = await api(`/profiles/${profile.id}/evidence`, 'POST', evidence('synthetic-article-original', training));
  await api(`/profiles/${profile.id}/evidence`, 'POST', evidence('synthetic-second-register', 'A planning note should name who can resolve a conflicting requirement. '.repeat(30), 'training', 'private note'));
  await api(`/profiles/${profile.id}/evidence`, 'POST', evidence('synthetic-held-out', holdout, 'held_out', 'public article', ['evaluation']));
  browser = await chromium.launch({ channel: process.env.ADT_BROWSER_CHANNEL || 'chrome', headless: true });
  page = await browser.newPage({ viewport: { width: 1440, height: 1100 }, reducedMotion: 'reduce', acceptDownloads: true });
  const errors = []; page.on('pageerror', error => errors.push(error.message));
  await page.goto(origin);
  await page.getByLabel('Access token').fill(token);
  await page.getByRole('button', { name: 'Open workspace' }).click();
  await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Mira article/ }).click();
  const workbench = page.getByRole('region', { name: 'Article workbench', exact: true });
  await workbench.getByLabel('Article title').waitFor();
  await workbench.getByLabel('Article title').fill('A checklist people can actually use');
  await workbench.getByLabel('Reader’s real-life problem').fill('Three people assume someone else owns the handoff.');
  await workbench.getByLabel('Why the reader cares').fill('A missed handoff delays the work and creates avoidable confusion.');
  await workbench.getByLabel('Article audience').fill('small team coordinators');
  await workbench.getByLabel('Article channel').fill('public article');
  await workbench.getByLabel('What the reader should be able to do').fill('Agree on a named owner and an observable completion condition.');
  await workbench.getByLabel('Mechanism to explain').fill('Visible ownership creates a shared expectation that can be checked.');
  await workbench.getByLabel('Usable result to deliver').fill('A copyable handoff worksheet with instructions and a worked check.');
  await workbench.getByRole('checkbox', { name: /synthetic-article-original/ }).check();
  assert.equal(await workbench.getByRole('checkbox', { name: /synthetic-held-out/ }).count(), 0);
  const prepare = workbench.getByRole('button', { name: 'Prepare writing packet', exact: true });
  await prepare.focus(); await page.keyboard.press('Tab'); await page.keyboard.press('Shift+Tab');
  assert.notEqual(await prepare.evaluate(element => getComputedStyle(element).outlineStyle), 'none', 'keyboard focus visible');
  await page.keyboard.press('Enter');
  await workbench.getByRole('heading', { name: 'Writing packet: A checklist people can actually use', exact: true }).waitFor();
  assert.ok(!(await workbench.textContent()).includes(holdout), 'held-out body absent from packet DOM');
  await workbench.getByText('Read selected source excerpts', { exact: true }).click();
  assert.equal(await workbench.locator('.article-excerpt pre').textContent(), training);
  await workbench.getByRole('textbox', { name: 'Opening: problem and stakes', exact: true }).fill('The handoff stalls because everyone expects someone else to move it. A shared checklist makes responsibilities visible.');
  await workbench.getByRole('textbox', { name: 'Draft mechanism: make the theory accessible', exact: true }).fill('A named owner reduces ambiguity. An observable completion condition lets the next person check the handoff instead of guessing.');
  await workbench.getByRole('textbox', { name: 'Conclusion: connect to the usable result', exact: true }).fill('Copy the worksheet, assign one owner, and record an observed result before handing the task over.');
  await workbench.getByLabel('Exact claim from that section').fill('This sentence is not in the draft.');
  await workbench.getByRole('button', { name: 'Add citation', exact: true }).click();
  assert.match(await workbench.getByRole('alert').innerText(), /must occur exactly/);
  await workbench.getByLabel('Exact claim from that section').fill('A shared checklist makes responsibilities visible.');
  await workbench.getByRole('button', { name: 'Add citation', exact: true }).click();
  await workbench.getByLabel('Artifact description').fill('Handoff worksheet');
  await workbench.getByLabel('Artifact content or code').fill('| Task | Owner | Due | Completion evidence |\n| Prepare note | Mira | Friday | Recipient confirms receipt |');
  await workbench.getByLabel('How to use it').fill('Copy the table into a shared document. Fill one row per handoff and confirm the owner agrees.');
  await workbench.getByLabel('Expected result', { exact: true }).fill('Each row has one owner and observable completion evidence.');
  await workbench.getByLabel('Operator-reported verification').selectOption('pass');
  await workbench.getByLabel('Verification method', { exact: true }).fill('Manually completed the synthetic worksheet and checked each field.');
  await workbench.getByLabel('Observed verification result').fill('The single row has a named owner, due date and observable receipt condition.');
  await workbench.getByRole('button', { name: 'Import draft', exact: true }).click();
  await workbench.getByRole('button', { name: 'View draft evaluation', exact: true }).waitFor();
  await workbench.getByRole('button', { name: 'View draft evaluation', exact: true }).click();
  await workbench.getByText('Human voice: pending', { exact: true }).waitFor();
  assert.match(await workbench.locator('.article-evaluation').innerText(), /1 eligible held-out samples/);
  assert.ok(!(await workbench.textContent()).includes(holdout), 'evaluation returns no held-out body');
  await page.screenshot({ path: join(artifacts, 'article-desktop.png'), fullPage: true });
  await page.setViewportSize({ width: 320, height: 900 });
  await page.screenshot({ path: join(artifacts, 'article-narrow.png'), fullPage: true });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'article controls fit narrow viewport');
  const markdownDownload = page.waitForEvent('download');
  await workbench.getByRole('button', { name: 'Download Markdown', exact: true }).click();
  const markdown = await readFile(await (await markdownDownload).path(), 'utf8');
  assert.match(markdown, /A shared checklist makes responsibilities visible/);
  assert.ok(!markdown.includes(holdout));
  const manifestDownload = page.waitForEvent('download');
  await workbench.getByRole('button', { name: 'Download provenance manifest', exact: true }).click();
  const manifest = JSON.parse(await readFile(await (await manifestDownload).path(), 'utf8'));
  assert.equal(manifest.provenance.authorship, 'ai_generated');
  assert.equal(manifest.provenance.model, null);
  assert.equal(manifest.human_voice_verdict, 'pending');
  assert.equal(manifest.artifact_verification_basis, 'operator_reported_not_executed');
  const firstHash = manifest.draft_sha256;
  // Role names stay stable when React restores textarea defaultValue on revision remount.
  assert.equal(await workbench.getByRole('textbox', { name: 'Opening: problem and stakes', exact: true }).inputValue(), 'The handoff stalls because everyone expects someone else to move it. A shared checklist makes responsibilities visible.');
  assert.equal(await workbench.getByRole('textbox', { name: 'Draft mechanism: make the theory accessible', exact: true }).inputValue(), 'A named owner reduces ambiguity. An observable completion condition lets the next person check the handoff instead of guessing.');
  assert.equal(await workbench.getByRole('textbox', { name: 'Conclusion: connect to the usable result', exact: true }).inputValue(), 'Copy the worksheet, assign one owner, and record an observed result before handing the task over.');
  await workbench.getByRole('textbox', { name: 'Opening: problem and stakes', exact: true }).fill('The handoff stalls because everyone expects someone else to move it. A shared checklist makes responsibilities visible. Begin with the smallest handoff.');
  await workbench.getByRole('button', { name: 'Save draft revision', exact: true }).click();
  await workbench.getByRole('button', { name: 'View draft evaluation', exact: true }).click();
  await workbench.getByText('Human voice: pending', { exact: true }).waitFor();
  assert.ok(!(await workbench.locator('.article-evaluation').innerText()).includes(firstHash), 'revision discards previous evaluation hash');
  await page.setViewportSize({ width: 1440, height: 1100 });
  await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Sol article/ }).click();
  await page.getByRole('heading', { name: other.name, exact: true }).waitFor();
  assert.equal(await page.locator('.article-packet').count(), 0, 'profile switch clears private article');
  await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Mira article/ }).click();
  await workbench.getByRole('button', { name: `Open article ${manifest.metadata.id}`, exact: true }).click();
  await workbench.getByRole('heading', { name: 'Writing packet: A checklist people can actually use', exact: true }).waitFor();
  await api(`/profiles/${profile.id}/evidence/${source.id}`, 'DELETE');
  await workbench.getByRole('button', { name: 'Download Markdown', exact: true }).click();
  await page.getByText('Article content cleared while the current corpus is refreshed.', { exact: false }).waitFor();
  await workbench.getByText('Source corpus changed; prepare a new packet.', { exact: true }).waitFor();
  assert.equal(await page.locator('.article-packet').count(), 0, 'remote corpus change clears old article before export');
  assert.equal(await page.locator('.article-draft').count(), 0, 'old private editor unmounted');
  assert.deepEqual(await page.evaluate(() => ({ local: Object.keys(localStorage), session: Object.keys(sessionStorage) })), { local: [], session: [] });
  await page.getByRole('button', { name: 'Sign out' }).click();
  await page.getByLabel('Access token').waitFor();
  assert.equal(await page.getByLabel('Access token').inputValue(), '');
  assert.deepEqual(errors, []);
  finished = true;
  t.diagnostic(`Real article workflow verified with synthetic author assertions; no runtime/provider calls. Captures: ${artifacts}`);
});
