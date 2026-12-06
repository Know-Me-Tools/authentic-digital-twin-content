import { useEffect, useRef, useState } from 'react';
import type { FormEvent } from 'react';
import { ApiError, dateLabel, readable } from './api.mts';
import type { Api, Evidence, Profile } from './api.mts';
import type { ArticleBrief, ArticleCitation, ArticleDraftInput, ArticleEvaluation, ArticleMetadata, ArticlePacket, ArticlePrepareInput, ArticleCompositionPreview } from './article-types.mts';

type Props = { api: Api; profile: Profile; evidence: Evidence[]; onCorpusChange: () => void };
const message = (error: unknown) => error instanceof Error ? error.message : 'The article request failed.';

export function ArticleWorkbench({ api, profile, evidence, onCorpusChange }: Props) {
  const [articles, setArticles] = useState<ArticleMetadata[]>([]);
  const [packet, setPacket] = useState<ArticlePacket | null>(null);
  const [evaluation, setEvaluation] = useState<ArticleEvaluation | null>(null);
  const [loading, setLoading] = useState(true);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [notice, setNotice] = useState('');
  const [formVersion, setFormVersion] = useState(0);
  const [composition, setComposition] = useState<ArticleCompositionPreview | null>(null);
  const [compositionLoading, setCompositionLoading] = useState(false);
  const [compositionProblem, setCompositionProblem] = useState('');
  const [compositionUnknown, setCompositionUnknown] = useState(false);
  const compositionRequest = useRef<{ key: string; id: string } | null>(null);
  const dispatching = useRef(false);
  const controllers = useRef(new Set<AbortController>());
  const articleId = packet?.metadata.id;
  const articleRevision = packet?.metadata.revision;
  useEffect(() => {
    const pending = controllers.current;
    const controller = new AbortController(); pending.add(controller);
    api.articles(profile.id, controller.signal).then(result => {
      if (!controller.signal.aborted) setArticles(result.articles);
    }).catch(cause => { if (!controller.signal.aborted) setError(message(cause)); })
      .finally(() => { pending.delete(controller); if (!controller.signal.aborted) setLoading(false); });
    return () => { for (const item of pending) item.abort(); pending.clear(); };
  }, [api, profile.id]);

  useEffect(() => {
    if (!articleId) return;
    const controller = new AbortController(); controllers.current.add(controller);
    setComposition(null); setCompositionProblem(''); setCompositionLoading(true);
    api.articleComposition(profile.id, articleId, controller.signal).then(next => {
      if (!controller.signal.aborted) setComposition(next);
    }).catch(cause => {
      if (!controller.signal.aborted) {
        if (cause instanceof ApiError && [401, 403, 404, 409].includes(cause.status)) clearPrivate();
        setCompositionProblem('Generation availability could not be read. Check status before sending a request.');
      }
    }).finally(() => {
      controllers.current.delete(controller);
      if (!controller.signal.aborted) setCompositionLoading(false);
    });
    return () => controller.abort();
  }, [api, profile.id, articleId, articleRevision]);

  function clearPrivate() { setPacket(null); setEvaluation(null); setComposition(null); setCompositionProblem(''); setCompositionUnknown(false); compositionRequest.current = null; setFormVersion(value => value + 1); }
  async function act(operation: (signal: AbortSignal) => Promise<void>) {
    const controller = new AbortController(); controllers.current.add(controller);
    setBusy(true); setError(''); setNotice('');
    try {
      const current = await api.profile(profile.id, controller.signal);
      if (controller.signal.aborted) return;
      if (current.version !== profile.version) {
        clearPrivate(); onCorpusChange(); return;
      }
      await operation(controller.signal);
    } catch (cause) {
      if (!controller.signal.aborted) {
        if (cause instanceof ApiError && [401, 403, 404, 409].includes(cause.status)) {
          clearPrivate();
          if (cause.status === 409) { onCorpusChange(); return; }
        }
        setError(message(cause));
      }
    } finally {
      controllers.current.delete(controller);
      if (!controller.signal.aborted) setBusy(false);
    }
  }
  function receive(next: ArticlePacket) {
    setPacket(next); setEvaluation(null); setComposition(null); setCompositionUnknown(false);
    setArticles(current => [...current.filter(item => item.id !== next.metadata.id), next.metadata]);
  }
  async function prepare(input: ArticlePrepareInput) {
    await act(async signal => {
      const next = await api.prepareArticle(profile.id, input, signal);
      if (!signal.aborted) { receive(next); setNotice('Writing packet prepared. Review its evidence and gaps before importing a draft.'); }
    });
  }
  async function open(id: string) {
    clearPrivate();
    await act(async signal => { const next = await api.article(profile.id, id, signal); if (!signal.aborted) receive(next); });
  }
  async function submit(input: ArticleDraftInput) {
    if (!packet) return;
    await act(async signal => {
      const next = await api.submitArticleDraft(profile.id, packet.metadata.id, input, signal);
      if (!signal.aborted) { receive(next); setNotice('Draft imported. Its provenance remains caller-reported; view the evaluation before export.'); }
    });
  }
  async function checkComposition() {
    if (!packet) return;
    await act(async signal => {
      const next = await api.articleComposition(profile.id, packet.metadata.id, signal);
      if (signal.aborted) return;
      setComposition(next); setCompositionProblem('');
      if (next.attempt) setCompositionUnknown(false);
      if (next.attempt?.status === 'succeeded') {
        const current = await api.article(profile.id, packet.metadata.id, signal);
        if (!signal.aborted && current.metadata.revision !== packet.metadata.revision) receive(current);
      }
    });
  }
  async function compose() {
    if (!packet || !composition?.available || !composition.request_sha256 || busy || dispatching.current || compositionUnknown) return;
    const preview = composition;
    const key = `${preview.expected_version}:${preview.expected_revision}:${preview.request_sha256}`;
    if (compositionRequest.current?.key !== key) compositionRequest.current = { key, id: crypto.randomUUID() };
    const requestId = compositionRequest.current.id;
    dispatching.current = true; setCompositionUnknown(true); setCompositionProblem('');
    try {
      await act(async signal => {
        try {
          const next = await api.composeArticle(profile.id, packet.metadata.id, { expected_version: preview.expected_version, expected_revision: preview.expected_revision, request_sha256: preview.request_sha256!, request_id: requestId }, signal);
          if (!signal.aborted) { receive(next); setNotice('AI draft generated. Review its sources, artifact and evaluation before accepting its voice.'); }
        } catch (cause) {
          if (!signal.aborted) {
            try {
              const next = await api.articleComposition(profile.id, packet.metadata.id, signal);
              if (!signal.aborted) { setComposition(next); if (next.attempt) setCompositionUnknown(false); }
            } catch { /* Keep the request blocked until its durable outcome is known. */ }
            if (!signal.aborted) setCompositionProblem('The generation response was not confirmed. Check its saved status before another request.');
          }
          throw cause;
        }
      });
    } finally { dispatching.current = false; }
  }
  async function evaluate() {
    if (!packet) return;
    setEvaluation(null);
    await act(async signal => {
      const result = await api.articleEvaluation(profile.id, packet.metadata.id, signal);
      if (!signal.aborted) setEvaluation(result);
    });
  }
  async function download(kind: 'markdown' | 'manifest') {
    if (!packet) return;
    await act(async signal => {
      const result = await api.exportArticle(profile.id, packet.metadata.id, signal);
      if (signal.aborted) return;
      const body = kind === 'markdown' ? result.markdown : JSON.stringify(result.manifest, null, 2) + '\n';
      const url = URL.createObjectURL(new Blob([body], { type: kind === 'markdown' ? 'text/markdown;charset=utf-8' : 'application/json' }));
      const anchor = document.createElement('a'); anchor.href = url;
      anchor.download = `article-${packet.metadata.id}.${kind === 'markdown' ? 'md' : 'manifest.json'}`;
      document.body.append(anchor); anchor.click(); anchor.remove(); URL.revokeObjectURL(url);
      setNotice('Export downloaded. Removing a source later cannot recall copies you have downloaded.');
    });
  }
  return <section className="panel article-workbench" aria-labelledby="article-title" aria-busy={busy || loading}>
    <div className="section-heading"><div><p className="eyebrow">From evidence to a usable article</p><h2 id="article-title">Article workbench</h2></div><button className="quiet" disabled={busy} onClick={onCorpusChange}>Refresh articles and corpus</button></div>
    <p className="muted article-intro">Prepare a writing packet, generate with an approved destination or bring in a draft, then review its sources and usable result. Nothing is published here.</p>
    {error && <p className="error" role="alert">{error}</p>}
    {notice && <p className="notice" role="status">{notice}</p>}
    <details className="article-step" open={!packet}><summary>1. Prepare a writing packet</summary><BriefForm key={formVersion} profile={profile} evidence={evidence} busy={busy || loading} onPrepare={prepare} /></details>
    {loading ? <p role="status" className="field-help">Loading article records…</p> : <div className="article-records"><h3>Saved articles</h3>{!articles.length ? <p className="field-help">No article packets yet.</p> : <ul>{articles.map(item => <li key={item.id}><button className="quiet" disabled={busy || item.status === 'invalidated'} onClick={() => void open(item.id)} aria-label={`Open article ${item.id}`}>Corpus v{item.profile_version} · revision {item.revision} · {readable(item.status)} · {dateLabel(item.updated_at)}</button>{item.status === 'invalidated' && <span className="field-help">Source corpus changed; prepare a new packet.</span>}</li>)}</ul>}</div>}
    {packet && <>
      <PacketView packet={packet} />
      <CompositionView packet={packet} preview={composition} loading={compositionLoading} busy={busy} unknown={compositionUnknown} problem={compositionProblem} onGenerate={compose} onCheck={checkComposition} />
      <details className="article-step" open><summary>2. Import or revise the draft</summary><DraftForm key={`${packet.metadata.id}:${packet.metadata.revision}`} packet={packet} busy={busy || compositionUnknown || ['pending', 'uncertain'].includes((composition?.attempt || packet.composition_attempt)?.status || '')} onSubmit={submit} /></details>
      {packet.draft && <section className="article-step" aria-labelledby="article-review-title"><h3 id="article-review-title">3. Review and export</h3><p className="field-help">Checks describe this draft and corpus. They cannot establish factual truth, authentic voice, or production readiness.</p><div className="actions"><button className="secondary" onClick={() => void evaluate()} disabled={busy}>View draft evaluation</button><button className="secondary" onClick={() => void download('markdown')} disabled={busy}>Download Markdown</button><button className="quiet" onClick={() => void download('manifest')} disabled={busy}>Download provenance manifest</button></div>{evaluation && <EvaluationView evaluation={evaluation} />}</section>}
    </>}
  </section>;
}

