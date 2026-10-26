# Durable profile and evidence application service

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
tombstone retains only generated IDs, digest, actor, time, version and cleanup
status. Every corpus change invalidates prior jobs and removes their inventories.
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
