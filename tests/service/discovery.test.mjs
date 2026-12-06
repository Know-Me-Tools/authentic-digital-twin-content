import test from 'node:test';
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const helper = fileURLToPath(new URL('../../scripts/service-discovery/discover.mjs', import.meta.url));
const canary = 'PRIVATE_CREDENTIAL_CANARY_93817';
const scope = { tenant_id: 'synthetic-tenant', profile_id: 'synthetic-profile-a' };
const uar = (label = 'test.universal-agent-runtime', port = '1906') => ({ filename: `${label}.plist`, domain: 'user', label, program: `/synthetic/${canary}/universal-agent-runtime`, executable_exists: true, arguments: ['universal-agent-runtime', '--host', '127.0.0.1', '--port', port, '--token', canary], loaded: true, pid: 42, EnvironmentVariables: { SECRET: canary } });
const observation = (candidate = uar(), extra = {}) => ({ candidate_id: createHash('sha256').update(JSON.stringify([candidate.domain, candidate.label])).digest('hex'), endpoint: 'http://127.0.0.1:1906', observed_at: new Date().toISOString(), health: 'healthy', compatibility: 'compatible', authorized: true, scope, observed_version: '1.3.0', ...extra });

function invoke({ platform = 'darwin', services = [uar()], available = true, verified_observations = [], requestScope = scope, overrides = [], input, extraFixture = {} } = {}) {
  const directory = mkdtempSync(join(tmpdir(), 'adt-discovery-cli-'));
  try {
    const fixture = join(directory, 'inventory.json');
    writeFileSync(fixture, JSON.stringify({ inventory: { platform, services, available, warnings: [canary] }, verified_observations, scope: requestScope, ...extraFixture }));
    const result = spawnSync(process.execPath, [helper, '--fixture', fixture], { input: input ?? JSON.stringify({ overrides }), encoding: 'utf8', shell: false, timeout: 5000 });
    assert.ifError(result.error);
    assert.ok(!`${result.stdout}${result.stderr}`.includes(canary), 'neither metadata nor errors disclose environment, arguments or rejected input');
    return { ...result, report: result.status === 0 ? JSON.parse(result.stdout) : null };
  } finally { rmSync(directory, { recursive: true, force: true }); }
}
const resolution = (report, kind = 'uar') => report.resolutions.find(item => item.kind === kind);

test('AX06 compiled CLI: inventory is redacted and running is not readiness', () => {
  const { status, report } = invoke();
  assert.equal(status, 0);
  assert.equal(report.source, 'synthetic_fixture');
  assert.equal(report.candidates.length, 1);
  const candidate = report.candidates[0];
  assert.equal(candidate.executable_name, 'universal-agent-runtime');
  assert.equal(candidate.running, 'running');
  assert.equal(candidate.health, 'unknown');
  assert.equal(candidate.compatibility, 'unknown');
  assert.equal(candidate.authorization, 'not_granted');
  assert.equal(candidate.observed_version, null);
  assert.equal(resolution(report).status, 'requires_verification');
  assert.equal(resolution(report).candidate_id, null);
  assert.ok(!JSON.stringify(report).includes('/synthetic/'));
});

test('AX06 compiled CLI: explicit configuration wins; invalid configuration never falls back', () => {
  const { report } = invoke({ overrides: [{ kind: 'uar', endpoint: 'https://explicit.example.test/mcp' }], verified_observations: [observation()] });
  assert.equal(resolution(report).source, 'explicit');
  assert.equal(resolution(report).status, 'configured_unverified');
  assert.equal(resolution(report).endpoint_hint, 'https://explicit.example.test');
  for (const endpoint of [`http://user:${canary}@example.test`, `http://example.test?token=${canary}`, `http://example.test#${canary}`, 'file:///local']) {
    const invalid = invoke({ overrides: [{ kind: 'uar', endpoint }] }).report;
    assert.equal(resolution(invalid).status, 'invalid_override');
    assert.equal(resolution(invalid).candidate_id, null);
  }
  assert.equal(resolution(invoke({ overrides: [{ kind: 'uar', endpoint: 'http://127.0.0.1:1906' }, { kind: 'uar', endpoint: 'http://127.0.0.1:1907' }] }).report).status, 'invalid_override');
});

