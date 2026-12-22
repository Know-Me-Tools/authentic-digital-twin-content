# Bounded article composition

The optional composition path makes one stateless Chat Completions request from a
prepared article's selected excerpts and brief. It commits an accepted structured
candidate through the same canonical draft, evaluation and export operations used
by manual import. It does not execute tools, search a knowledge base, open an agent
session, or modify the shared UAR. The existing UAR orchestration adapter remains
separate. A legacy UAR endpoint that ignores per-request tool controls is not a
qualified composition destination merely because it accepts chat requests.

The uncomfortable limit is that client-side request construction cannot prove an
arbitrary upstream's isolation or retention behavior. A qualified destination,
specific authorization and independent human voice review remain necessary. Local
synthetic HTTP tests establish this application's behavior, not a model's quality
or live UAR compatibility.

## Configure one explicit destination

`ServerConfig.composition` defaults to `{"enabled":false,"grants":[]}`. Each grant
names an exact tenant, subject and profile. Wildcard grants are rejected. No
credential environment is read and no network call occurs during configuration or
preview. An optional `credential_env` is resolved only after authorization, exact
request-hash validation and durable attempt admission.

```json
{
  "composition": {
    "enabled": false,
    "grants": [{
      "tenant_id": "replace-with-exact-tenant",
      "subject": "replace-with-exact-operator",
      "profile_id": "replace-with-existing-profile-id",
      "endpoint": "https://qualified.example.invalid/v1",
      "provider": "operator-identified-provider",
      "model": "qualified-model-id",
      "credential_env": "ADT_COMPOSITION_TOKEN",
      "qualification_receipt": "Reference to verification of the exact stateless endpoint and model controls",
      "authorization_receipt": "Reference to authorization of this profile, destination and use",
      "retention_scope": "Record actual upstream retention terms and unresolved limits",
      "max_completion_tokens": 4096,
      "http": {
        "mode": "https_only",
        "timeout_ms": 60000,
        "max_request_bytes": 1048576,
        "max_response_bytes": 1048576
      }
    }]
  }
}
```

This example is disabled and is not a usable provider binding. Enabling a grant
does not establish upstream compatibility or permission by itself; the operator
must supply real scope and qualification receipts. `synthetic_loopback` is solely
for synthetic local integration fixtures, never a way to relabel the shared UAR
or authorize private transmission. No new launch agent is installed by this path.

Selected evidence must already permit `generation`, `external_generation` and
`remote_retention`, in addition to the original-span eligibility required for
article preparation. Existing local-only evidence is not silently upgraded. The
extra purposes express consent; they do not claim that upstream retention can be
eliminated or that a local deletion recalls bytes already sent.

## Edit an existing source's permissions

Authenticated `POST /api/v1/profiles/{profile}/evidence/{evidence}/permissions`
updates the existing source rather than attempting to re-ingest duplicate bytes:

```json
{
  "expected_version": 4,
  "permissions": {
    "consent_confirmed": true,
    "allowed_uses": ["voice_analysis"],
    "source_authority": "Record the actual authority for this permission decision"
  }
}
```

Read `GET /api/v1/profiles/{profile}/evidence` to obtain `profile` and `evidence`
from one atomic snapshot. Use that snapshot's `profile.version` as
`expected_version` when editing the permissions it shows. Do not combine a
separate profile read with an older evidence response: a concurrent edit could
otherwise bind stale permissions to a newer version. A concurrent change after
the snapshot is rejected by the update's version check.

The update response contains `evidence`,
`profile_version` and `changed`. A change advances the profile version and appends
`permission_history` with `previous`, `updated`, `changed_at`, `changed_by` and
`profile_version`. The authenticated operator supplies the audit identity; the
request cannot override it. The source ID, text bytes/hash, authorship, context,
reviewed spans, original review and training/held-out split are preserved. An
identical update returns `changed:false` without another audit entry or version
advance. Unknown fields, stale versions and unavailable sources are rejected.

An update may set `allowed_uses:[]` while retaining collection consent. This
retains the canonical original but removes its permitted uses; it does not mean
the source was deleted. Use the separate evidence deletion operation to revoke
collection and remove the source body. Initial ingestion still requires at least
one use.

Deletion removes the source body and every evidence input field except the
permission grant, and keeps the permission audit on the local revocation tombstone: `permission_history`
(omitted when the source was never edited) and `final_permissions`, the grant in
force at deletion. The authorization basis is operator-entered text kept as audit
metadata; anything pasted into it survives deletion. No API reads tombstones yet.
Tombstones written before this change have neither field and their audit cannot be
recovered. The format change is one-way: a binary from before this change cannot
open a store that holds such a tombstone, and rollback is not supported.

