# Durable profile and evidence application service

## Local article workflow

`prepare_article` creates a private writing packet from explicitly selected,
reviewed human-original training spans with both `voice_analysis` and `generation`
permission. Exact source IDs, hashes, UTF-8 offsets and channel/audience match
reasons remain visible. Held-out duplicate hashes are excluded. The 2,000-word
gate counts unique eligible corpus content; distinct channels are descriptive,
not proof of two writing registers. Inadequate evidence permits a planning packet
with warnings, never a qualified voice claim.

`submit_article_draft` imports structured opening, mechanism and conclusion text,
source-span citations, generated/unknown contribution provenance and a usable
artifact record. It checks expected profile version and article revision before
replacing the draft and evaluation atomically. A citation must point to an exact
prepared span and a claim occurring in its named section; this is reference
integrity, not factual entailment. Provider/model/tool and artifact verification
are caller assertions. No artifact command or code is executed.

An optional host composition request uses the same draft path. The core records a
durable attempt before dispatch, refuses a second dispatch while an attempt is pending
or uncertain, and clears private content but keeps attempt metadata when the corpus
changes. See [bounded composition](../../docs/storage/composition.md).

`article_evaluation` reads the evaluation saved at import. Only reviewed original
held-out evidence explicitly permitted for `evaluation` contributes descriptive
word/sentence metrics. It returns IDs/hashes and metrics, never held-out excerpts.
Human voice acceptance and evaluator independence remain pending/unverified.
`export_article` returns Markdown and a provenance manifest; it never injects
held-out or selected source text into the draft. Authorized exported copies cannot
be recalled by later local deletion.

`list_articles` and `article_metadata` expose only safe metadata, including an
invalidated status. Current private packet/evaluation/export operations refuse
stale corpus versions. Every corpus change atomically removes earlier article
briefs, excerpts, drafts and evaluations from the canonical snapshot. Independent
active evidence stays canonical. A serde-default article map preserves loading
of old snapshots; no remote system or credential is needed.

The uncomfortable limitation is that a structurally complete imported draft can
still be false, generic or unusable. Descriptive checks do not establish authentic
voice or production readiness. The full service integration boundary must verify
the public REST/MCP/browser path; core fixtures alone do not certify completion.

`Store` is a synchronous, cloneable host application service. The Axum host owns
authentication and calls it with a verified `Principal`; every operation also
checks tenant and profile scope. `"*"` is an explicit tenant-admin profile grant.
Creating a profile requires that grant and `can_create_profiles`. IDs never form
filesystem paths. There is no default author, model invocation or remote client.

`Store::open` requires an explicit absolute data root. `open_with_projections`
additionally accepts non-secret target labels for pending deletion receipts.
Neither constructor reads credential variables or contacts a service. Configure
the data root outside any distributable skill or public repository.
New Unix directories/files are created with owner-only modes; existing directory
permissions are not changed. Windows access control is the operator's responsibility.

The store locks `.writer.lock` for its full shared lifetime. Each transaction
validates a candidate state, writes and flushes `.state.pending`, then atomically
replaces `state.json`. Unix also flushes the directory. Interrupted pending files
are discarded on open. A storage I/O failure fences that Store until it is
reopened, because a failed directory flush may follow a successful replacement.
Pre-write capacity validation leaves the current state readable and deletable;
only storage failures fence the Store for reopen/reconciliation.
The store holds at most 64 MiB serialized state; individual evidence is limited
to 1 MiB. This bounded snapshot store is a local first slice, not a large-corpus
database implementation.

Evidence preserves exact UTF-8 text and SHA-256. A source/content duplicate
returns the existing record only when all review, provenance and consent fields
also match; differing metadata conflicts. Changed text produces a new record.
Held-out and unreviewed text count zero. Confirmed, content-hash-anchored reviewed
human-original spans count whitespace-separated words only when `voice_analysis`
is permitted. Identical content hashes earn credit at most once per profile
inventory, even when separate source IDs preserve distinct export provenance.
The first eligible record in stable lexicographic evidence-ID order supplies
the count; differently attributed reviews are not combined. Other copies remain
visible with zero credited words. This conservative rule can undercount when
duplicate reviews differ and is not a resolution of their authorship dispute.
If any active record with that content hash is held out, every copy earns zero
training credit until the cross-split conflict is resolved. Changing source IDs
cannot convert held-out content into training evidence.
Review stamps record the authenticated caller's assertion, not
independent proof of human authorship. `Evidence::metadata()` deliberately omits
all source text and free-form provenance fields for transport replay.

