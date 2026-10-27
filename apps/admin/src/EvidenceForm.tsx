import { useRef, useState } from 'react';
import type { FormEvent } from 'react';
import type { Authorship, EvidenceInput, ReviewedSpan } from './api.mts';
import { readable } from './api.mts';

const labels: Record<Authorship, string> = {
  uncertain: 'Uncertain / mixed source',
  human_original: 'Human original',
  human_edited_ai: 'Human-edited AI output',
  ai_generated: 'AI-generated',
  quoted: 'Quoted material',
};
export function AuthorshipOptions() {
  return Object.entries(labels).map(([value, label]) => <option key={value} value={value}>{label}</option>);
}

export function EvidenceForm({ onSave, onCancel, busy }: { onSave: (input: EvidenceInput) => Promise<boolean>; onCancel: () => void; busy: boolean }) {
  const [text, setText] = useState('');
  const [spans, setSpans] = useState<ReviewedSpan[]>([]);
  const [spanAuthorship, setSpanAuthorship] = useState<Authorship>('human_original');
  const [reviewConfirmed, setReviewConfirmed] = useState(false);
  const [error, setError] = useState('');
  const textRef = useRef<HTMLTextAreaElement>(null);

  function addSelection() {
    const field = textRef.current;
    if (!field || field.selectionStart === field.selectionEnd) {
      setError('Select a passage in Source text, then add the reviewed passage.');
      return;
    }
    const encoder = new TextEncoder();
    const start_byte = encoder.encode(text.slice(0, field.selectionStart)).length;
    const end_byte = encoder.encode(text.slice(0, field.selectionEnd)).length;
    if (spans.some(span => start_byte < span.end_byte && end_byte > span.start_byte)) {
      setError('This passage overlaps a reviewed passage. Remove the existing passage before replacing it.');
      return;
    }
    setSpans(current => [...current, { start_byte, end_byte, authorship: spanAuthorship }].sort((a, b) => a.start_byte - b.start_byte));
    setReviewConfirmed(false);
    setError('');
  }

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setError('');
    const form = new FormData(event.currentTarget);
    const allowed = form.getAll('allowed_uses').map(String);
    if (!allowed.length) { setError('Choose at least one permitted use before saving.'); return; }
    if (spans.length && !reviewConfirmed) { setError('Confirm the passage review, or remove the reviewed passages.'); return; }
    const date = String(form.get('occurred_at') || '');
    const input: EvidenceInput = {
      source_id: String(form.get('source_id')),
      text,
      authorship: String(form.get('authorship')) as Authorship,
      context: { channel: String(form.get('channel')), audience: String(form.get('audience')), occurred_at: date ? new Date(date).toISOString() : null },
      permissions: { consent_confirmed: form.get('consent') === 'on', allowed_uses: allowed, source_authority: String(form.get('source_authority')) },
      split: String(form.get('split')) as EvidenceInput['split'],
      reviewed_spans: spans,
      span_review_confirmed: reviewConfirmed,
    };
    await onSave(input);
  }

  return <form className="evidence-form" onSubmit={submit} aria-labelledby="add-evidence-title">
    <div className="section-heading"><div><p className="eyebrow">Evidence intake</p><h2 id="add-evidence-title">Add evidence</h2></div><button type="button" className="quiet" onClick={onCancel} disabled={busy}>Cancel</button></div>
    <p className="muted">Keep the original source intact. Labels record your assessment; they do not certify authorship.</p>
    <fieldset disabled={busy}>
      <div className="form-grid">
        <label>Source identifier<input name="source_id" aria-label="Source identifier" required maxLength={240} placeholder="e.g. interview-2026-10-26" autoFocus /></label>
        <label>Authorship<select name="authorship" aria-label="Authorship" defaultValue="uncertain"><AuthorshipOptions /></select></label>
      </div>
      <label>Source text<textarea ref={textRef} name="text" aria-label="Source text" rows={8} required maxLength={1000000} value={text} onChange={event => { setText(event.target.value); setSpans([]); setReviewConfirmed(false); }} aria-describedby="source-text-help" placeholder="Paste the exact authorized source text." /></label>
      <p id="source-text-help" className="field-help">Text is preserved as submitted. Editing it clears passage reviews. Unreviewed text contributes zero original training words.</p>
      <div className="form-grid three">
        <label>Channel<input name="channel" aria-label="Channel" required maxLength={120} placeholder="e.g. email or interview" /></label>
        <label>Audience<input name="audience" aria-label="Audience" required maxLength={240} placeholder="e.g. internal colleagues" /></label>
        <label>Source time <span className="optional">optional</span><input name="occurred_at" aria-label="Source time" type="datetime-local" /></label>
      </div>
      <p className="field-help">Leave source time empty when unknown. Entered times use your device’s local time zone.</p>
      <label>Evidence partition<select name="split" aria-label="Evidence partition" defaultValue="training"><option value="training">Training — may support extraction after review</option><option value="held_out">Held out — reserved for evaluation</option></select></label>
      <details className="review-section"><summary>Review original passages <span className="optional">optional</span></summary>
        <p className="muted">Select a passage in Source text, choose its authorship, then add it. Only confirmed human-original passages with voice-analysis permission count toward training; held-out evidence never does.</p>
        <div className="selection-toolbar"><label>Passage authorship<select aria-label="Passage authorship" value={spanAuthorship} onChange={event => setSpanAuthorship(event.target.value as Authorship)}><AuthorshipOptions /></select></label><button type="button" className="secondary" onClick={addSelection}>Add selected passage</button></div>
        {spans.length ? <ul className="span-list">{spans.map((span, index) => <li key={`${span.start_byte}-${span.end_byte}`}><span>Bytes {span.start_byte}–{span.end_byte} · {readable(span.authorship)}</span><button type="button" className="quiet danger-text" aria-label={`Remove reviewed passage ${index + 1}`} onClick={() => { setSpans(current => current.filter((_, i) => i !== index)); setReviewConfirmed(false); }}>Remove</button></li>)}</ul> : <p className="field-help">No passages reviewed. You can save the evidence without a review.</p>}
        {spans.length > 0 && <label className="check"><input type="checkbox" aria-label="I reviewed these passages and confirm the recorded authorship." checked={reviewConfirmed} onChange={event => setReviewConfirmed(event.target.checked)} /><span>I reviewed these passages and confirm the recorded authorship.</span></label>}
      </details>
      <div className="permission-box"><h3>Permission to use this source</h3>
        <label>Authorization basis<textarea name="source_authority" aria-label="Authorization basis" rows={2} required maxLength={2000} placeholder="Who authorized this source, for which author, and on what basis?" /></label>
        <div className="check-grid" role="group" aria-label="Permitted uses">
          <label className="check"><input type="checkbox" name="allowed_uses" aria-label="Voice analysis" value="voice_analysis" /><span>Voice analysis</span></label>
          <label className="check"><input type="checkbox" name="allowed_uses" aria-label="Content generation" value="generation" /><span>Content generation</span></label>
          <label className="check"><input type="checkbox" name="allowed_uses" aria-label="External generation" value="external_generation" /><span>External generation</span></label>
          <label className="check"><input type="checkbox" name="allowed_uses" aria-label="Remote retention" value="remote_retention" /><span>Remote retention</span></label>
          <label className="check"><input type="checkbox" name="allowed_uses" aria-label="Remote projection" value="remote_projection" /><span>Remote projection</span></label>
        </div>
        <p className="field-help">Select external generation and remote retention only when the author authorized the destination and retention terms. Record that scope in Authorization basis. These choices do not transfer evidence or grant access to any destination; a matching operator grant is also required.</p>
        <label className="check"><input name="consent" type="checkbox" aria-label="I confirm that collection and the selected uses are authorized for this profile." required /><span>I confirm that collection and the selected uses are authorized for this profile.</span></label>
      </div>
      {error && <p className="error" role="alert">{error}</p>}
      <div className="form-footer"><p className="field-help">Stored only in the selected profile’s evidence collection.</p><button className="primary" type="submit">{busy ? 'Saving evidence…' : 'Save evidence'}</button></div>
    </fieldset>
  </form>;
}
