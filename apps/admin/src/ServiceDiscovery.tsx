import { useEffect, useRef, useState } from 'react';
import { ApiError, dateLabel, readable } from './api.mts';
import type { Api, ServiceCandidate, ServiceInventory } from './api.mts';

const names: Record<string, string> = { uar: 'UAR', surreal_memory: 'Surreal memory', surrealdb: 'SurrealDB', liter_llm: 'liter-llm', edgequake: 'EdgeQuake' };

export function ServiceDiscovery({ api }: { api: Api }) {
  const [report, setReport] = useState<ServiceInventory | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const active = useRef<AbortController | null>(null);
  useEffect(() => () => active.current?.abort(), [api]);
  async function inspect() {
    active.current?.abort();
    const controller = new AbortController();
    active.current = controller;
    setBusy(true); setError(''); setReport(null);
    try {
      const result = await api.serviceDiscovery(controller.signal);
      if (!controller.signal.aborted) setReport(result);
    } catch (cause) {
      if (!controller.signal.aborted) setError(cause instanceof ApiError && cause.status === 403
        ? 'This account does not have host discovery permission. Ask an operator to configure an existing service endpoint.'
        : cause instanceof ApiError && cause.status === 401
          ? cause.message
          : 'Installed services could not be inspected. Ask an operator to check the discovery helper or configure an existing endpoint manually.');
    } finally { if (!controller.signal.aborted) setBusy(false); }
  }
  return <section className="service-discovery" aria-labelledby="service-discovery-title">
    <div className="section-heading"><div><h2 id="service-discovery-title">Existing services</h2><p className="muted">Inspect this server’s installed launch agents to reuse an existing instance.</p></div><button className="secondary" type="button" disabled={busy} onClick={inspect}>{busy ? 'Inspecting services…' : report ? 'Refresh service inventory' : 'Inspect installed services'}</button></div>
    <p className="field-help">Inspection reads local service metadata. It does not start, restart or configure services, contact their endpoints, or send evidence. Explicit configuration takes priority.</p>
    {busy && <p className="loading-message" role="status">Reading the server’s service inventory…</p>}
    {error && <p className="error" role="alert">{error}</p>}
    {report && <>
      <p className="discovery-summary" role="status">{report.status === 'unsupported_platform' ? 'Automatic launch-agent discovery is unavailable on this platform. Configure existing endpoints manually.' : report.status === 'inspection_unavailable' ? 'Inspection is incomplete. Unavailable state remains unknown.' : `${report.candidates.length} installed service candidates found.`} <span className="field-help">Observed {dateLabel(report.observed_at)} · {report.platform}</span></p>
      {report.source === 'synthetic_fixture' && <p className="notice">Synthetic acceptance inventory. These entries do not describe installed services.</p>}
      {report.warnings.map(warning => <p className="field-help" key={warning}>{warning}</p>)}
      <div className="capability-grid">{report.resolutions.map(resolution => <article className="capability discovery-service" key={resolution.kind} aria-label={`${names[resolution.kind] || readable(resolution.kind)} discovery`}>
        <div className="section-heading"><h3>{names[resolution.kind] || readable(resolution.kind)}</h3><span className="status">{resolution.status === 'proposed_reuse' ? 'Verified reuse proposal' : readable(resolution.status)}</span></div>
        <p>{resolution.reason}</p>
        {resolution.endpoint_hint && <p className="discovery-endpoint">Endpoint origin: <code>{resolution.endpoint_hint}</code></p>}
        {report.candidates.filter(candidate => candidate.kind === resolution.kind).map(candidate => <Candidate key={candidate.id} candidate={candidate} />)}
      </article>)}</div>
      <p className="field-help">A loaded process can still be unhealthy, incompatible or unauthorized for a profile. An operator must verify the service and bind each profile before any remote work. This inventory never activates a connection.</p>
    </>}
  </section>;
}

function Candidate({ candidate }: { candidate: ServiceCandidate }) {
  return <details className="discovery-candidate"><summary>{candidate.label}</summary><dl>
    <dt>Found</dt><dd>{candidate.found ? 'Yes' : 'No'}</dd>
    <dt>Running</dt><dd>{readable(candidate.running)}{candidate.pid ? ` · PID ${candidate.pid}` : ''}</dd>
    <dt>Health</dt><dd>{readable(candidate.health)}</dd>
    <dt>Compatibility</dt><dd>{readable(candidate.compatibility)}</dd>
    <dt>Authorization</dt><dd>{readable(candidate.authorization)}</dd>
    <dt>Version</dt><dd>{candidate.observed_version || 'Unknown'}</dd>
    <dt>Executable</dt><dd>{candidate.executable_name}</dd>
    <dt>Endpoint</dt><dd>{candidate.endpoint_hint || candidate.listen_hint || 'Unverified; configure manually'}</dd>
  </dl>{candidate.reasons.map(reason => <p className="field-help" key={reason}>{reason}</p>)}</details>;
}