function CompositionView({ packet, preview, loading, busy, unknown, problem, onGenerate, onCheck }: { packet: ArticlePacket; preview: ArticleCompositionPreview | null; loading: boolean; busy: boolean; unknown: boolean; problem: string; onGenerate: () => Promise<void>; onCheck: () => Promise<void> }) {
  const attempt = preview?.attempt || packet.composition_attempt;
  const unresolved = unknown || attempt?.status === 'pending' || attempt?.status === 'uncertain';
  return <section className="article-step article-composition" aria-labelledby="composition-title" aria-busy={loading || busy}>
    <div className="section-heading"><h3 id="composition-title">Generate with selected evidence</h3><button className="quiet" disabled={busy || loading} onClick={() => void onCheck()}>Check generation status</button></div>
    {loading ? <p role="status" className="field-help">Reading generation availability…</p> : preview && <p className="field-help">{preview.reason}</p>}
    {problem && <p className="error" role="alert">{problem}</p>}
    {preview?.destination && <>
      <dl><dt>Destination</dt><dd>{preview.destination}</dd><dt>Provider / model</dt><dd>{preview.provider} / {preview.model}</dd><dt>Retention scope</dt><dd>{preview.retention_scope}</dd><dt>Selected evidence</dt><dd>{packet.excerpts.length} passages · {packet.coverage.selected_original_words} original words</dd><dt>Request hash</dt><dd><code>{preview.request_sha256}</code></dd></dl>
      <p className="field-help">Generate once sends this brief and the selected passages to the destination above. Held-out samples and other profiles are excluded. The configured permission and retention scope must cover this request.</p>
      {preview.request && <details><summary>Review the exact generation request</summary><pre>{JSON.stringify(preview.request, null, 2)}</pre></details>}
    </>}
    {attempt && <div className="composition-attempt"><p className="field-help">Saved attempt: <strong>{readable(attempt.status)}</strong> · {dateLabel(attempt.updated_at)}</p><p className="field-help">Request <code>{attempt.request_id}</code></p></div>}
    {unresolved && <p className="notice" role="status">Generation is pending or its outcome is uncertain. Another request and draft replacement are blocked. Check the saved status; do not resend blindly.</p>}
    <div className="actions"><button className="primary" disabled={busy || loading || !preview?.available || !preview.request_sha256 || unresolved} onClick={() => void onGenerate()}>{busy && unknown ? 'Generating…' : 'Generate once'}</button><span className="field-help">AI-generated output still needs artifact checks and your voice review.</span></div>
  </section>;
}

