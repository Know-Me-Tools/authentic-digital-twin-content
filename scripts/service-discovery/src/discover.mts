import { createHash } from 'node:crypto';
import { lstatSync, readdirSync, readFileSync, readSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, join, resolve } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

export const serviceKinds = ['uar', 'surreal_memory', 'surrealdb', 'liter_llm', 'edgequake'] as const;
export type ServiceKind = typeof serviceKinds[number];
type Running = 'running' | 'stopped' | 'unknown';
type Health = 'unknown' | 'healthy' | 'unhealthy';
type Compatibility = 'unknown' | 'compatible' | 'incompatible';
type Authorization = 'not_granted' | 'granted_for_scope';
export interface Candidate {
  id: string; kind: ServiceKind; label: string; domain: string; executable_name: string;
  endpoint_hint: string | null; listen_hint: string | null; found: true;
  running: Running; pid: number | null; health: Health; compatibility: Compatibility;
  authorization: Authorization; observed_version: string | null; reasons: string[];
}
export interface Override { kind: ServiceKind; endpoint: string }
export interface VerificationScope { tenant_id: string; profile_id: string }
export interface VerifiedObservation {
  candidate_id: string; endpoint: string; observed_at: string; health: Health;
  compatibility: Compatibility; authorized: boolean; scope: VerificationScope; observed_version?: string;
}
export interface Resolution {
  kind: ServiceKind; source: 'explicit' | 'discovery' | 'none';
  status: 'configured_unverified' | 'proposed_reuse' | 'requires_verification' | 'ambiguous' | 'not_found' | 'invalid_override' | 'port_conflict';
  candidate_id: string | null; endpoint_hint: string | null; reason: string;
}
export interface DiscoveryReport {
  schema_version: 1; platform: string; observed_at: string;
  source: 'native_inventory' | 'synthetic_fixture';
  status: 'inspected' | 'unsupported_platform' | 'inspection_unavailable';
  candidates: Candidate[]; resolutions: Resolution[]; warnings: string[];
}
export interface RawService {
  filename?: unknown; domain?: unknown; label?: unknown; program?: unknown; arguments?: unknown;
  executable_exists?: unknown; loaded?: unknown; pid?: unknown;
}
export interface Inventory {
  platform: string; services: RawService[]; available: boolean; warnings?: string[];
}
const MAX_SERVICES = 32;
const MAX_BYTES = 256 * 1024;
const kinds = new Set<string>(serviceKinds);
const safeName = (value: unknown, maximum = 160): value is string => typeof value === 'string' && value.length <= maximum && /^[A-Za-z0-9][A-Za-z0-9_.-]*$/.test(value);

function classify(value: string): ServiceKind | null {
  if (/universal[._-]?agent[._-]?runtime|(?:^|[._-])uar(?:[._-]|$)/i.test(value)) return 'uar';
  if (/surreal[._-]?memory/i.test(value)) return 'surreal_memory';
  if (/surrealdb/i.test(value)) return 'surrealdb';
  if (/liter[._-]?llm/i.test(value)) return 'liter_llm';
  if (/edge[._-]?quake/i.test(value)) return 'edgequake';
  return null;
}

export function candidateId(domain: string, label: string): string {
  return createHash('sha256').update(JSON.stringify([domain, label])).digest('hex');
}

/** Endpoint hints never carry credentials, query strings, fragments or arbitrary paths. */
export function endpointHint(value: unknown): string | null {
  if (typeof value !== 'string' || value.length > 2048 || value.trim() !== value || /[\u0000-\u0020\u007f]/.test(value)) return null;
  try {
    const url = new URL(value);
    if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password || url.search || url.hash || !url.hostname) return null;
    return url.origin;
  } catch { return null; }
}

