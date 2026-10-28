import type { FormEvent } from 'react';
import type { Evidence, EvidencePermissions } from './api.mts';

const useLabels: Record<string, string> = {
  voice_analysis: 'Voice analysis',
  generation: 'Content generation',
  external_generation: 'External generation',
  remote_retention: 'Remote retention',
  remote_projection: 'Remote projection',
  evaluation: 'Evaluation',
};

export function EvidencePermissionsForm({ source, busy, onSave, onCancel }: { source: Evidence; busy: boolean; onSave: (permissions: EvidencePermissions) => Promise<void>; onCancel: () => void }) {
  const uses = [...new Set([...Object.keys(useLabels), ...source.permissions.allowed_uses])];
  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const data = new FormData(event.currentTarget);
    const selected = data.getAll('allowed_uses').map(String);
    const allowed_uses = [...source.permissions.allowed_uses.filter(use => selected.includes(use)), ...selected.filter(use => !source.permissions.allowed_uses.includes(use))];
    await onSave({ consent_confirmed: data.get('consent') === 'on', allowed_uses, source_authority: String(data.get('source_authority') || '') });
  }
  return <form className="evidence-form" aria-labelledby="edit-permissions-title" onSubmit={submit}>
    <div className="section-heading"><div><p className="eyebrow">Source permissions</p><h2 id="edit-permissions-title">Edit permissions</h2></div><button type="button" className="quiet" disabled={busy} onClick={onCancel}>Cancel</button></div>
    <p className="muted">Source: <strong>{source.source_id}</strong>. Changes preserve its original text, authorship, reviewed passages and evidence partition.</p>
    <fieldset disabled={busy}>
      <div className="permission-box">
        <div className="check-grid" role="group" aria-label="Permitted uses">{uses.map(use => <label className="check" key={use}><input type="checkbox" name="allowed_uses" value={use} aria-label={useLabels[use] || `Additional use: ${use}`} defaultChecked={source.permissions.allowed_uses.includes(use)} /><span>{useLabels[use] || `Additional use: ${use}`}</span></label>)}</div>
        <p className="field-help">Clear every use to withdraw permission for future use while retaining the source. To withdraw collection consent, cancel and use Remove on the source.</p>
        <label>Authorization basis<textarea name="source_authority" aria-label="Authorization basis" rows={3} required maxLength={4096} defaultValue={source.permissions.source_authority} /></label>
        <p className="field-help">Record who authorized these uses and the exact destination and retention terms for external generation. Saving does not grant or configure a destination. Changed permissions invalidate prepared articles and drafts; exported copies cannot be recalled.</p>
        <label className="check"><input name="consent" type="checkbox" aria-label="I confirm continued collection consent and this permission change for this profile." required /><span>I confirm continued collection consent and this permission change for this profile.</span></label>
      </div>
      <div className="form-footer"><p className="field-help">The service records the previous and updated permissions with the operator and corpus version.</p><button className="primary" type="submit">{busy ? 'Saving permissions…' : 'Save permissions'}</button></div>
    </fieldset>
  </form>;
}