test('AX06 compiled CLI: unique verified instance requires fresh matching profile authorization', () => {
  const ready = invoke({ verified_observations: [observation()] }).report;
  assert.equal(resolution(ready).status, 'proposed_reuse');
  assert.equal(resolution(ready).candidate_id, ready.candidates[0].id);
  assert.equal(ready.candidates[0].observed_version, '1.3.0');
  for (const extra of [
    { authorized: false }, { health: 'unhealthy' }, { compatibility: 'incompatible' },
    { observed_at: new Date(Date.now() - 360000).toISOString() },
    { observed_at: new Date(Date.now() + 60000).toISOString() },
    { endpoint: 'http://127.0.0.1:1907' },
    { scope: { ...scope, profile_id: 'synthetic-profile-b' } },
    { scope: { ...scope, tenant_id: 'other-tenant' } },
  ]) assert.equal(resolution(invoke({ verified_observations: [observation(uar(), extra)] }).report).status, 'requires_verification');
  assert.equal(resolution(invoke({ verified_observations: [observation()], requestScope: null }).report).status, 'requires_verification');
  assert.equal(resolution(invoke({ services: [{ ...uar(), loaded: false }], verified_observations: [observation()] }).report).status, 'requires_verification');
});

test('AX06 compiled CLI: ambiguity and port conflict block automatic reuse', () => {
  const ambiguous = invoke({ services: [uar(), uar('test.second.uar', '1907')], verified_observations: [observation()] }).report;
  assert.equal(resolution(ambiguous).status, 'ambiguous');
  assert.equal(resolution(ambiguous).candidate_id, null);
  const conflict = invoke({ services: [uar(), { ...uar('test.surrealdb'), program: '/synthetic/surreal' }], verified_observations: [observation()] }).report;
  assert.equal(resolution(conflict).status, 'port_conflict');
  assert.equal(resolution(conflict).candidate_id, null);
});

test('AX06 compiled CLI: missing, incomplete and unsupported inventories remain manual', () => {
  for (const platform of ['win32', 'linux']) {
    const { report } = invoke({ platform });
    assert.equal(report.status, 'unsupported_platform');
    assert.equal(report.candidates.length, 0);
    assert.equal(resolution(report).status, 'not_found');
  }
  const incomplete = invoke({ available: false, services: [{ ...uar(), loaded: undefined, pid: undefined }] }).report;
  assert.equal(incomplete.status, 'inspection_unavailable');
  assert.equal(incomplete.candidates[0].running, 'unknown');
  const portOnly = invoke({ services: [{ ...uar(), arguments: ['uar', '--port=1906', '--secret', canary] }] }).report;
  assert.equal(portOnly.candidates[0].endpoint_hint, null);
  assert.equal(portOnly.candidates[0].listen_hint, 'port 1906; host unverified');
  const equalsBind = invoke({ services: [{ ...uar(), arguments: ['uar', '--bind=127.0.0.1:28000'] }] }).report;
  assert.equal(equalsBind.candidates[0].endpoint_hint, 'http://127.0.0.1:28000');
  const ignored = invoke({ services: [{ ...uar(), filename: 'test.uar.plist.backup' }, { ...uar(), label: canary }] }).report;
  assert.equal(ignored.candidates.length, 0);
});

test('AX06 compiled CLI: malformed and oversized input fail without disclosure', () => {
  for (const input of [`{"overrides":"${canary}"}`, JSON.stringify({ verified_observations: [canary] }), `${canary}{`, JSON.stringify({ overrides: [], excess: canary.repeat(1000) })]) {
    const result = invoke({ input });
    assert.equal(result.status, 2);
    assert.equal(result.stdout, '');
    assert.match(result.stderr, /could not read bounded inventory input/);
  }
});