function listenArguments(args: unknown): { endpoint: string | null; listen: string | null } {
  if (!Array.isArray(args) || args.length > 128) return { endpoint: null, listen: null };
  const flags = new Map<string, string>();
  for (let i = 0; i < args.length; i++) {
    const token: unknown = args[i];
    if (typeof token !== 'string') continue;
    const [name, ...parts] = token.split('=');
    if (!['--host', '--port', '--bind', '--listen'].includes(name)) continue;
    const value: unknown = parts.length ? parts.join('=') : args[i + 1];
    if (typeof value === 'string' && value.length <= 100) flags.set(name, value);
  }
  const bind = flags.get('--bind') ?? flags.get('--listen');
  if (bind && /^(?:127\.0\.0\.1|localhost|\[::1\]):[0-9]{1,5}$/.test(bind)) {
    const endpoint = endpointHint(`http://${bind}`);
    if (endpoint) return { endpoint, listen: bind };
  }
  const port = flags.get('--port');
  if (port && /^[0-9]{1,5}$/.test(port) && Number(port) > 0 && Number(port) <= 65535) {
    const host = flags.get('--host');
    if (host && /^(?:127\.0\.0\.1|localhost|\[::1\])$/.test(host)) return { endpoint: endpointHint(`http://${host}:${port}`), listen: `${host}:${port}` };
    return { endpoint: null, listen: `port ${Number(port)}; host unverified` };
  }
  return { endpoint: null, listen: null };
}

export function sanitizeCandidate(raw: RawService): Candidate | null {
  if (!safeName(raw.filename) || !raw.filename.endsWith('.plist') || !safeName(raw.label)) return null;
  const kind = classify(raw.filename);
  if (!kind || classify(raw.label) !== kind || !['user', 'system_agent', 'system_daemon'].includes(String(raw.domain))) return null;
  const args = Array.isArray(raw.arguments) ? raw.arguments : [];
  const executable = typeof raw.program === 'string' ? raw.program : typeof args[0] === 'string' ? args[0] : '';
  const name = basename(executable);
  const listen = listenArguments(args);
  const pid = Number.isSafeInteger(raw.pid) && Number(raw.pid) > 0 ? Number(raw.pid) : null;
  const running: Running = raw.loaded === false ? 'stopped' : raw.loaded === true ? (pid === null ? 'stopped' : 'running') : 'unknown';
  const reasons = ['Inventory is not a health, compatibility or authorization check.'];
  if (raw.executable_exists !== true) reasons.push('Executable availability is unverified.');
  if (!listen.endpoint) reasons.push('Set an explicit nonsecret endpoint; no endpoint was inferred from environment or config files.');
  return { id: candidateId(String(raw.domain), raw.label), kind, label: raw.label, domain: String(raw.domain), executable_name: safeName(name, 128) ? name : 'unknown', endpoint_hint: listen.endpoint, listen_hint: listen.listen, found: true, running, pid, health: 'unknown', compatibility: 'unknown', authorization: 'not_granted', observed_version: null, reasons };
}

