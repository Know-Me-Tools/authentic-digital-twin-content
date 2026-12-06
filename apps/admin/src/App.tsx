import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { ApiError, createApi, dateLabel, readable } from './api.mts';
import type { Api, Capabilities, Evidence, EvidenceInput, EvidencePermissions, Job, JobEvent, Profile } from './api.mts';
import { EvidenceForm } from './EvidenceForm';
import { EvidencePermissionsForm } from './EvidencePermissionsForm';
import { ServiceDiscovery } from './ServiceDiscovery';
import { ArticleWorkbench } from './ArticleWorkbench';

const activeStatuses = new Set(['queued', 'running']);
const errorMessage = (error: unknown) => error instanceof Error ? error.message : 'The request failed. Try again.';

function Mark() { return <span className="brand-mark" aria-hidden="true"><i /><i /></span>; }

export function App() {
  const [token, setToken] = useState('');
  return token ? <Workspace key={token} token={token} onSignOut={() => setToken('')} /> : <Connect onConnect={setToken} />;
}

function Connect({ onConnect }: { onConnect: (token: string) => void }) {
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const token = String(new FormData(event.currentTarget).get('token') || '').trim();
    setBusy(true); setError('');
    try { await createApi(token).profiles(); onConnect(token); }
    catch (cause) { setError(errorMessage(cause)); }
    finally { setBusy(false); }
  }
  return <main className="connect-page">
    <div className="connect-brand"><Mark /><span>Authentic<br /><strong>Digital Twin</strong></span></div>
    <section className="connect-panel" aria-labelledby="connect-title">
      <p className="eyebrow">Administration</p><h1 id="connect-title">Evidence behind<br />every voice.</h1>
      <p className="connect-intro">Manage author profiles, inspect source provenance, and follow each rebuild from a single workspace.</p>
      <form onSubmit={submit}>
        <label>Access token<input name="token" aria-label="Access token" type="password" autoComplete="off" autoCapitalize="none" spellCheck={false} required autoFocus disabled={busy} aria-describedby="token-help" /></label>
        <p id="token-help" className="field-help">Your token stays in this tab’s memory. It is cleared when you sign out or reload.</p>
        {error && <p role="alert" className="error">{error}</p>}
        <button className="primary" disabled={busy} type="submit">{busy ? 'Connecting…' : 'Open workspace'}<span aria-hidden="true">→</span></button>
      </form>
    </section>
    <p className="connect-footer">Separate profiles. Explicit permissions. Traceable sources.</p>
  </main>;
}

