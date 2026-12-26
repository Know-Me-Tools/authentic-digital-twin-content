# Status and expected improvements

**Last reviewed:** 2026-12-22, against `main` at `b99137c`.

This page lists what works today, what is known to be wrong, and what is expected
next. It carries no dates or commitments. An item here is not adopted scope: work
starts only when the owner opens a phase or change for it. Shipped changes are in the
[changelog](../CHANGELOG.md).

The uncomfortable point: every service result below comes from synthetic data on one
macOS machine. The project has not yet produced an article with a real model, from
permitted evidence, that the author accepted as sounding like them.

## What works today

| Area | State | Evidence |
|---|---|---|
| Portable authoring skill, Standard v2 | Released as v2.0.0; later additions are unreleased | [Changelog](../CHANGELOG.md) |
| Tier 2 and Tier 3 worked examples | Approved by Travis James on 2026-12-07 | [Worked examples](../skills/authentic-digital-twin-content/docs/worked-examples/README.md) |
| Local multi-profile service, article workflow and optional composition | Merged; unreleased | Full local run on 2026-12-06, macOS: [receipt](../.kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json) |
| Specialist team bundle, installer and hooks | Merged; unreleased | [CI](https://github.com/Know-Me-Tools/authentic-digital-twin-content/actions/workflows/portable-tooling.yml) on Windows, macOS and Linux with Node 22 and 24 |

CI covers the hooks, the installer and bundle consistency. It does not build or test
the Rust service or the admin.

## Known defects

| Defect | Effect | Source |
|---|---|---|
| A remote operation has one lifetime limit of 256 commands, shared by uploads, status reads and cleanup | A large upload that stays pending through several reconciliations can reach the limit, after which cleanup of the uploaded evidence is refused | Open review comment on [pull request 3](https://github.com/Know-Me-Tools/authentic-digital-twin-content/pull/3); EdgeQuake operations reuse commands and avoid it; for the others the limit is still in `crates/adt-core/src/external.rs`. Not reproduced by a test |
| An inconclusive memory read is recorded as `uncertain` and never superseded | A later exact match may not restore the operation to completed | Open review comment on [pull request 3](https://github.com/Know-Me-Tools/authentic-digital-twin-content/pull/3); the check is still in place. Not reproduced by a test |
| Article export attaches the latest composition attempt, not the one that produced the exported draft | After a manual revision, the receipt in the manifest can describe a different draft | [Phase verification](../.kbd-orchestrator/phases/article-composition/verification.md) |
| A server stop during a composition request leaves the attempt pending | That article can no longer be generated or replaced by import; a new packet is needed. A caller disconnect no longer has this effect | [Phase verification](../.kbd-orchestrator/phases/article-composition/verification.md) |
| Artifact verification set to `not_run` by the service is labelled operator-reported | The export misstates who recorded the value | [Phase verification](../.kbd-orchestrator/phases/article-composition/verification.md) |
| A nested `.DS_Store` file makes the team installer stop with "Authoring package inventory differs from its manifest" | The installer fails on a macOS copy of the skill that was opened in Finder. A clean checkout installs correctly. Workaround: remove the `.DS_Store` files | Observed 2026-12-22 |

## Expected improvements

### Service reliability

- Fix the defects above, each with a test that fails first.
- Limit permission history, which currently grows without a bound inside the 64 MiB
  store.
- Warn at the point of entry that authorization-basis text survives source deletion.
- Check whether remote-operation records and invalidated articles keep any non-text
  fields of a deleted source. This is currently unknown.

### Test coverage

- Compose on an article that already holds a draft, and confirm the draft is not sent.
- Compose with a credential present, and confirm it never reaches stored metadata.
- Reject invented provenance fields over HTTP. The code rejects them; no test does.
- Inspect stored state after invalidating an installed composed draft.
- Open a store actually written by the version before permission history existed.

### Platforms and accessibility

- Add the Rust workspace, the admin build and the browser tests to CI.
- Run the service on Windows and Linux.
- Complete an accessibility audit: screen reader, measured contrast, 200% zoom, forced
  colors and a full keyboard-only pass.

### Live integrations

Each needs a verified destination and the owner's explicit permission first.

- Qualify one real composition endpoint and record its retention terms.
- Verify the UAR, SurrealDB 4.x and EdgeQuake clients against running instances.
- Enable generation on a UAR instance that advertises team execution. The inspected
  1.4.0-rc.7 instance does not.
- Produce one article from approved evidence, run its artifact, and record the
  author's verdict on voice.

Not built: automatic account ingestion, semantic retrieval, a production identity
provider and multi-process hosting.

### Skill and author substrate

- Record writing registers in the service's evidence format, so it can check the
  two-register gate instead of reporting it as unverified.
- Use one name for the short-form register. The Travis substrate says "Short-Form
  Social"; the generic references still say "ultra-short".
- Test the Travis substrate against held-out writing.
- Review the shadow-pattern warnings after 20 or more Tier 1 outputs.
- Add a sample email to an external champion, the one correspondence register still
  missing.

### Release and housekeeping

- Cut a release for the unreleased work, and align the version numbers. The skill
  reports 2.0.0, while `plugin.json` and `marketplace.json` still report 1.0.0 and the
  marketplace description still says Standard v1.
- Refresh the six installed copies of the skill in this repository. They predate the
  article workflow and profile onboarding references.
- Correct the `tooling_direction` entry in `versions.toml`, which says no Rust runtime
  exists. Agents may not edit that file.
- Tick the completed `article-composition` tasks, then archive that change and
  `portable-agent-teams`. Until then, the main OpenSpec specs omit composition.

## Decisions for the owner

1. Must permission controls start unchecked when editing an existing source, or only
   when adding one? The edit form currently shows the source's present permissions.
2. Which version number should the next release carry?
3. Which live destination, if any, should be qualified first?
