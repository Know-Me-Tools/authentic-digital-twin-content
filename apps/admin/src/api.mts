import type { ArticlePrepareInput, ArticleDraftInput, ArticlePacket, ArticleMetadata, ArticleEvaluation, ArticleExport, ArticleCompositionPreview, ArticleComposeInput } from './article-types.mts';

export type Authorship = 'human_original' | 'human_edited_ai' | 'ai_generated' | 'quoted' | 'uncertain';
export interface Profile { id: string; tenant_id: string; name: string; description: string; version: number; created_at: string }
export interface ReviewedSpan { start_byte: number; end_byte: number; authorship: Authorship }
export interface EvidencePermissions { consent_confirmed: boolean; allowed_uses: string[]; source_authority: string }
export interface EvidencePermissionChange {
  previous: EvidencePermissions; updated: EvidencePermissions;
  changed_at: string; changed_by: string; profile_version: number;
}
export interface EvidencePermissionsInput { expected_version: number; permissions: EvidencePermissions }
export interface EvidencePermissionsResult { evidence: Evidence; profile_version: number; changed: boolean }
export interface EvidenceInput {
  source_id: string;
  text: string;
  authorship: Authorship;
  context: { channel: string; audience: string; occurred_at: string | null };
  permissions: EvidencePermissions;
  split: 'training' | 'held_out';
  reviewed_spans: ReviewedSpan[];
  span_review_confirmed: boolean;
}
export interface Evidence extends EvidenceInput {
  id: string; profile_id: string; tenant_id: string; content_sha256: string;
  created_at: string; revoked_at: string | null; profile_version: number;
  permission_history?: EvidencePermissionChange[];
}
export type JobStatus = 'queued' | 'running' | 'completed' | 'failed' | 'blocked' | 'cancelled' | 'invalidated';
export interface Job { id: string; profile_id: string; kind: string; status: JobStatus; source_version: number; created_at: string; updated_at: string; message: string; last_sequence: number }
export interface JobEvent { sequence: number; at: string; status: JobStatus; message: string }
export interface Capability { name: string; status: string; reason: string }
export interface Capabilities { version: string; adapters: Capability[]; generation: Capability }
export interface ServiceCandidate {
  id: string; kind: string; label: string; domain: string; executable_name: string;
  endpoint_hint: string | null; listen_hint: string | null; found: boolean; running: string;
  pid: number | null; health: string; compatibility: string; authorization: string;
  observed_version: string | null; reasons: string[];
}
export interface ServiceResolution { kind: string; source: string; status: string; candidate_id: string | null; endpoint_hint: string | null; reason: string }
export interface ServiceInventory {
  schema_version: 1; platform: string; observed_at: string; source: string; status: string;
  candidates: ServiceCandidate[]; resolutions: ServiceResolution[]; warnings: string[];
}
export class ApiError extends Error {
  constructor(public readonly status: number, message: string) { super(message); }
}

export function createApi(token: string) {
  async function request<T>(path: string, options: RequestInit = {}, prefix = '/api/v1'): Promise<T> {
    const response = await fetch(`${prefix}${path}`, {
      ...options,
      cache: 'no-store',
      credentials: 'omit',
      headers: { 'Content-Type': 'application/json', Authorization: `Bearer ${token}`, ...options.headers },
    });
    if (!response.ok) {
      let message = 'The request could not be completed. Try again.';
      try { const body = await response.json(); message = body.error?.message || message; } catch { /* Non-JSON server errors use the bounded message. */ }
      if (response.status === 401) message = 'Your access token was not accepted. Sign out and connect with a valid token.';
      if (response.status === 403 || response.status === 404) message = 'This resource is unavailable for your access. Refresh the profile list or sign out.';
      throw new ApiError(response.status, message);
    }
    return response.json() as Promise<T>;
  }
  const scoped = (profileId: string) => `/profiles/${encodeURIComponent(profileId)}`;
  return {
    profiles: (signal?: AbortSignal) => request<{ profiles: Profile[] }>('/profiles', { signal }),
    capabilities: (signal?: AbortSignal) => request<Capabilities>('/capabilities', { signal }),
    serviceDiscovery: (signal?: AbortSignal) => request<ServiceInventory>('/service-discovery', { signal }, '/api'),
    createProfile: (name: string, description: string) => request<Profile>('/profiles', { method: 'POST', body: JSON.stringify({ name, description }) }),
    profile: (id: string, signal?: AbortSignal) => request<Profile>(scoped(id), { signal }),
    evidence: (id: string, signal?: AbortSignal) => request<{ profile: Profile; evidence: Evidence[] }>(`${scoped(id)}/evidence`, { signal }),
    addEvidence: (id: string, input: EvidenceInput) => request<unknown>(`${scoped(id)}/evidence`, { method: 'POST', body: JSON.stringify(input) }),
    updateEvidencePermissions: (id: string, evidenceId: string, input: EvidencePermissionsInput) => request<EvidencePermissionsResult>(`${scoped(id)}/evidence/${encodeURIComponent(evidenceId)}/permissions`, { method: 'POST', body: JSON.stringify(input) }),
    removeEvidence: (id: string, evidenceId: string) => request<unknown>(`${scoped(id)}/evidence/${encodeURIComponent(evidenceId)}`, { method: 'DELETE' }),
    jobs: (id: string, signal?: AbortSignal) => request<{ jobs: Job[] }>(`${scoped(id)}/jobs`, { signal }),
    rebuild: (id: string, version: number) => request<Job>(`${scoped(id)}/jobs`, { method: 'POST', body: JSON.stringify({ kind: 'rebuild', expected_version: version }) }),
    events: (id: string, jobId: string, after: number, signal?: AbortSignal) => request<{ events: JobEvent[]; next_sequence: number }>(`${scoped(id)}/jobs/${encodeURIComponent(jobId)}/events?after=${after}`, { signal }),
    articles: (id: string, signal?: AbortSignal) => request<{ articles: ArticleMetadata[] }>(`${scoped(id)}/articles`, { signal }),
    prepareArticle: (id: string, input: ArticlePrepareInput, signal?: AbortSignal) => request<ArticlePacket>(`${scoped(id)}/articles`, { method: 'POST', body: JSON.stringify(input), signal }),
    article: (id: string, articleId: string, signal?: AbortSignal) => request<ArticlePacket>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}`, { signal }),
    articleComposition: (id: string, articleId: string, signal?: AbortSignal) => request<ArticleCompositionPreview>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}/composition`, { signal }),
    composeArticle: (id: string, articleId: string, input: ArticleComposeInput, signal?: AbortSignal) => request<ArticlePacket>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}/compose`, { method: 'POST', body: JSON.stringify(input), signal }),
    submitArticleDraft: (id: string, articleId: string, input: ArticleDraftInput, signal?: AbortSignal) => request<ArticlePacket>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}/draft`, { method: 'POST', body: JSON.stringify(input), signal }),
    articleEvaluation: (id: string, articleId: string, signal?: AbortSignal) => request<ArticleEvaluation>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}/evaluation`, { signal }),
    exportArticle: (id: string, articleId: string, signal?: AbortSignal) => request<ArticleExport>(`${scoped(id)}/articles/${encodeURIComponent(articleId)}/export`, { signal }),
  };
}
export type Api = ReturnType<typeof createApi>;
export const readable = (value: string) => value.replaceAll('_', ' ');
export const dateLabel = (value: string) => new Date(value).toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