Deleting evidence removes its payload from the next canonical snapshot. The
tombstone retains generated IDs, digest, actor, time, version, cleanup status, the
permission history and the final permission grant. The grant includes the
operator-entered authorization basis, so any source text pasted there survives
deletion. No other evidence input field is kept. Every corpus change invalidates prior jobs and removes their inventories.
Configured projections remain `pending_not_dispatched`; this crate cannot certify
remote erasure. No append log, revision file or backup stores the removed body.
Filesystem snapshots, operating-system caches and physical-media erasure are
outside this application's deletion guarantee.

Rebuild admission is durable and deduplicates a queued/running job for the same
profile version. `run_rebuild` uses the same public `start_rebuild` and
`complete_rebuild` host operations that a scheduled worker can call. The first
returns an opaque, nonserializable work item with authorized captured inputs;
the second consumes that item and reauthorizes before publication. It claims
queued work, durably records running state,
calculates a local eligibility inventory, and checks corpus version before
publishing. It does not create a semantic graph or certify voice acceptance.
On restart, interrupted running jobs become blocked; queued jobs remain queued
for the authenticated host's dispatcher. Events have monotonic per-job cursors
and contain metadata only.

The uncomfortable failure is reporting a successful deletion while a remote
projection or backup still holds the source. Local receipts therefore state
their scope and retain pending external cleanup instead of claiming global
erasure. The directory must be operator-controlled: static symlink checks reject
unexpected links, but they do not isolate this service from an attacker who can
replace the directory concurrently with the service account.

`tests/store_flow.rs` exercises the public application service with real temporary
filesystem storage, scoped principals, restarts, revocation and mixed provenance.
The integrator runs it at the completed workspace boundary. Windows directory
power-loss durability and native Windows/Linux execution remain unverified until
those systems run the acceptance suite.

## External-operation host boundary

`admit_external` records a scoped operation and captures only reviewed
human-original training spans, with original/projected hashes and byte offsets.
UAR upload and memory projection require both `remote_projection` and
`remote_embedding`; generation requires `generation`, `remote_projection` and
`remote_retention`. Any active held-out duplicate hash blocks projection. The
host supplies the non-secret `HostBinding` from trusted configuration; request
JSON cannot select destinations. Shared team/KB or namespace/database identities
across profiles are rejected, including previously invalidated mappings.

`external_work` exposes current source-bearing work only to the authenticated
host. Retrieved context must be an exact excerpt of a selected projection and
must reference a completed, current, same-profile upload document mapping.
Unknown mappings and quoted/AI text fail. `cache_external_context` freezes that
context before task admission. `prepare_external_command` allocates an immutable
command ID, invokes the host's pure body builder with that ID, and records exact
request bytes plus a digest. The body builder must not make network calls, read
credentials or embed authorization headers. `claim_external_command` durably
marks dispatch before returning the bytes once. A repeated claim fails.

After process interruption, dispatching commands become uncertain. Neither the
core nor the host may blindly replay them. A verified scoped remote observation
can reconcile the original command; new metadata-only reads may inspect known
correlations. An uncertain operation cannot create a replacement write command
under another key. UAR task creation uses an existing team; this API does not
install teams or orchestrators.

Every corpus version change atomically clears affected private projections,
instruction, retrieved context, command bodies and generated result. Metadata
retains source/command/result digests and cleanup correlations. Late replies may
add verified remote IDs needed for cleanup, but cannot restore stale results or
permit source-bearing replay. Metadata-only cleanup remains possible after
revocation: reconciliation bodies accept bound IDs/revisions, empty bytes, or
the fixed cancellation reason `Evidence authorization revoked`; arbitrary
source-bearing reasons and fields are rejected.

`observe_external` accepts typed outcomes, never arbitrary upstream error text.
Per-target deletion/cancellation receipts do not certify global erasure. UAR
task history remains explicitly retained or potentially retained once a task
write is dispatched. `external_result` returns only a current completed output,
labeled AI-generated with unknown provider/model preserved as unknown. Its
operation ID links to the selected source hashes and projection offsets.
Cleanup confirmation is derived on every lifecycle event and reconciled on
restart. It remains false while any potentially accepted source write is
dispatching, uncertain or lacks its remote cleanup identity. A late mapping
requires its own deletion/cancellation receipt. Repeating cleanup preserves
confirmed receipts and recomputes the same answer rather than resetting it.
Attempt correlations retain immutable observed member/run identities and an
allowlisted accounting state (`reserved-unknown`, `settled`, or `unknown`).
Successful content does not imply settled accounting. Missing legacy identity
fields remain unknown; the host must not publish results from unchecked attempts.

External operations share the one private snapshot and its atomic replacement
boundary. The additive snapshot field defaults empty for existing schema-1
stores. `tests/external_flow.rs` exercises real files, restart uncertainty,
immutable command claims, scope/consent checks, mapped retrieval, generated
results and revocation scans that also decode stored byte arrays. These are core
acceptance scenarios; outbound-client and deployed-runtime compatibility require
the host's separate integration receipts.
