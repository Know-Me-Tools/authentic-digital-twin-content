# Local composition delivery — acceptance blocked

The implemented slice is reviewable and locally verified with synthetic data. It does not complete AC05 existing-source permission editing and is not a fresh real-model article.

## Changed production and acceptance files

- `crates/adt-core/src/article.rs`
- `crates/adt-core/tests/composition.rs`
- `crates/adt-adapters/src/composition.rs`
- `crates/adt-adapters/src/lib.rs`
- `crates/adt-server/src/composition.rs`
- `crates/adt-server/src/config.rs`
- `crates/adt-server/src/lib.rs`
- `crates/adt-server/src/rest.rs`
- `crates/adt-server/tests/composition.rs`
- `apps/admin/src/ArticleWorkbench.tsx`
- `apps/admin/src/EvidenceForm.tsx`
- `apps/admin/src/api.mts`
- `apps/admin/src/article-types.mts`
- `apps/admin/src/style.css`
- `apps/admin/SURFACE.md`
- `tests/service/composition-browser.test.mjs`
- `docs/storage/composition.md`
- `docs/article-writing.md`
- `docs/mcp/article-workflow.md`

Core files implement durable scoped attempts and draft/evaluation/export integration. Adapter/server files implement bounded stateless composition and disabled exact-profile configuration. Admin files implement preview, explicit dispatch, status and intake consent choices. Test files exercise actual Store/files, Axum/HTTP and React/browser paths with synthetic fixtures. Operator/API docs explain permissions, configuration and honest limits. Built admin assets were regenerated from those sources. OpenSpec, KBD projections/reports and append-only learning records retain planning and verification history. The full changed-file inventory is recorded in the preservation receipt and Git commit.

## Verification and scope

See [verification.md](verification.md), [VLBV scenarios](verification/vlbv-scenarios.md), [independent acceptance](reviews/acceptance.md), [security review](reviews/security.md), and [reflection](reflection.md). The final sequential application scenarios and browser scenario passed; original failures are retained. AC05 remains FAIL.

Nothing outside the authorized composition, tests, documentation and workflow records was added. No new dependencies, raw private fixtures, shared-service changes or private inference were introduced. Guards protect scoped authorization, source-use permission, held-out isolation, stale/revoked results, uncertain redispatch, credential timing and untrusted model output.

Real provider behavior/retention, authorized private generation, actual article/usable-artifact quality, owner voice acceptance, Windows/Linux and comprehensive accessibility remain unverified. Intake-only permission controls do not meet editing existing permissions; this is the concrete local blocker.