function BriefForm({ profile, evidence, busy, onPrepare }: { profile: Profile; evidence: Evidence[]; busy: boolean; onPrepare: (input: ArticlePrepareInput) => Promise<void> }) {
  const holdoutHashes = new Set(evidence.filter(item => item.split === 'held_out').map(item => item.content_sha256));
  const sources = evidence.filter(item => item.split === 'training' && !item.revoked_at && item.permissions.consent_confirmed && item.span_review_confirmed && item.reviewed_spans.some(span => span.authorship === 'human_original') && item.permissions.allowed_uses.includes('voice_analysis') && item.permissions.allowed_uses.includes('generation') && !holdoutHashes.has(item.content_sha256));
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); const data = new FormData(event.currentTarget);
    const brief = Object.fromEntries(['title', 'reader_problem', 'reader_stakes', 'audience', 'channel', 'purpose', 'mechanism', 'desired_artifact'].map(key => [key, String(data.get(key) || '')])) as unknown as ArticleBrief;
    await onPrepare({ expected_version: profile.version, evidence_ids: data.getAll('evidence_ids').map(String), brief });
  }
  return <form onSubmit={submit} className="article-brief"><fieldset disabled={busy}><label>Article title<input name="title" required maxLength={256} /></label><div className="form-grid"><label>Reader’s real-life problem<textarea name="reader_problem" required maxLength={4096} rows={3} /></label><label>Why the reader cares<textarea name="reader_stakes" required maxLength={4096} rows={3} /></label></div><div className="form-grid"><label>Article audience<input name="audience" required maxLength={512} /></label><label>Article channel<input name="channel" required maxLength={256} /></label></div><label>What the reader should be able to do<textarea name="purpose" required maxLength={4096} rows={2} /></label><label>Mechanism to explain<textarea name="mechanism" required maxLength={4096} rows={2} /></label><label>Usable result to deliver<textarea name="desired_artifact" required maxLength={4096} rows={2} /></label><fieldset className="article-source-picker"><legend>Choose the original sources for this situation</legend><p className="field-help">Only reviewed original training sources permitted for voice analysis and generation appear here. The service rechecks every selection. Held-out material stays outside the writing packet.</p>{sources.length ? sources.map(source => <label className="check" key={source.id}><input type="checkbox" name="evidence_ids" value={source.id} /><span>{source.source_id}<small>{source.context.channel} · {source.context.audience}</small></span></label>) : <p className="field-help">No eligible sources. Add reviewed original training passages with voice analysis and generation permission first.</p>}</fieldset><div className="actions"><button className="primary" type="submit" disabled={!sources.length}>Prepare writing packet</button></div></fieldset></form>;
}