Permission changes invalidate existing derived article payloads, evaluations and
exports, and fence in-flight finalization. A late provider response cannot restore
an invalidated article; its metadata receipt remains uncertain. Restoring a use
does not resurrect an old article: prepare a new packet from the current source
version. Evidence consent also does not enable a provider grant, authorize a new
destination, or start a remote operation. The uncomfortable limit remains that
changing local permissions cannot recall bytes already sent to a provider.

## Preview, then dispatch once

Authenticated `GET /api/v1/profiles/{profile}/articles/{article}/composition`
returns availability, reason, current version/revision, provider, requested model,
destination, retention scope, exact request, bound request SHA-256 and latest
attempt metadata. Disabled/ungranted/missing-purpose previews return
`available:false`; ungranted previews reveal no binding details. Cross-profile
and cross-tenant resource access follows the existing authorization boundary.

`POST /api/v1/profiles/{profile}/articles/{article}/compose` takes only:

```json
{
  "expected_version": 4,
  "expected_revision": 0,
  "request_sha256": "replace-with-the-exact-preview-hash",
  "request_id": "one-stable-identifier-for-this-dispatch"
}
```

The hash binds the request and entire server-owned grant, including destination,
model, qualification/authorization records, retention, token cap and HTTP bounds.
The caller cannot override a prompt, endpoint, model or credential in the POST.
The application recomputes the request and rechecks scope/version/permissions
before admission. A changed binding or stale corpus cannot reuse the preview.

The request contains only the article brief, selected original excerpts and
explicit evidence limitations, with fixed composition instructions. It does not
serialize the whole article packet, previous draft, held-out originals, other
profile evidence, evaluations or shared agent history. The request uses `n:1`,
`stream:false`, `tool_choice:"none"`, no tools, `response_format:{"type":"json_object"}`,
`store:false` and a bounded `max_completion_tokens`. HTTP rejects redirects and
proxies and performs no automatic retries. A timeout bounds this client's wait;
it cannot guarantee that the upstream has stopped computing or billing.

The [Chat Completions reference](https://developers.openai.com/api/reference/resources/chat/subresources/completions/methods/create)
defines these request fields. JSON mode is paired with an explicit JSON
instruction, and returned candidate fields are validated independently. The
`store:false` field concerns stored completion use in supported products; it is
not a blanket no-retention guarantee. Each compatible provider requires its own
qualification, including actual tool policy, effective model routing and limits.

## Result and uncertain outcomes

Only one assistant text choice with `finish_reason:"stop"` is accepted. Tool
calls, legacy function calls, refusal, truncated/filtered results, malformed
candidate JSON and model-provided provenance or verification fields are rejected.
The candidate must supply opening, mechanism, conclusion, valid selected-span
citations and a usable artifact description/content/instructions/expected result.

The host sets contribution to `ai_generated`, records the configured provider
label and the model name observed in the response, and labels the artifact
verification `not_run`. These are execution observations, not independently
certified provider identity or human editing. The exact response-body hash is
stored in the metadata receipt; raw peer/error bodies are not stored in transport
replay or error messages. Human voice acceptance remains pending.

Admission stores a durable request ID/hash before dispatch. Repeating the same
request never sends twice. Pending or uncertain work blocks another dispatch,
including after process restart. A successful replay may return the current
article; a failed/unknown result is not automatically retried. After a confirmed
pre-dispatch failure, review the receipt and revise the article before a new
request. Do not use a fresh request ID to evade an uncertain result.

Revocation fences finalization and removes private derived bodies. Metadata-only
attempt history remains so an interrupted request does not disappear. A response
received after invalidation cannot restore the draft. If the caller
disconnects, the server finishes the request on its own and records the outcome. If the
server process stops first, the attempt stays pending and must be treated as
unresolved; the application does not silently redispatch it. That article can then
neither be generated nor replaced by import, so prepare a new packet.

## Verification boundary

`crates/adt-server/tests/composition.rs` exercises the actual server process,
canonical files and HTTP with a deterministic synthetic peer: preview/dispatch,
selected-only payload, evaluation/export, restart/replay, authorization and hash
failures, rejected tool/refusal/truncated results, timeout, caller disconnect and
in-flight revocation.
The permission-edit scenario follows an existing selected source through compose,
evaluate, export, permission removal, restart, restoration and a new explicit
grant check. It also checks audit/source preservation, stale and foreign edits,
deleted-source rejection and permission changes during an in-flight response.
Those tests are phase-boundary checks. No fixture is authentic owner evidence or
an actual LLM response. Generated artifact code is never executed by composition;
artifact usability and voice need their own recorded evaluation.
