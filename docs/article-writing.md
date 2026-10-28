# Write an article with attributable evidence

The article workflow prepares evidence and keeps composition, draft review and export together. Composition is disabled by default. You can import a draft from an authorized writing context, or use the optional [stateless composition integration](storage/composition.md) after an operator has qualified and authorized its exact destination for the selected profile. Remote UAR team execution remains a separate configuration and authorization path.

## Prepare the writing packet

Select the intended profile. Add only authorized evidence with its original source identity, exact text, channel, audience and known time. Review original UTF-8 spans; distinguish the owner's words from quotations, AI output and uncertain attribution. Permit `voice_analysis` and `generation` only when those uses are authorized. Reserve separate samples for `evaluation` with the `held_out` split before extracting voice guidance.

In the article workbench, state the reader's recognizable problem, why it matters, audience/channel, purpose, mechanism to explain and the usable result. Select the evidence deliberately. The packet shows exact excerpts, source hashes/offsets and whether their channel/audience match the article. A directive prompt and a public explanation can express the same preference in different language; mismatch is a reason to inspect coverage, not mechanically imitate the prompt.

The service excludes quoted, generated, unreviewed and held-out material from original training excerpts. A hash also assigned held-out cannot enter the packet. A small corpus remains a planning aid, not a qualified voice profile. The service reports its 2,000-word check and channel diversity; it cannot certify the two-register gate because its evidence schema does not yet record registers. The portable workflow can record that separate review explicitly.

## Compose, import and check

Write an opening in which the reader recognizes a real situation and its stakes. Develop the mechanism in connected prose, explaining unfamiliar terms before relying on them. Finish with relevant production-level code or a concrete artifact that the reader can use immediately. Do not let a repeated rhetorical formula stand in for the author's language.

For service composition, inspect the destination, model, retention scope and exact request preview before selecting Generate once. The host supplies only the article brief and selected original excerpts; it does not retrieve a knowledge base, open a conversation or execute model tools. Selected sources need explicit `external_generation` and `remote_retention` permissions in addition to their local permissions, and a destination-specific operator grant is still required. Availability or a permission checkbox alone does not authorize transmission. Existing shared agents and launch services are not changed by this feature.

A successful composition creates an AI-generated draft with artifact verification set to `not_run`. The attempt receipt binds the request and response hashes to the profile, article revision and resulting draft. It records what the host observed; it does not certify a provider's internal behavior or retention policy. A pending or uncertain attempt cannot be retried automatically, even after restart. Inspect its receipt before taking further action. Source revocation prevents an in-flight result from becoming a current draft; it cannot recall text already received by a provider.

For manual composition, import opening, mechanism and conclusion sections with citations. Each citation selects a prepared source span and a claim actually present in its named section. This checks reference integrity; it does not prove that the source supports the claim. Record actual provider/model/tool information only when known. Imported prose is labeled AI-generated or unknown; the service cannot establish human contribution from how it sounds.

Include the artifact itself, how to use it, expected result and verification method/result. A supplied `pass` is an operator report, not a test the service ran. The service never executes supplied commands or code. Missing artifact fields or unrun verification stay visible; neither a complete form nor a citation match earns a production-ready claim.

Evaluation is saved with the imported draft and its hash. It reports structural checks, coverage gaps and descriptive word/sentence measures from eligible, evaluation-permitted held-out originals. It supplies no held-out excerpts. These measures are not a voice-fidelity score. Existing access to original sources means evaluator independence is unverified; human voice acceptance remains pending. Revising the draft changes its hash and replaces the evaluation.

## Export and revise safely

Export returns the current Markdown and provenance manifest, including source citations, draft/corpus hashes and operator-reported artifact verification. Read the limitations before sharing. Export is not publication approval. Review factual claims, source permissions, code/artifact behavior and actual voice with the author.

Use **Edit permissions** on an existing source to change its permitted uses or authorization basis. Review the current values and explicitly confirm the new scope before saving. An empty set withdraws all uses while retaining the authorized source record; use **Remove** if collection consent itself has been withdrawn. Permission editing preserves source text, identity, hash, authorship, reviewed passages and held-out assignment. Its history records the previous and updated permissions, operator, time and corpus revision. It does not create or change a destination grant.

Adding, changing permissions on, or revoking evidence advances the profile version. Earlier article packets, drafts and evaluations become invalid; the canonical private payloads are removed and stale export is refused. A concurrent edit requires refreshing and reviewing the current permissions before another save. Saving unchanged permissions does not advance the version. Metadata-only composition attempt receipts remain so an unresolved request is not mistaken for an unattempted one. Prepare a fresh packet from the current sources, even after restoring permissions. Downloaded and provider-retained copies are outside this local operation and cannot be recalled automatically.

The uncomfortable limitation is a polished article that cites valid spans yet misrepresents their meaning, sounds unlike its author, or ends in code that has not run. Keep those verdicts separate. The local checks support review; they do not replace it.

See the [service setup](service.md) and [article HTTP/MCP contract](mcp/article-workflow.md). HTTP MCP exposes article metadata only; private packet/draft/evaluation/export bodies use authenticated, no-store REST. No additional launch agent is required.