function PacketView({ packet }: { packet: ArticlePacket }) {
  return <section className="article-packet" aria-labelledby="packet-title"><h3 id="packet-title">Writing packet: {packet.brief.title}</h3><dl><dt>Corpus</dt><dd>v{packet.metadata.profile_version} · <code>{packet.corpus_sha256}</code></dd><dt>Original words</dt><dd>{packet.coverage.selected_original_words} selected / {packet.coverage.eligible_original_words} eligible in corpus</dd><dt>Word gate</dt><dd>{packet.coverage.word_gate_met ? 'Threshold met; authenticity still unverified' : 'Insufficient evidence'}</dd><dt>Register gate</dt><dd>{readable(packet.coverage.register_gate)} · {packet.coverage.distinct_channels} recorded channels</dd><dt>Situation fit</dt><dd>{packet.coverage.target_context_matched ? 'Matching channel and audience found' : 'Target context is not covered'}</dd></dl>{packet.warnings.length > 0 && <ul className="article-warnings">{packet.warnings.map((warning, index) => <li key={index}>{warning}</li>)}</ul>}<details><summary>Read selected source excerpts</summary>{packet.excerpts.map((excerpt, index) => <article className="article-excerpt" key={`${excerpt.evidence_id}:${excerpt.start_byte}`}><h3>Source {index + 1}: {excerpt.source_id}</h3><p className="field-help">{excerpt.channel} · {excerpt.audience} · {excerpt.selection_reason}</p><pre>{excerpt.text}</pre><p className="field-help">UTF-8 bytes {excerpt.start_byte}–{excerpt.end_byte} · <code>{excerpt.content_sha256}</code></p></article>)}</details></section>;
}

