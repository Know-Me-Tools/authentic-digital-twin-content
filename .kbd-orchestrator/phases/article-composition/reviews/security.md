**PASS — no blocking security findings in the inspected composition implementation.** This is a static review, not integration certification.

Evidence traced:

- Exact tenant/subject/profile grant and disabled gate: [composition.rs](/tmp/adt-multi-profile-service/crates/adt-server/src/composition.rs:169).
- Request binding and durable admission precede credential resolution: [composition.rs](/tmp/adt-multi-profile-service/crates/adt-server/src/composition.rs:253).
- Used IDs, pending/uncertain attempts, and revision fencing prevent redispatch: [article.rs](/tmp/adt-multi-profile-service/crates/adt-core/src/article.rs:459).
- Selected-source eligibility excludes foreign, revoked and held-out evidence: [article.rs](/tmp/adt-multi-profile-service/crates/adt-core/src/article.rs:748).
- Result installation rechecks current authority, permissions and revision; AI provenance and `NotRun` are enforced: [article.rs](/tmp/adt-multi-profile-service/crates/adt-core/src/article.rs:526).
- Refusal, truncation and tool/function output are rejected: [composition.rs](/tmp/adt-multi-profile-service/crates/adt-adapters/src/composition.rs:40).
- MCP article operations return metadata only: [mcp.rs](/tmp/adt-multi-profile-service/crates/adt-server/src/mcp.rs:73).
- UI dispatch uses a stable request identity and status checks without automatic resend: [ArticleWorkbench.tsx](/tmp/adt-multi-profile-service/apps/admin/src/ArticleWorkbench.tsx:114).

Changed files: none. Added guards or unrequested work: none. Read-only `git diff`, `rg`, and numbered source inspections completed. No tests, builds, network calls, services, private corpus access, or external reflection ran.

Remaining limitation: runtime behavior awaits the root’s integration gate. `prometheus kbd status --json` in `/tmp/adt-multi-profile-service` failed with `I/O error: Operation not permitted (os error 1)`; canonical status remains unverified. No escalation was attempted.