function Workspace({ token, onSignOut }: { token: string; onSignOut: () => void }) {
  const api = useMemo(() => createApi(token), [token]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [selected, setSelected] = useState('');
  const [capabilities, setCapabilities] = useState<Capabilities | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState('');
  const [creating, setCreating] = useState(false);
  const [busy, setBusy] = useState(false);
  const [reload, setReload] = useState(0);
  const [notice, setNotice] = useState('');
  useEffect(() => {
    const controller = new AbortController();
    setLoading(true); setError('');
    Promise.all([api.profiles(controller.signal), api.capabilities(controller.signal)]).then(([result, caps]) => {
      if (controller.signal.aborted) return;
      setProfiles(result.profiles); setCapabilities(caps);
      setSelected(current => result.profiles.some(profile => profile.id === current) ? current : result.profiles[0]?.id || '');
    }).catch(cause => { if (!controller.signal.aborted) setError(errorMessage(cause)); }).finally(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, [api, reload]);
  async function createProfile(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); setBusy(true); setError('');
    const form = new FormData(event.currentTarget);
    try {
      const profile = await api.createProfile(String(form.get('name')), String(form.get('description') || ''));
      setProfiles(current => [...current, profile]); setSelected(profile.id); setCreating(false); setNotice('Profile created. Add its authorized evidence to begin.');
    } catch (cause) { setError(errorMessage(cause)); } finally { setBusy(false); }
  }
  const profile = profiles.find(item => item.id === selected);
  const updateProfile = useCallback((updated: Profile) => setProfiles(current => current.map(item => item.id === updated.id ? updated : item)), []);
  return <div className="workspace">
    <a className="skip-link" href="#main">Skip to workspace</a>
    <header className="topbar"><div className="brand"><Mark /><span>Authentic <strong>Digital Twin</strong></span><span className="topbar-divider" /><span className="muted">Administration</span></div><button className="quiet" onClick={onSignOut}>Sign out</button></header>
    <aside className="sidebar" aria-label="Profiles">
      <div className="rail-heading"><h2>Profiles</h2><span className="count">{profiles.length}</span></div>
      <button className="secondary full-width" onClick={() => { setCreating(true); setNotice(''); }}>+ New profile</button>
      <nav className="profile-nav" aria-label="Author profiles">{profiles.map(item => <button key={item.id} aria-current={item.id === selected && !creating ? 'page' : undefined} onClick={() => { setSelected(item.id); setCreating(false); setNotice(''); }}><span className="avatar" aria-hidden="true">{item.name.slice(0, 1).toUpperCase()}</span><span><strong>{item.name}</strong><small>Corpus version {item.version}</small></span><span className="profile-arrow" aria-hidden="true">›</span></button>)}</nav>
      {!loading && !profiles.length && <p className="rail-empty">Your workspace has no profiles yet.</p>}
      <div className="rail-note"><span className="small-dot" /><p>Evidence is scoped to each profile. Check the active author before adding a source.</p></div>
    </aside>
    <main id="main" className="main-content" tabIndex={-1}>
      {error && <div className="error" role="alert">{error}<button className="quiet" onClick={() => setReload(value => value + 1)}>Retry loading</button></div>}
      {notice && <p className="notice" role="status">{notice}</p>}
      {creating ? <section className="new-profile panel"><p className="eyebrow">Separate evidence, separate identity</p><h1>Create a profile</h1><p className="muted">Start an author’s own evidence collection. An existing author’s identity or voice rules are never inherited.</p><form onSubmit={createProfile}><fieldset disabled={busy}><label>Profile name<input name="name" aria-label="Profile name" required maxLength={160} autoFocus placeholder="Author or profile name" /></label><label>Description <span className="optional">optional</span><textarea name="description" aria-label="Description" rows={3} maxLength={2000} placeholder="Purpose, context, or intended audience" /></label><div className="actions"><button className="primary" type="submit">{busy ? 'Creating…' : 'Create profile'}</button><button type="button" className="quiet" onClick={() => setCreating(false)}>Cancel</button></div></fieldset></form></section>
        : loading ? <div className="empty-state" role="status"><span className="loading-bar" /><h2>Loading your workspace…</h2><p>Retrieving the profiles your access allows.</p></div>
        : profile ? <ProfileWorkspace key={profile.id} api={api} initialProfile={profile} onProfile={updateProfile} />
        : <section className="empty-state"><div className="empty-symbol" aria-hidden="true">◇</div><p className="eyebrow">Start with an author</p><h1>A voice needs its own evidence.</h1><p>Create a profile to collect authorized sources, preserve their provenance, and review what can support voice analysis.</p><button className="primary" onClick={() => setCreating(true)}>Create your first profile</button></section>}
      <CapabilitiesPanel capabilities={capabilities} api={api} />
    </main>
  </div>;
}

function CapabilitiesPanel({ capabilities, api }: { capabilities: Capabilities | null; api: Api }) {
  if (!capabilities) return null;
  return <details className="capabilities"><summary><span>Integration status</span><span className="muted">Configuration does not establish compatibility</span></summary><div className="capability-grid">{[...capabilities.adapters, capabilities.generation].filter(Boolean).map(item => <div className="capability" key={item.name}><div className="section-heading"><h3>{readable(item.name)}</h3><span className="status">{readable(item.status)}</span></div><p>{item.reason}</p></div>)}</div><p className="field-help">Remote operations require an authorized and verified binding. A local inventory is not a semantic graph or an approved voice model.</p><ServiceDiscovery api={api} /></details>;
}

function ProfileWorkspace({ api, initialProfile, onProfile }: { api: Api; initialProfile: Profile; onProfile: (profile: Profile) => void }) {
  const [profile, setProfile] = useState(initialProfile);
  const [evidence, setEvidence] = useState<Evidence[]>([]);
  const [jobs, setJobs] = useState<Job[]>([]);
  const [adding, setAdding] = useState(false);
  const [editingPermissions, setEditingPermissions] = useState<{ source: Evidence; expectedVersion: number } | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [pendingDelete, setPendingDelete] = useState<Evidence | null>(null);
  const [refresh, setRefresh] = useState(0);
  const [activeJob, setActiveJob] = useState('');
  const profileId = initialProfile.id;
  useEffect(() => {
    const controller = new AbortController();
    setLoading(true); setEditingPermissions(null);
    Promise.all([api.evidence(profileId, controller.signal), api.jobs(profileId, controller.signal)]).then(([sources, history]) => {
      if (controller.signal.aborted) return;
      setProfile(sources.profile); onProfile(sources.profile); setEvidence(sources.evidence.filter(source => !source.revoked_at)); setJobs(history.jobs);
      setActiveJob(previous => history.jobs.some(job => job.id === previous) ? previous : history.jobs.at(-1)?.id || '');
    }).catch(cause => { if (!controller.signal.aborted) setError(errorMessage(cause)); }).finally(() => { if (!controller.signal.aborted) setLoading(false); });
    return () => controller.abort();
  }, [api, profileId, refresh, onProfile]);
  const running = jobs.some(job => activeStatuses.has(job.status));
  useEffect(() => {
    if (!running) return;
    const controller = new AbortController();
    let timeout: ReturnType<typeof setTimeout>;
    async function poll() {
      try { const result = await api.jobs(profileId, controller.signal); if (!controller.signal.aborted) { setJobs(result.jobs); timeout = setTimeout(poll, 2000); } }
      catch (cause) { if (!controller.signal.aborted) setError(`Job updates paused. ${errorMessage(cause)}`); }
    }
    timeout = setTimeout(poll, 1500);
    return () => { controller.abort(); clearTimeout(timeout); };
  }, [api, profileId, running]);

  async function addEvidence(input: EvidenceInput) {
    setBusy(true); setError(''); setNotice('');
    try { await api.addEvidence(profileId, input); setAdding(false); setRefresh(value => value + 1); setNotice('Evidence saved. Original training eligibility depends on reviewed passages and permissions.'); return true; }
    catch (cause) { setError(errorMessage(cause)); return false; } finally { setBusy(false); }
  }
  async function removeEvidence() {
    if (!pendingDelete) return;
    setBusy(true); setError('');
    try { await api.removeEvidence(profileId, pendingDelete.id); setEvidence(current => current.filter(item => item.id !== pendingDelete.id)); setPendingDelete(null); setRefresh(value => value + 1); setNotice('Evidence revoked locally. Dependent work is invalidated; remote cleanup is not confirmed by this action.'); }
    catch (cause) { setError(errorMessage(cause)); } finally { setBusy(false); }
  }
  async function savePermissions(permissions: EvidencePermissions) {
    if (!editingPermissions) return;
    const { source, expectedVersion } = editingPermissions;
    setBusy(true); setLoading(true); setError(''); setNotice('');
    try {
      const result = await api.updateEvidencePermissions(profileId, source.id, { expected_version: expectedVersion, permissions });
      setEditingPermissions(null); setRefresh(value => value + 1);
      setNotice(result.changed ? 'Permissions updated. Earlier article packets and drafts are invalidated; prepare a new packet from the current corpus.' : 'Permissions are unchanged. The current corpus has been refreshed.');
    } catch (cause) {
      setEditingPermissions(null);
      setError(cause instanceof ApiError && cause.status === 409 ? 'The corpus changed while permissions were being edited. Refresh the profile, review the current permissions and confirm again.' : 'The permission change could not be confirmed. Refresh the profile and inspect its permission history before submitting again.');
      // Keep private article content hidden until the operator explicitly refreshes.
    } finally { setBusy(false); }
  }
  async function rebuild() {
    setBusy(true); setError(''); setNotice('');
    try { const job = await api.rebuild(profileId, profile.version); setJobs(current => [...current, job]); setActiveJob(job.id); setNotice('Rebuild accepted. Follow the persisted job status below.'); }
    catch (cause) { setError(errorMessage(cause)); } finally { setBusy(false); }
  }
  const job = jobs.find(item => item.id === activeJob);
  return <>
    <div className="page-heading"><div><p className="eyebrow">Author workspace</p><h1>{profile.name}</h1><p className="muted">{profile.description || 'An independent collection of authorized evidence.'}</p></div><div className="version"><span className="small-dot" />Corpus v{profile.version}</div></div>
    <div className="profile-metrics"><span><strong>{evidence.length}</strong> active sources</span><span><strong>{evidence.filter(item => item.split === 'held_out').length}</strong> held out</span><span><strong>{jobs.length}</strong> rebuild jobs</span></div>
    {error && <div className="error" role="alert">{error}<button className="quiet" onClick={() => { setError(''); setRefresh(value => value + 1); }}>Refresh profile</button></div>}
    {notice && <p className="notice" role="status">{notice}</p>}
    <div className="profile-columns"><section className="panel evidence-panel" aria-label="Evidence collection">
      {adding ? <EvidenceForm onSave={addEvidence} onCancel={() => setAdding(false)} busy={busy} /> : editingPermissions ? <EvidencePermissionsForm key={`${editingPermissions.source.id}:${editingPermissions.expectedVersion}`} source={editingPermissions.source} busy={busy} onSave={savePermissions} onCancel={() => setEditingPermissions(null)} /> : <>
        <div className="section-heading"><div><h2>Evidence</h2><p className="muted">Original sources and their provenance.</p></div><button className="primary" disabled={busy || loading} onClick={() => { setAdding(true); setNotice(''); }}>Add evidence</button></div>
        {loading ? <p className="loading-message" role="status">{error ? "Refresh the profile to review the current evidence and permissions." : "Loading evidence…"}</p> : !evidence.length ? <div className="collection-empty"><span aria-hidden="true">↳</span><h3>No evidence yet</h3><p>Add an authorized source. Reviewed original passages can support voice analysis; quotes and AI output retain their own labels.</p></div> : <div className="evidence-list">{evidence.map(source => <article className="evidence-item" key={source.id}>
          <div className="source-heading"><div><h3>{source.source_id}</h3><p className="source-context">{source.context.channel} · {source.context.audience}</p></div><div className="source-actions"><button className="quiet" onClick={() => { setEditingPermissions({ source, expectedVersion: profile.version }); setNotice(''); }} disabled={busy || loading} aria-label={`Edit permissions for ${source.source_id}`}>Edit permissions</button><button className="quiet danger-text" onClick={() => setPendingDelete(source)} disabled={busy} aria-label={`Remove evidence ${source.source_id}`}>Remove</button></div></div>
          <div className="tags"><span className="status">{readable(source.authorship)}</span><span className={`status ${source.split === 'held_out' ? 'held-out' : ''}`}>{readable(source.split)}</span><span className="source-review">{source.reviewed_spans?.length || 0} reviewed passages</span></div>
          <details className="source-details"><summary>Inspect source and provenance</summary><pre>{source.text}</pre><dl><dt>Permitted uses</dt><dd>{source.permissions.allowed_uses.map(readable).join(', ') || 'None'}</dd><dt>Authorization</dt><dd>{source.permissions.source_authority}</dd><dt>Source time</dt><dd>{source.context.occurred_at ? dateLabel(source.context.occurred_at) : 'Unknown'}</dd><dt>Recorded</dt><dd>{dateLabel(source.created_at)}</dd><dt>SHA-256</dt><dd><code>{source.content_sha256}</code></dd></dl></details>
          {!!source.permission_history?.length && <details className="source-details"><summary>Permission history for {source.source_id}</summary><ol className="permission-history">{source.permission_history.map((change, index) => <li key={index}><p>Corpus v{change.profile_version} · {dateLabel(change.changed_at)} · {change.changed_by}</p><dl><dt>Previous uses</dt><dd>{change.previous.allowed_uses.map(readable).join(', ') || 'None'}</dd><dt>Updated uses</dt><dd>{change.updated.allowed_uses.map(readable).join(', ') || 'None'}</dd><dt>Previous authorization</dt><dd>{change.previous.source_authority}</dd><dt>Updated authorization</dt><dd>{change.updated.source_authority}</dd></dl></li>)}</ol></details>}
        </article>)}</div>}
      </>}
    </section><aside className="job-column" aria-label="Rebuild activity"><section className="panel rebuild-panel"><p className="eyebrow">Derived evidence</p><h2>Rebuild inventory</h2><p className="muted">Recalculate eligible source passages for this corpus version. Semantic graphs and content generation require verified external services.</p><button className="secondary full-width" onClick={rebuild} disabled={busy || loading || running}>{busy ? 'Working…' : running ? 'Rebuild in progress' : 'Rebuild inventory'}</button><p className="field-help">Rebuilds record durable progress. Changes to the source corpus invalidate stale work.</p></section>
      <section className="panel activity-panel"><div className="section-heading"><h2>Activity</h2><button className="quiet" disabled={busy} onClick={() => setRefresh(value => value + 1)}>Refresh</button></div>
        {!jobs.length ? <p className="muted activity-empty">No rebuilds yet. Your first job will appear here.</p> : <><label className="job-select">Rebuild job<select aria-label="Rebuild job" value={activeJob} onChange={event => setActiveJob(event.target.value)}>{jobs.map(item => <option key={item.id} value={item.id}>v{item.source_version} · {readable(item.status)} · {dateLabel(item.created_at)}</option>)}</select></label>{job && <JobActivity key={job.id} api={api} profileId={profileId} job={job} />}</>}
      </section>
    </aside></div>
    {!loading && <ArticleWorkbench key={`${profile.id}:${profile.version}:${refresh}`} api={api} profile={profile} evidence={evidence} onCorpusChange={() => { setNotice('Article content cleared while the current corpus is refreshed. Changed evidence invalidates older packets and drafts.'); setRefresh(value => value + 1); }} />}
    {pendingDelete && <DeleteDialog source={pendingDelete} busy={busy} error={error} onCancel={() => setPendingDelete(null)} onConfirm={removeEvidence} />}
  </>;
}

function JobActivity({ api, profileId, job }: { api: Api; profileId: string; job: Job }) {
  const [events, setEvents] = useState<JobEvent[]>([]);
  const [error, setError] = useState('');
  const [retry, setRetry] = useState(0);
  useEffect(() => {
    const controller = new AbortController();
    let cursor = 0;
    let timeout: ReturnType<typeof setTimeout>;
    setEvents([]); setError('');
    async function poll() {
      try {
        const result = await api.events(profileId, job.id, cursor, controller.signal);
        if (controller.signal.aborted) return;
        cursor = result.next_sequence;
        setEvents(current => [...current, ...result.events.filter(item => !current.some(existing => existing.sequence === item.sequence))]);
        if (activeStatuses.has(job.status)) timeout = setTimeout(poll, 2000);
      } catch (cause) { if (!controller.signal.aborted) setError(errorMessage(cause)); }
    }
    void poll();
    return () => { controller.abort(); clearTimeout(timeout); };
  }, [api, profileId, job.id, job.status, retry]);
  return <div className="job-activity"><div className="job-state"><span className={`status state-${job.status}`}>{readable(job.status)}</span><span className="field-help">Corpus v{job.source_version}</span></div><p>{job.message}</p>{error && <p role="alert" className="error">{error}<button className="quiet" onClick={() => setRetry(value => value + 1)}>Retry events</button></p>}<ol className="timeline" aria-label="Persisted job events">{events.map(event => <li key={event.sequence}><span className="event-dot" /><div><strong>{readable(event.status)}</strong><p>{event.message}</p><small>{dateLabel(event.at)} · event {event.sequence}</small></div></li>)}</ol>{!events.length && !error && <p className="field-help">Retrieving persisted events…</p>}</div>;
}

function DeleteDialog({ source, busy, error, onCancel, onConfirm }: { source: Evidence; busy: boolean; error: string; onCancel: () => void; onConfirm: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => { dialog.current?.showModal(); return () => dialog.current?.close(); }, []);
  return <dialog ref={dialog} className="delete-dialog" aria-labelledby="delete-title" onCancel={event => { event.preventDefault(); if (!busy) onCancel(); }}><p className="eyebrow danger-text">Revoke source</p><h2 id="delete-title">Remove this evidence?</h2><p><strong>{source.source_id}</strong> will be removed from the local corpus. Its derived work will be invalidated. This does not confirm deletion from external projections.</p>{error && <p className="error" role="alert">{error}</p>}<div className="actions"><button className="secondary" autoFocus onClick={onCancel} disabled={busy}>Keep evidence</button><button className="danger" onClick={onConfirm} disabled={busy}>{busy ? 'Removing…' : 'Remove evidence'}</button></div></dialog>;
}