function DraftForm({ packet, busy, onSubmit }: { packet: ArticlePacket; busy: boolean; onSubmit: (input: ArticleDraftInput) => Promise<void> }) {
  const saved = packet.draft?.input;
  const [citations, setCitations] = useState<ArticleCitation[]>(saved?.citations || []);
  const [citationError, setCitationError] = useState('');
  const formRef = useRef<HTMLFormElement>(null);
  function addCitation() {
    if (!formRef.current) return;
    const data = new FormData(formRef.current);
    const index = Number(data.get('citation_source')); const excerpt = packet.excerpts[index];
    const claim = String(data.get('citation_claim') || '');
    const section = String(data.get('citation_section')) as ArticleCitation['section'];
    if (!excerpt || !claim.trim()) { setCitationError('Choose a source and copy the exact draft claim you want to cite.'); return; }
    if (!String(data.get(section) || '').includes(claim)) { setCitationError('The claim must occur exactly in the selected draft section.'); return; }
    if (citations.length >= 128) { setCitationError('This draft has reached the 128-citation limit.'); return; }
    setCitations(current => [...current, { section, claim, evidence_id: excerpt.evidence_id, content_sha256: excerpt.content_sha256, start_byte: excerpt.start_byte, end_byte: excerpt.end_byte }]);
    setCitationError('');
  }
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault(); const data = new FormData(event.currentTarget);
    const value = (key: string) => String(data.get(key) || '');
    await onSubmit({ expected_version: packet.metadata.profile_version, expected_revision: packet.metadata.revision, opening: value('opening'), mechanism: value('mechanism'), conclusion: value('conclusion'), citations, provenance: { authorship: value('authorship') as ArticleDraftInput['provenance']['authorship'], provider: value('provider') || null, model: value('model') || null, tool: value('tool') || null }, artifact: { description: value('artifact_description'), content: value('artifact_content'), use_instructions: value('artifact_use'), expected_result: value('artifact_expected'), verification: { status: value('verification_status') as ArticleDraftInput['artifact']['verification']['status'], method: value('verification_method'), observed_result: value('verification_result') } } });
  }
  return <form ref={formRef} onSubmit={submit} className="article-draft"><p className="field-help">Bring in text written outside this service. Importing a draft does not turn it into original writing evidence. Revising it replaces the prior draft and its evaluation.</p><fieldset disabled={busy}><label>Opening: problem and stakes<textarea name="opening" rows={5} required maxLength={131072} defaultValue={saved?.opening || ''} /></label><label>Draft mechanism: make the theory accessible<textarea name="mechanism" rows={7} required maxLength={131072} defaultValue={saved?.mechanism || ''} /></label><label>Conclusion: connect to the usable result<textarea name="conclusion" rows={4} required maxLength={131072} defaultValue={saved?.conclusion || ''} /></label><fieldset className="article-citations"><legend>Attach claims to selected evidence</legend><p className="field-help">A valid reference proves which passage was cited. Review whether that passage actually supports the claim.</p><div className="form-grid"><label>Citation section<select name="citation_section"><option value="opening">Opening</option><option value="mechanism">Mechanism</option><option value="conclusion">Conclusion</option></select></label><label>Citation source<select name="citation_source">{packet.excerpts.map((excerpt, index) => <option key={`${excerpt.evidence_id}:${index}`} value={index}>Source {index + 1}: {excerpt.source_id} · bytes {excerpt.start_byte}–{excerpt.end_byte}</option>)}</select></label></div><label>Exact claim from that section<textarea name="citation_claim" rows={2} maxLength={4096} /></label><button type="button" className="secondary" onClick={addCitation}>Add citation</button>{citationError && <p className="error" role="alert">{citationError}</p>}<ul className="article-citation-list">{citations.map((citation, index) => <li key={index}><span><strong>{readable(citation.section)}</strong>: {citation.claim}</span><button type="button" className="quiet" onClick={() => setCitations(current => current.filter((_, item) => item !== index))} aria-label={`Remove citation ${index + 1}`}>Remove</button></li>)}</ul></fieldset><details className="article-step" open><summary>Usable artifact and its verification</summary><label>Artifact description<textarea name="artifact_description" rows={2} maxLength={8192} defaultValue={saved?.artifact.description || ''} /></label><label>Artifact content or code<textarea name="artifact_content" className="article-code" rows={6} maxLength={262144} defaultValue={saved?.artifact.content || ''} /></label><label>How to use it<textarea name="artifact_use" rows={3} maxLength={8192} defaultValue={saved?.artifact.use_instructions || ''} /></label><label>Expected result<textarea name="artifact_expected" rows={2} maxLength={8192} defaultValue={saved?.artifact.expected_result || ''} /></label><label>Operator-reported verification<select name="verification_status" defaultValue={saved?.artifact.verification.status || 'not_run'}><option value="not_run">Not run</option><option value="pass">Pass — reported by operator</option><option value="fail">Fail — reported by operator</option><option value="inconclusive">Inconclusive</option></select></label><label>Verification method<textarea name="verification_method" rows={2} maxLength={8192} defaultValue={saved?.artifact.verification.method || ''} /></label><label>Observed verification result<textarea name="verification_result" rows={3} maxLength={8192} defaultValue={saved?.artifact.verification.observed_result || ''} /></label><p className="field-help">These are your recorded observations. The service does not execute submitted code or confirm production readiness. Missing evidence stays incomplete.</p></details><div className="form-grid"><label>Draft authorship<select name="authorship" defaultValue={saved?.provenance.authorship || 'ai_generated'}><option value="ai_generated">AI-generated</option><option value="unknown">Unknown contribution</option></select></label><label>Writing tool, if known<input name="tool" maxLength={256} defaultValue={saved?.provenance.tool || ''} /></label></div><div className="form-grid"><label>Provider, if known<input name="provider" maxLength={256} defaultValue={saved?.provenance.provider || ''} /></label><label>Model, if known<input name="model" maxLength={256} defaultValue={saved?.provenance.model || ''} /></label></div><p className="field-help">Leave unknown provenance empty. A caller assertion does not establish human authorship.</p><div className="actions"><button className="primary" type="submit" disabled={!citations.length}>{saved ? 'Save draft revision' : 'Import draft'}</button><span className="field-help">At least one valid source citation is required.</span></div></fieldset></form>;
}

