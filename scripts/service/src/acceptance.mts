import { spawnSync } from 'node:child_process';
import { mkdirSync, readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

type Gate = { name: string; command: string; args: string[] };
type Result = { name: string; started_at: string; exit_code: number | null; error: string | null; log: string };
const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..');
const npmCli = process.env.npm_execpath;
if (!npmCli) throw new Error('Run through npm --prefix apps/admin run verify:service so npm supplies its portable Node CLI path.');
const stamp = new Date().toISOString().replaceAll(':', '-');
const waypoint = JSON.parse(readFileSync(join(root, '.kbd-orchestrator/current-waypoint.json'), 'utf8')) as { activePhaseId?: string };
const phase = waypoint.activePhaseId;
if (!phase || !/^[a-z0-9][a-z0-9-]*$/.test(phase)) throw new Error('A valid canonical active phase is required for verification receipts.');
const receiptDir = join(root, '.kbd-orchestrator/phases', phase, 'verification', stamp);
mkdirSync(receiptDir, { recursive: true });
const node = process.execPath;
const gates: Gate[] = [
  { name: 'discovery-build', command: node, args: ['scripts/service-discovery/build.mjs', '--check'] },
  { name: 'admin-build', command: node, args: [npmCli, '--prefix', 'apps/admin', 'run', 'build'] },
  { name: 'cargo-integration', command: 'cargo', args: ['test', '--workspace'] },
  { name: 'cargo-format', command: 'cargo', args: ['fmt', '--all', '--', '--check'] },
  { name: 'cargo-clippy', command: 'cargo', args: ['clippy', '--workspace', '--all-targets', '--', '-D', 'warnings'] },
  { name: 'browser-integration', command: node, args: ['--test', ...readdirSync(join(root, 'tests/service')).filter(name => name.endsWith('.test.mjs')).sort().map(name => join('tests/service', name))] },
  { name: 'portable-build', command: node, args: ['scripts/portability/build.mjs', '--check'] },
  { name: 'team-compile', command: node, args: ['scripts/team-bundle/compile.mjs', '--check'] },
  { name: 'team-bundle', command: node, args: ['scripts/team-bundle/build.mjs', '--check'] },
  { name: 'portable-integration', command: node, args: ['--test', 'tests/portability/hooks.test.mjs', 'tests/portability/line-endings.test.mjs', 'tests/team-bundle/installer.test.mjs'] },
  { name: 'diff-whitespace', command: 'git', args: ['diff', '--check'] },
];
const results: Result[] = [];
for (const gate of gates) {
  if (gate.name === 'browser-integration') process.env.ADT_BROWSER_ARTIFACTS = join(receiptDir, 'browser');
  if (gate.name === 'browser-integration' && !process.env.ADT_SERVER_BINARY) {
    // Cargo may use a configured build cache outside the checkout. Discover it;
    // do not assume target/debug or override the operator's target directory.
    const metadata = spawnSync('cargo', ['metadata', '--no-deps', '--format-version', '1'], { cwd: root, shell: false, encoding: 'utf8' });
    if (metadata.error || metadata.status !== 0) throw new Error('Could not resolve the built server through Cargo metadata.');
    const target = (JSON.parse(metadata.stdout) as { target_directory: string }).target_directory;
    process.env.ADT_SERVER_BINARY = join(target, 'debug', process.platform === 'win32' ? 'adt-server.exe' : 'adt-server');
  }
  console.log(`START ${gate.name}`);
  const startedAt = new Date().toISOString();
  const result = spawnSync(gate.command, gate.args, { cwd: root, shell: false, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  const log = `${gate.name}.log`;
  writeFileSync(join(receiptDir, log), `${result.stdout ?? ''}${result.stderr ?? ''}`);
  results.push({ name: gate.name, started_at: startedAt, exit_code: result.status, error: result.error?.message ?? null, log });
  const passed = result.status === 0 && !result.error;
  writeFileSync(join(receiptDir, 'receipt.json'), `${JSON.stringify({ schema_version: 1, root, platform: process.platform, gates, results, complete: results.length === gates.length && passed, remote_tests: 'NOT RUN', windows_execution: process.platform === 'win32' ? 'See results' : 'NOT RUN' }, null, 2)}\n`);
  console.log(`${passed ? 'PASS' : 'FAIL'} ${gate.name}; log: ${join(receiptDir, log)}`);
  if (!passed) { process.exitCode = 1; break; }
}
console.log(`Receipt: ${join(receiptDir, 'receipt.json')}`);
