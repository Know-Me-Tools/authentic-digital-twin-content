import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { spawn } from 'node:child_process';
import { createRequire } from 'node:module';
import { mkdtemp, mkdir, writeFile, readFile, rm, access } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { resolve, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer as createNetServer } from 'node:net';
import { createServer as createHttpServer } from 'node:http';
import { setTimeout as delay } from 'node:timers/promises';

const root = fileURLToPath(new URL('../../', import.meta.url));
const require = createRequire(new URL('../../apps/admin/package.json', import.meta.url));
const { chromium } = require('playwright');

async function unusedPort() {
  const server = createNetServer();
  await new Promise((accept, reject) => server.once('error', reject).listen(0, '127.0.0.1', accept));
  const { port } = server.address();
  await new Promise((accept, reject) => server.close(error => error ? reject(error) : accept()));
  return port;
}

test('AC-05: selected-evidence composition, export and uncertain outcome in real admin', { timeout: 90000 }, async t => {
  const directory = await mkdtemp(join(tmpdir(), 'adt-composition-browser-'));
  const port = await unusedPort();
  const origin = `http://127.0.0.1:${port}`;
  const token = 'synthetic-composition-browser-only';
  const binary = process.env.ADT_SERVER_BINARY || resolve(root, 'target', 'debug', process.platform === 'win32' ? 'adt-server.exe' : 'adt-server');
  await access(binary);
  await access(resolve(root, 'apps/admin/dist/index.html'));
  const calls = [];
  let providerMode = 'success';
  const provider = createHttpServer(async (request, response) => {
    const chunks = [];
    for await (const chunk of request) chunks.push(chunk);
    const body = JSON.parse(Buffer.concat(chunks).toString('utf8'));
    calls.push({ method: request.method, path: request.url, body });
    const data = JSON.parse(body.messages[1].content);
    const excerpt = data.excerpts[0];
    const claim = 'A shared checklist makes responsibility visible.';
    const candidate = {
      opening: `The handoff stops when each person expects someone else to move it. ${claim}`,
      mechanism: 'Name one owner and an observable completion condition. The next person can check the evidence instead of guessing what a completion message meant.',
      conclusion: 'Copy the worksheet for one pending handoff. Leave the decision unresolved when the required observation is missing.',
      citations: [{ section: 'opening', claim, evidence_id: excerpt.evidence_id, content_sha256: excerpt.content_sha256, start_byte: excerpt.start_byte, end_byte: excerpt.end_byte }],
      artifact: { description: 'Synthetic handoff worksheet', content: '| Task | Owner | Observed evidence | Decision |\n| | | | |', use_instructions: 'Fill one row for a pending handoff, then compare its evidence with the agreed completion condition.', expected_result: 'A named owner and an evidence-backed decision, or an explicit unresolved condition.' },
    };
    response.writeHead(200, { 'content-type': 'application/json' });
    response.end(JSON.stringify({ id: `synthetic-response-${calls.length}`, model: 'synthetic-model', choices: [{ index: 0, finish_reason: providerMode === 'success' ? 'stop' : 'tool_calls', message: providerMode === 'success' ? { role: 'assistant', content: JSON.stringify(candidate) } : { role: 'assistant', content: null, tool_calls: [{ id: 'synthetic-tool', type: 'function', function: { name: 'do_not_execute', arguments: '{}' } }] } }] }));
  });
  await new Promise((accept, reject) => provider.once('error', reject).listen(0, '127.0.0.1', accept));
  const providerEndpoint = `http://127.0.0.1:${provider.address().port}/v1`;
  const configPath = join(directory, 'server.json');
  const config = {
    bind: `127.0.0.1:${port}`, data_root: join(directory, 'data'), admin_root: resolve(root, 'apps/admin/dist'),
    allowed_hosts: [`127.0.0.1:${port}`], allowed_origins: [origin], adapters: {},
    principals: [{ token_sha256: createHash('sha256').update(token).digest('hex'), principal: { tenant_id: 'composition-browser', subject: 'synthetic-operator', profile_ids: ['*'], can_create_profiles: true } }],
  };
  let server; let closed; let output = ''; let browser; let page; let finished = false;
  const artifacts = process.env.ADT_BROWSER_ARTIFACTS ? resolve(process.env.ADT_BROWSER_ARTIFACTS) : join(directory, 'captures');
  await mkdir(artifacts, { recursive: true });
  async function stop() {
    if (server?.exitCode === null) server.kill('SIGTERM');
    if (closed) await closed;
  }
  async function start() {
    await writeFile(configPath, JSON.stringify(config));
    server = spawn(binary, ['--config', configPath], { cwd: root, shell: false, stdio: ['ignore', 'pipe', 'pipe'] });
    let spawnError;
    server.once('error', error => { spawnError = error; });
    server.stdout.on('data', chunk => { output = (output + chunk.toString()).slice(-6000); });
    server.stderr.on('data', chunk => { output = (output + chunk.toString()).slice(-6000); });
    closed = new Promise(accept => server.once('close', accept));
    for (let attempt = 0; attempt < 80; attempt++) {
      if (spawnError) throw spawnError;
      if (server.exitCode !== null) throw new Error(`Axum exited before composition acceptance: ${output}`);
      try { if ((await fetch(origin, { signal: AbortSignal.timeout(600) })).ok) return; } catch { /* Bounded local process startup. */ }
      await delay(100);
    }
    throw new Error(`Axum did not serve admin: ${output}`);
  }
  t.after(async () => {
    if (!finished && page && !page.isClosed()) {
      await page.screenshot({ path: join(artifacts, 'composition-failure.png'), fullPage: true, timeout: 5000 }).catch(() => {});
      await page.locator('body').ariaSnapshot({ timeout: 5000 }).then(value => writeFile(join(artifacts, 'composition-failure.aria.txt'), value)).catch(() => {});
      t.diagnostic(`Composition failure captures: ${artifacts}`);
    }
    if (browser) await browser.close();
    await stop();
    await new Promise(accept => provider.close(accept));
    if (finished || process.env.ADT_BROWSER_ARTIFACTS) await rm(directory, { recursive: true, force: true });
    else t.diagnostic(`Retained synthetic staging: ${directory}`);
  });
  await start();
  async function api(path, method = 'GET', body) {
    const response = await fetch(`${origin}/api/v1${path}`, { method, headers: { Authorization: `Bearer ${token}`, 'Content-Type': 'application/json' }, body: body === undefined ? undefined : JSON.stringify(body), signal: AbortSignal.timeout(5000) });
    assert.ok(response.ok, `Synthetic setup ${method} ${path}: HTTP ${response.status}`);
    return response.json();
  }
  const profile = await api('/profiles', 'POST', { name: 'Mira composition — synthetic', description: 'Synthetic local integration fixture; never authentic owner writing.' });
  const other = await api('/profiles', 'POST', { name: 'Sol composition — synthetic', description: 'Profile separation control.' });
  const heldout = 'SYNTHETIC_COMPOSITION_HOLDOUT_DO_NOT_SEND. Ask what observation would actually resolve the uncertainty before calling the task finished.';
  await api(`/profiles/${profile.id}/evidence`, 'POST', { source_id: 'synthetic-composition-heldout', text: heldout, authorship: 'human_original', context: { channel: 'article', audience: 'team coordinators', occurred_at: null }, permissions: { consent_confirmed: true, allowed_uses: ['evaluation'], source_authority: 'Synthetic evaluation fixture only.' }, split: 'held_out', reviewed_spans: [{ start_byte: 0, end_byte: Buffer.byteLength(heldout), authorship: 'human_original' }], span_review_confirmed: true });
  const restrictedText = 'SYNTHETIC_LOCAL_ONLY_SOURCE. Record one owner and the observation that will resolve the handoff.';
  const restricted = await api(`/profiles/${profile.id}/evidence`, 'POST', { source_id: 'synthetic-composition-local-only', text: restrictedText, authorship: 'human_original', context: { channel: 'article', audience: 'team coordinators', occurred_at: null }, permissions: { consent_confirmed: true, allowed_uses: ['voice_analysis', 'generation'], source_authority: 'Synthetic fixture authorizes local packet preparation only; external generation and retention are not authorized.' }, split: 'training', reviewed_spans: [{ start_byte: 0, end_byte: Buffer.byteLength(restrictedText), authorship: 'human_original' }], span_review_confirmed: true });

  browser = await chromium.launch({ channel: process.env.ADT_BROWSER_CHANNEL || 'chrome', headless: true });
  page = await browser.newPage({ viewport: { width: 1440, height: 1100 }, reducedMotion: 'reduce', acceptDownloads: true });
  const errors = []; page.on('pageerror', error => errors.push(error.message));
  await page.goto(origin);
  async function connect() {
    await page.getByLabel('Access token').fill(token);
    await page.getByRole('button', { name: 'Open workspace' }).click();
    await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Mira composition/ }).click();
  }
  await connect();
  await page.getByRole('button', { name: 'Add evidence', exact: true }).click();
  const intake = page.getByRole('form', { name: 'Add evidence', exact: true });
  const original = 'A shared checklist makes responsibility visible. State the outcome before asking someone to accept it. Give each handoff one owner and record what was observed.';
  await intake.getByLabel('Source identifier', { exact: true }).fill('synthetic-composition-original');
  await intake.getByLabel('Source text', { exact: true }).fill(original);
  await intake.getByLabel('Authorship', { exact: true }).selectOption('human_original');
  await intake.getByLabel('Channel', { exact: true }).fill('article');
  await intake.getByLabel('Audience', { exact: true }).fill('team coordinators');
  await intake.getByText('Review original passages', { exact: false }).click();
  await intake.getByLabel('Source text', { exact: true }).evaluate(element => element.setSelectionRange(0, element.value.length));
  await intake.getByRole('button', { name: 'Add selected passage', exact: true }).click();
  await intake.getByLabel('I reviewed these passages and confirm the recorded authorship.', { exact: true }).check();
  for (const label of ['Voice analysis', 'Content generation', 'External generation', 'Remote retention']) {
    assert.equal(await intake.getByRole('checkbox', { name: label, exact: true }).isChecked(), false, `${label} is never auto-granted`);
    await intake.getByRole('checkbox', { name: label, exact: true }).check();
  }
  await intake.getByLabel('Authorization basis', { exact: true }).fill('Synthetic fixture consents to this local in-memory protocol responder only. No real author or external provider.');
  await intake.getByLabel('I confirm that collection and the selected uses are authorized for this profile.', { exact: true }).check();
  await intake.getByRole('button', { name: 'Save evidence', exact: true }).click();
  const workbench = page.getByRole('region', { name: 'Article workbench', exact: true });
  // The new source appears only after the corpus refresh remounts the workbench.
  await workbench.getByRole('checkbox', { name: /synthetic-composition-original/ }).waitFor({ state: 'visible' });
  await workbench.getByLabel('Article title').fill('A handoff with visible evidence');
  await workbench.getByLabel('Reader’s real-life problem').fill('Three people assume another person owns a handoff.');
  await workbench.getByLabel('Why the reader cares').fill('The next person cannot safely continue without knowing what was completed.');
  await workbench.getByLabel('Article audience').fill('team coordinators');
  await workbench.getByLabel('Article channel').fill('article');
  await workbench.getByLabel('What the reader should be able to do').fill('Record a bounded completion decision with the observed evidence.');
  await workbench.getByLabel('Mechanism to explain').fill('Named ownership and an observable completion condition create a checkable handoff.');
  await workbench.getByLabel('Usable result to deliver').fill('An editable handoff worksheet.');
  await workbench.getByRole('checkbox', { name: /synthetic-composition-original/ }).check();
  await workbench.getByRole('button', { name: 'Prepare writing packet', exact: true }).click();
  const composition = workbench.getByRole('region', { name: 'Generate with selected evidence', exact: true });
  const generate = composition.getByRole('button', { name: 'Generate once', exact: true });
  await generate.waitFor({ state: 'visible' });
  await composition.getByText('No composition destination is enabled for this profile and operator.', { exact: true }).waitFor();
  assert.equal(await generate.isDisabled(), true, 'source consent does not enable a host destination');
  assert.equal(await composition.getByText(providerEndpoint, { exact: true }).count(), 0);
  assert.equal(await composition.getByText('Review the exact generation request', { exact: true }).count(), 0);
  assert.equal(calls.length, 0, 'disabled composition makes no provider request');
  await page.screenshot({ path: join(artifacts, 'composition-disabled.png'), fullPage: true });
  const prepared = (await api(`/profiles/${profile.id}/articles`)).articles[0];
  const packet = await api(`/profiles/${profile.id}/articles/${prepared.id}`);
  const deniedPacket = await api(`/profiles/${profile.id}/articles`, 'POST', { expected_version: packet.metadata.profile_version, evidence_ids: [restricted.id], brief: { ...packet.brief, title: 'Local-only evidence cannot be sent' } });
  // Only this isolated fixture process is restarted to install its synthetic host grant.
  await stop();
  config.composition = { enabled: true, grants: [{ tenant_id: 'composition-browser', subject: 'synthetic-operator', profile_id: profile.id, endpoint: providerEndpoint, provider: 'synthetic-fixture', model: 'synthetic-model', credential_env: null, qualification_receipt: 'Synthetic local protocol fixture, no language model.', authorization_receipt: 'Synthetic data only, one bounded test flow.', retention_scope: 'In-memory synthetic fixture only.', max_completion_tokens: 4096, http: { mode: 'synthetic_loopback', timeout_ms: 10000, max_request_bytes: 1048576, max_response_bytes: 1048576 } }] };
  await start();
  await page.reload();
  await connect();
  await workbench.getByRole('button', { name: `Open article ${deniedPacket.metadata.id}`, exact: true }).click();
  await composition.getByText('Selected evidence needs explicit external_generation and remote_retention permission before composition.', { exact: true }).waitFor();
  assert.equal(await generate.isDisabled(), true, 'host grant does not grant missing source permissions');
  assert.equal(await composition.getByText(providerEndpoint, { exact: true }).count(), 0);
  assert.equal(await composition.getByText('Review the exact generation request', { exact: true }).count(), 0);
  assert.equal(calls.length, 0, 'permission-denied composition makes no provider request');
  await page.screenshot({ path: join(artifacts, 'composition-permission-denied.png'), fullPage: true });
  await workbench.getByRole('button', { name: `Open article ${prepared.id}`, exact: true }).click();
  await composition.getByText(providerEndpoint, { exact: true }).waitFor();
  await composition.getByText('Review the exact generation request', { exact: true }).click();
  assert.ok(!(await composition.innerText()).includes(heldout));
  await generate.focus();
  await page.keyboard.press('Tab');
  await page.keyboard.press('Shift+Tab');
  assert.equal(await generate.evaluate(element => document.activeElement === element), true, 'keyboard navigation returns to Generate once');
  assert.notEqual(await generate.evaluate(element => getComputedStyle(element).outlineStyle), 'none', 'keyboard focus visible');
  await page.keyboard.press('Enter');
  await workbench.getByRole('button', { name: 'View draft evaluation', exact: true }).waitFor();
  assert.equal(calls.length, 1);
  assert.equal(calls[0].path, '/v1/chat/completions');
  assert.equal(calls[0].body.tool_choice, 'none');
  assert.equal(calls[0].body.store, false);
  assert.equal(calls[0].body.n, 1);
  assert.equal(calls[0].body.stream, false);
  assert.ok(!JSON.stringify(calls[0].body).includes(heldout));
  assert.ok(!JSON.stringify(calls[0].body).includes(restrictedText), 'unselected local-only source is not transmitted');
  assert.equal(calls[0].body.tools, undefined);
  assert.equal(JSON.parse(calls[0].body.messages[1].content).excerpts.length, 1);
  assert.equal(await workbench.getByLabel('Operator-reported verification').inputValue(), 'not_run');
  await workbench.getByRole('button', { name: 'View draft evaluation', exact: true }).click();
  await workbench.getByText('Human voice: pending', { exact: true }).waitFor();
  assert.ok(!(await workbench.innerText()).includes(heldout));
  await page.screenshot({ path: join(artifacts, 'composition-desktop.png'), fullPage: true });
  await page.setViewportSize({ width: 320, height: 900 });
  await page.screenshot({ path: join(artifacts, 'composition-narrow.png'), fullPage: true });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'composition fits narrow viewport');
  const markdownDownload = page.waitForEvent('download');
  await workbench.getByRole('button', { name: 'Download Markdown', exact: true }).click();
  const markdown = await readFile(await (await markdownDownload).path(), 'utf8');
  assert.match(markdown, /A shared checklist makes responsibility visible/);
  assert.ok(!markdown.includes(heldout));
  const manifestDownload = page.waitForEvent('download');
  await workbench.getByRole('button', { name: 'Download provenance manifest', exact: true }).click();
  const manifest = JSON.parse(await readFile(await (await manifestDownload).path(), 'utf8'));
  assert.equal(manifest.provenance.authorship, 'ai_generated');
  assert.equal(manifest.provenance.model, 'synthetic-model');
  assert.equal(manifest.artifact_verification.status, 'not_run');
  assert.equal(manifest.human_voice_verdict, 'pending');
  assert.equal(manifest.composition_attempt.status, 'succeeded');

  // Withdraw generation from the same source, preserving its identity and held-out partition.
  const beforeSources = (await api(`/profiles/${profile.id}/evidence`)).evidence;
  const beforeSource = beforeSources.find(source => source.source_id === 'synthetic-composition-original');
  const beforeHeldout = beforeSources.find(source => source.source_id === 'synthetic-composition-heldout');
  const hostGrantBefore = await readFile(configPath, 'utf8');
  await page.getByRole('button', { name: 'Edit permissions for synthetic-composition-original', exact: true }).click();
  const permissionForm = page.getByRole('form', { name: 'Edit permissions', exact: true });
  const permissionConfirmation = permissionForm.getByRole('checkbox', { name: 'I confirm continued collection consent and this permission change for this profile.', exact: true });
  assert.equal(await permissionConfirmation.isChecked(), false, 'editing requires fresh confirmation');
  assert.equal(await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).isChecked(), true);
  await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).uncheck();
  await permissionForm.getByLabel('Authorization basis', { exact: true }).fill('Synthetic owner withdraws content generation; other recorded uses remain unchanged.');
  await permissionConfirmation.check();
  await page.screenshot({ path: join(artifacts, 'composition-permissions-narrow.png'), fullPage: true });
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'permission editor fits narrow viewport');
  await permissionForm.getByRole('button', { name: 'Save permissions', exact: true }).click();
  await workbench.getByRole('button', { name: `Open article ${manifest.metadata.id}`, exact: true }).waitFor();
  assert.equal(await workbench.getByRole('button', { name: `Open article ${manifest.metadata.id}`, exact: true }).isDisabled(), true, 'permission withdrawal invalidates the old packet');
  assert.equal(await workbench.locator('.article-packet').count(), 0);
  assert.equal(await workbench.locator('.article-draft').count(), 0);
  assert.equal(await workbench.getByRole('button', { name: 'Download Markdown', exact: true }).count(), 0, 'old export control is cleared');
  assert.equal(await workbench.getByRole('checkbox', { name: /synthetic-composition-original/ }).count(), 0, 'withdrawn generation source cannot enter a new packet');
  const withdrawnSnapshot = await api(`/profiles/${profile.id}/evidence`);
  const withdrawn = withdrawnSnapshot.evidence.find(source => source.id === beforeSource.id);
  assert.deepEqual(withdrawn.permissions.allowed_uses, beforeSource.permissions.allowed_uses.filter(use => use !== 'generation'));
  const { permissions: _beforePermissions, permission_history: _beforeHistory, profile_version: _beforeVersion, ...originalIdentity } = beforeSource;
  const { permissions: _withdrawnPermissions, permission_history: _withdrawnHistory, profile_version: _withdrawnVersion, ...withdrawnIdentity } = withdrawn;
  assert.deepEqual(withdrawnIdentity, originalIdentity, 'permission edit preserves source bytes, identity, authorship and reviews');
  assert.deepEqual(withdrawn.permission_history[0].previous, beforeSource.permissions);
  assert.deepEqual(withdrawn.permission_history[0].updated, withdrawn.permissions);
  assert.equal(withdrawn.permission_history[0].changed_by, 'synthetic-operator');
  const revokedExport = await fetch(`${origin}/api/v1/profiles/${profile.id}/articles/${manifest.metadata.id}/export`, { headers: { Authorization: `Bearer ${token}` }, signal: AbortSignal.timeout(5000) });
  assert.equal(revokedExport.status, 409, 'service refuses export from the invalidated article');
  assert.equal(calls.length, 1, 'permission editing never generates content');
  await page.setViewportSize({ width: 1440, height: 1100 });
  await page.getByText('Permission history for synthetic-composition-original', { exact: true }).click();
  await page.screenshot({ path: join(artifacts, 'composition-permissions-invalidated.png'), fullPage: true });

  await page.getByRole('button', { name: 'Edit permissions for synthetic-composition-original', exact: true }).click();
  assert.equal(await permissionConfirmation.isChecked(), false, 'restoring use requires another fresh confirmation');
  assert.equal(await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).isChecked(), false);
  // A separate operator action changes permissions after this editor captured its snapshot.
  const externalChange = await api(`/profiles/${profile.id}/evidence/${beforeSource.id}/permissions`, 'POST', { expected_version: withdrawnSnapshot.profile.version, permissions: { ...withdrawn.permissions, allowed_uses: withdrawn.permissions.allowed_uses.filter(use => use !== 'external_generation'), source_authority: 'Synthetic concurrent owner action also withdraws external generation.' } });
  await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).check();
  await permissionForm.getByLabel('Authorization basis', { exact: true }).fill('Stale synthetic editor attempts to restore generation without the later withdrawal.');
  await permissionConfirmation.check();
  const staleSave = page.waitForResponse(response => response.url() === `${origin}/api/v1/profiles/${profile.id}/evidence/${beforeSource.id}/permissions` && response.request().method() === 'POST');
  await permissionForm.getByRole('button', { name: 'Save permissions', exact: true }).click();
  assert.equal((await staleSave).status(), 409, 'stale permission editor is rejected');
  await page.getByText('The corpus changed while permissions were being edited.', { exact: false }).waitFor();
  assert.equal(await workbench.count(), 0, 'stale save keeps article workbench hidden until explicit refresh');
  assert.equal(await permissionForm.count(), 0, 'stale editor is discarded');
  const afterStale = (await api(`/profiles/${profile.id}/evidence`)).evidence.find(source => source.id === beforeSource.id);
  assert.deepEqual(afterStale, externalChange.evidence, 'stale submission does not overwrite the newer permissions or append history');
  assert.equal(calls.length, 1, 'stale permission handling never dispatches generation');
  await page.screenshot({ path: join(artifacts, 'composition-permissions-stale.png'), fullPage: true });
  await page.getByRole('button', { name: 'Refresh profile', exact: true }).click();
  await page.getByRole('button', { name: 'Edit permissions for synthetic-composition-original', exact: true }).click();
  assert.equal(await permissionConfirmation.isChecked(), false, 'refreshed editor requires fresh confirmation');
  assert.equal(await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).isChecked(), false);
  assert.equal(await permissionForm.getByRole('checkbox', { name: 'External generation', exact: true }).isChecked(), false, 'refreshed editor shows the concurrent withdrawal');
  assert.equal(await permissionForm.getByLabel('Authorization basis', { exact: true }).inputValue(), externalChange.evidence.permissions.source_authority);
  await permissionForm.getByRole('checkbox', { name: 'Content generation', exact: true }).check();
  await permissionForm.getByRole('checkbox', { name: 'External generation', exact: true }).check();
  await permissionForm.getByLabel('Authorization basis', { exact: true }).fill('Synthetic owner restores generation for this same local in-memory fixture destination only.');
  await permissionConfirmation.check();
  await permissionForm.getByRole('button', { name: 'Save permissions', exact: true }).click();
  await workbench.getByRole('checkbox', { name: /synthetic-composition-original/ }).waitFor({ state: 'visible' });
  const restoredSources = (await api(`/profiles/${profile.id}/evidence`)).evidence;
  const restored = restoredSources.find(source => source.id === beforeSource.id);
  assert.deepEqual([...restored.permissions.allowed_uses].sort(), [...beforeSource.permissions.allowed_uses].sort());
  assert.equal(restored.permission_history.length, 3);
  assert.deepEqual(restoredSources.find(source => source.id === beforeHeldout.id), beforeHeldout, 'held-out evidence is unchanged');
  assert.equal(await readFile(configPath, 'utf8'), hostGrantBefore, 'source permission edits do not change the host grant');
  assert.equal(await workbench.getByRole('button', { name: `Open article ${manifest.metadata.id}`, exact: true }).isDisabled(), true, 'restoring permissions does not resurrect the old draft');
  await workbench.getByLabel('Article title').fill('A fresh handoff after permission review');
  await workbench.getByLabel('Reader’s real-life problem').fill(packet.brief.reader_problem);
  await workbench.getByLabel('Why the reader cares').fill(packet.brief.reader_stakes);
  await workbench.getByLabel('Article audience').fill(packet.brief.audience);
  await workbench.getByLabel('Article channel').fill(packet.brief.channel);
  await workbench.getByLabel('What the reader should be able to do').fill(packet.brief.purpose);
  await workbench.getByLabel('Mechanism to explain').fill(packet.brief.mechanism);
  await workbench.getByLabel('Usable result to deliver').fill(packet.brief.desired_artifact);
  await workbench.getByRole('checkbox', { name: /synthetic-composition-original/ }).check();
  await workbench.getByRole('button', { name: 'Prepare writing packet', exact: true }).click();
  await composition.getByText(providerEndpoint, { exact: true }).waitFor();
  assert.equal(await generate.isDisabled(), false, 'restored source permissions permit composition with the unchanged host grant');
  const freshArticle = (await api(`/profiles/${profile.id}/articles`)).articles.find(article => article.status === 'prepared');
  assert.notEqual(freshArticle.id, manifest.metadata.id);
  assert.equal(calls.length, 1, 'fresh preparation does not dispatch generation');

  providerMode = 'tool_calls';
  await generate.click();
  await composition.getByText('uncertain', { exact: true }).waitFor();
  assert.equal(calls.length, 2);
  assert.equal(await generate.isDisabled(), true);
  assert.equal(await workbench.getByRole('textbox', { name: 'Opening: problem and stakes', exact: true }).isDisabled(), true);
  await composition.getByRole('button', { name: 'Check generation status', exact: true }).click();
  assert.equal(calls.length, 2, 'status refresh does not redispatch');
  await page.reload();
  await connect();
  await workbench.getByRole('button', { name: `Open article ${freshArticle.id}`, exact: true }).click();
  await composition.getByText('uncertain', { exact: true }).waitFor();
  assert.equal(await generate.isDisabled(), true, 'uncertain attempt survives browser reload');
  assert.equal(calls.length, 2);
  await page.screenshot({ path: join(artifacts, 'composition-uncertain.png'), fullPage: true });
  await page.getByRole('navigation', { name: 'Author profiles' }).getByRole('button', { name: /Sol composition/ }).click();
  await page.getByRole('heading', { name: other.name, exact: true }).waitFor();
  assert.equal(await page.locator('.article-composition').count(), 0);
  assert.equal(await page.locator('.article-packet').count(), 0);
  assert.deepEqual(await page.evaluate(() => ({ local: Object.keys(localStorage), session: Object.keys(sessionStorage) })), { local: [], session: [] });
  assert.deepEqual(errors, []);
  finished = true;
  t.diagnostic(`Real React/Axum composition flow with synthetic HTTP responder; no live model inference. Captures: ${artifacts}`);
});
