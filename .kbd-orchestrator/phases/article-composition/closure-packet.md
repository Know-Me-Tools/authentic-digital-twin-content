# Closure packet — article-composition

Disposition: **CLOSED_SUPERSEDED**
Bound contract: 78d46f05a2b92f180b9f325c6595e4902a462b751b130681ae5625bd968274d6

## Operator decision
article-composition-operator-exit-2026-12-07
Close article-composition on the 2026-12-06 full boundary run. All six adopted scenarios passed on that tree and the code is merged to main at 507bae5. The contract budget cannot be shown to hold: repair attempts exceeded the ceiling of 2 and time, tool-call and no-progress use were never measured, so a PASS closure is not available. The three functionalScope items are recorded as withdrawn because the exit validator requires it; they were delivered, as each destination states. I accept closure on the exercised evidence with the stated limits.

## Exercised
- AC-01 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)
- AC-02 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)
- AC-03 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)
- AC-04 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)
- AC-05 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/browser-integration.log (sha256:40c0a432f38585d867c83cdade69a821cd65fc0331e909a762539c0634b1f751), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)
- AC-06 — PASS; evidence: .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/receipt.json (sha256:e9860d642cac02d324c07c4e3805225dd9e0f98e1a697a3b1f352f6030080bf6), .kbd-orchestrator/phases/article-composition/verification/2026-12-06T14-48-06.462Z/cargo-integration.log (sha256:3006886e914b75d37724a89dc62a3e58e1ce90d32e4134264228f3a98be33c39)

## Withdrawn
- scope Bounded stateless composition request and explicit dispatch → https://github.com/Know-Me-Tools/authentic-digital-twin-content/pull/3
- scope Durable metadata/current-version result integration → https://github.com/Know-Me-Tools/authentic-digital-twin-content/pull/3
- scope Existing admin article evaluation/export path → https://github.com/Know-Me-Tools/authentic-digital-twin-content/pull/3

## Budget accounting
{"class":"unmetered"}

## Limits
- Repair attempts are estimated at 4 against a contract ceiling of 2: two in the October checkpoint, at least one in the permission continuation and one on 2026-12-06.
- Elapsed time, tool calls and no-progress cycles were never measured in any session.
- All collaborators were synthetic. No live provider, private evidence transmission, real generated article or owner voice acceptance is covered.
- Verified on macOS only. Windows and Linux execution and a full accessibility audit were not run.
- AC-05: whether the oracle phrase about permission controls starting unchecked covers the edit form remains an open owner question.
- No test composes on an article that already holds a draft, and no test runs with a credential present.
- The export manifest attaches the last composition attempt, not the attempt bound to the exported draft.
- A server stop during dispatch leaves the attempt pending; only a caller disconnect is covered by the 2026-12-06 fix.
- The original contract text adopted as fdf749ec was lost in the 2026-10-27 reboot; the phase is bound to the re-adopted text 78d46f05.
- The three functionalScope items are labelled withdrawn in this record although they were delivered: implemented, merged to main at 507bae5 through the pull request named as their destination, and exercised by AC-01 to AC-06. The exit validator does not account scope items through exercised scenarios. No successor phase carries them.

Withdrawn work carries no passing verdict. Release authorization requires its own evidence.