function EvaluationView({ evaluation }: { evaluation: ArticleEvaluation }) {
  return <div className="article-evaluation" aria-label="Draft evaluation"><div className="section-heading"><h3>Evaluation: {readable(evaluation.status)}</h3><span className="status">Human voice: {evaluation.human_voice_verdict}</span></div><p className="field-help">Draft revision {evaluation.revision} · corpus v{evaluation.profile_version} · <code>{evaluation.draft_sha256}</code></p><ul className="article-checks">{evaluation.checks.map((check, index) => <li key={index}><strong>{readable(check.name)} — {readable(check.status)}</strong><p>{check.detail}</p></li>)}</ul><h3>Descriptive comparison, not a fidelity score</h3><p className="field-help">{evaluation.held_out.length} eligible held-out samples. Evaluator independence: {evaluation.evaluator_independence}. No held-out passages are returned.</p><dl><dt>Draft words</dt><dd>{evaluation.draft_metrics.words}</dd><dt>Held-out words</dt><dd>{evaluation.held_out_metrics.words}</dd><dt>Mean sentence length</dt><dd>Draft {evaluation.draft_metrics.mean_sentence_words.toFixed(1)} · held out {evaluation.held_out_metrics.mean_sentence_words.toFixed(1)} words</dd><dt>Artifact verification</dt><dd>{readable(evaluation.artifact_verification)}</dd></dl><ul className="article-warnings">{evaluation.limitations.map((item, index) => <li key={index}>{item}</li>)}</ul></div>;
}