function applyVerifiedObservations(candidates: Candidate[], observations: VerifiedObservation[], now: number, scope?: VerificationScope): Candidate[] {
  return candidates.map(candidate => {
    const matching = observations.filter(item => item.candidate_id === candidate.id);
    if (matching.length !== 1) return candidate;
    const observation = matching[0];
    const age = now - Date.parse(observation.observed_at);
    const endpoint = endpointHint(observation.endpoint);
    if (!Number.isFinite(age) || age < 0 || age > 5 * 60 * 1000 || !endpoint || (candidate.endpoint_hint && candidate.endpoint_hint !== endpoint)) {
      return { ...candidate, reasons: [...candidate.reasons, 'Verification is stale or does not match this endpoint.'] };
    }
    const authorized = observation.authorized === true && !!scope?.tenant_id && !!scope.profile_id && observation.scope?.tenant_id === scope.tenant_id && observation.scope?.profile_id === scope.profile_id;
    return { ...candidate, endpoint_hint: endpoint, health: ['healthy', 'unhealthy'].includes(observation.health) ? observation.health : 'unknown', compatibility: ['compatible', 'incompatible'].includes(observation.compatibility) ? observation.compatibility : 'unknown', authorization: authorized ? 'granted_for_scope' : 'not_granted', observed_version: typeof observation.observed_version === 'string' && /^[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?$/.test(observation.observed_version) ? observation.observed_version : null };
  });
}

/** Only host-verified observations may be supplied; inventory itself never creates them. */
export function resolveCandidates(candidates: Candidate[], overrides: Override[] = []): Resolution[] {
  return serviceKinds.map(kind => {
    const explicit = overrides.filter(item => item?.kind === kind);
    if (explicit.length) {
      const hint = explicit.length === 1 ? endpointHint(explicit[0].endpoint) : null;
      return { kind, source: 'explicit', status: hint ? 'configured_unverified' : 'invalid_override', candidate_id: null, endpoint_hint: hint, reason: hint ? 'Explicit configuration wins. Verify identity, capability and profile authorization before use.' : 'The explicit override is invalid or repeated. Correct it; discovery will not silently replace it.' };
    }
    const matching = candidates.filter(candidate => candidate.kind === kind);
    if (!matching.length) return { kind, source: 'none', status: 'not_found', candidate_id: null, endpoint_hint: null, reason: 'No active launch-agent candidate found. Configure an existing endpoint manually.' };
    if (matching.length !== 1) return { kind, source: 'discovery', status: 'ambiguous', candidate_id: null, endpoint_hint: null, reason: 'Multiple existing candidates found. Choose an explicit endpoint and verified profile binding.' };
    const candidate = matching[0];
    if (candidate.endpoint_hint && candidates.some(other => other.id !== candidate.id && other.endpoint_hint === candidate.endpoint_hint)) return { kind, source: 'discovery', status: 'port_conflict', candidate_id: null, endpoint_hint: candidate.endpoint_hint, reason: 'Different installed candidates declare this endpoint. Verify the listening service identity before selection.' };
    const ready = candidate.running === 'running' && candidate.health === 'healthy' && candidate.compatibility === 'compatible' && candidate.authorization === 'granted_for_scope' && candidate.endpoint_hint !== null;
    return { kind, source: 'discovery', status: ready ? 'proposed_reuse' : 'requires_verification', candidate_id: ready ? candidate.id : null, endpoint_hint: candidate.endpoint_hint, reason: ready ? 'One existing instance has current verification and scope authorization. Reuse through its existing profile binding; no service is created or changed.' : 'Existing candidate found. Verify running service identity, health, required version/capabilities and profile authorization before reuse.' };
  });
}

export function buildReport(inventory: Inventory, overrides: Override[] = [], observations: VerifiedObservation[] = [], now = new Date(), source: DiscoveryReport['source'] = 'native_inventory', scope?: VerificationScope): DiscoveryReport {
  const supported = inventory.platform === 'darwin';
  const sanitized = supported ? inventory.services.slice(0, MAX_SERVICES).map(sanitizeCandidate).filter((candidate): candidate is Candidate => candidate !== null) : [];
  const candidates = applyVerifiedObservations(sanitized, observations, now.getTime(), scope);
  return { schema_version: 1, platform: ['darwin', 'linux', 'win32'].includes(inventory.platform) ? inventory.platform : 'other', observed_at: now.toISOString(), source, status: !supported ? 'unsupported_platform' : inventory.available ? 'inspected' : 'inspection_unavailable', candidates, resolutions: resolveCandidates(candidates, overrides), warnings: [...(!supported ? ['Launch-agent discovery is available on macOS. Use explicit configuration on this platform.'] : []), ...(!inventory.available && supported ? ['Native inspection is unavailable or incomplete. Missing running state remains unknown.'] : []), ...(inventory.warnings ?? []).filter(warning => ['Some relevant plist metadata could not be read.', 'The bounded discovery limit was reached.'].includes(warning))] };
}

/** This adapter calls native read-only utilities only; no service or wrapper is executed. */
export function readNativeInventory(): Inventory {
  if (process.platform !== 'darwin') return { platform: process.platform, services: [], available: true };
  const deadline = Date.now() + 8000;
  const command = (executable: string, args: string[]) => {
    if (Date.now() >= deadline) return null;
    const result = spawnSync(executable, args, { encoding: 'utf8', shell: false, timeout: Math.min(750, deadline - Date.now()), maxBuffer: MAX_BYTES, stdio: ['ignore', 'pipe', 'pipe'] });
    return result.status === 0 && !result.error ? result.stdout : null;
  };
  const state = command('/bin/launchctl', ['list']);
  const running = new Map<string, { pid: number | null }>();
  if (state !== null) for (const line of state.split('\n')) {
    const match = line.match(/^(\d+|-)\s+-?\d+\s+([A-Za-z0-9_.-]+)$/);
    if (match && classify(match[2])) running.set(match[2], { pid: match[1] === '-' ? null : Number(match[1]) });
  }
  const directories = [{ path: join(homedir(), 'Library', 'LaunchAgents'), domain: 'user' }, { path: '/Library/LaunchAgents', domain: 'system_agent' }, { path: '/Library/LaunchDaemons', domain: 'system_daemon' }];
  const services: RawService[] = [];
  const warnings = new Set<string>();
  let available = state !== null;
  for (const directory of directories) {
    let names: string[];
    try { names = readdirSync(directory.path); } catch { continue; }
    for (const filename of names.filter(name => safeName(name) && name.endsWith('.plist') && classify(name)).sort()) {
      if (services.length >= MAX_SERVICES || Date.now() >= deadline) { warnings.add('The bounded discovery limit was reached.'); available = false; break; }
      const file = join(directory.path, filename);
      try { const stat = lstatSync(file); if (!stat.isFile() || stat.isSymbolicLink() || stat.size > MAX_BYTES) throw Error('unreadable'); } catch { available = false; warnings.add('Some relevant plist metadata could not be read.'); continue; }
      const extract = (key: string, format = 'raw') => command('/usr/bin/plutil', ['-extract', key, format, '-o', '-', file])?.trim();
      const label = extract('Label');
      const program = extract('Program');
      if (!label) { available = false; warnings.add('Some relevant plist metadata could not be read.'); continue; }
      // Arguments can contain credentials. Read only argv[0], never the full array or environment.
      const executable = program || extract('ProgramArguments.0') || '';
      let exists = false;
      try { exists = !!executable && statSync(executable).isFile(); } catch { /* Missing executable remains unavailable metadata. */ }
      const entry = running.get(label);
      // launchctl list reflects this caller's domain. System-domain running state is not inferred.
      const knownState = state !== null && directory.domain === 'user';
      services.push({ filename, domain: directory.domain, label, program: executable, executable_exists: exists, loaded: knownState ? !!entry : undefined, pid: knownState ? entry?.pid : undefined });
    }
  }
  return { platform: process.platform, services, available, warnings: [...warnings] };
}

function readBoundedInput(fd: number): string {
  const chunks: Buffer[] = [];
  let total = 0;
  for (;;) {
    const chunk = Buffer.alloc(4096);
    const size = readSync(fd, chunk, 0, chunk.length, null);
    if (!size) return Buffer.concat(chunks).toString('utf8');
    total += size;
    if (total > 16384) throw Error('input too large');
    chunks.push(chunk.subarray(0, size));
  }
}

export function main(args = process.argv.slice(2)): void {
  try {
    let inventory: Inventory;
    let observations: VerifiedObservation[] = [];
    let scope: VerificationScope | undefined;
    let source: DiscoveryReport['source'] = 'native_inventory';
    if (args.length === 2 && args[0] === '--fixture') {
      const stat = lstatSync(args[1]);
      if (!stat.isFile() || stat.isSymbolicLink() || stat.size > MAX_BYTES) throw Error('invalid fixture');
      const fixture = JSON.parse(readFileSync(args[1], 'utf8')) as { inventory: Inventory; verified_observations?: VerifiedObservation[]; scope?: VerificationScope };
      inventory = fixture.inventory;
      observations = fixture.verified_observations ?? [];
      scope = fixture.scope;
      if (!inventory || !Array.isArray(inventory.services) || !Array.isArray(observations)) throw Error('invalid fixture');
      source = 'synthetic_fixture';
    } else if (!args.length) inventory = readNativeInventory();
    else throw Error('unsupported arguments');
    const input = process.stdin.isTTY ? '' : readBoundedInput(0);
    const options = input.trim() ? JSON.parse(input) as { overrides?: Override[] } : {};
    if (Object.keys(options).some(key => key !== 'overrides') || (options.overrides !== undefined && (!Array.isArray(options.overrides) || options.overrides.length > 20 || options.overrides.some(item => !item || !kinds.has(item.kind))))) throw Error('invalid options');
    process.stdout.write(JSON.stringify(buildReport(inventory, options.overrides ?? [], observations, new Date(), source, scope)) + '\n');
  } catch {
    // Never echo rejected input, file paths, plist values or subprocess diagnostics.
    process.stderr.write('Service discovery could not read bounded inventory input. Use explicit configuration or correct the local helper setup.\n');
    process.exitCode = 2;
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main();
