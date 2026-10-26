# Write an article with attributable evidence

The local article workflow prepares evidence and keeps the draft, review and export together. It does not run a language model. Use the portable [article procedure](../skills/authentic-digital-twin-content/references/article-workflow.md) to compose in an authorized writing context, then import the result. Remote UAR execution remains a separate explicit configuration and authorization path.

## Prepare the writing packet

Select the intended profile. Add only authorized evidence with its original source identity, exact text, channel, audience and known time. Review original UTF-8 spans; distinguish the owner's words from quotations, AI output and uncertain attribution. Permit `voice_analysis` and `generation` only when those uses are authorized. Reserve separate samples for `evaluation` with the `held_out` split before extracting voice guidance.

In the article workbench, state the reader's recognizable problem, why it matters, audience/channel, purpose, mechanism to explain and the usable result. Select the evidence deliberately. The packet shows exact excerpts, source hashes/offsets and whether their channel/audience match the article. A directive prompt and a public explanation can express the same preference in different language; mismatch is a reason to inspect coverage, not mechanically imitate the prompt.

The service excludes quoted, generated, unreviewed and held-out material from original training excerpts. A hash also assigned held-out cannot enter the packet. A small corpus remains a planning aid, not a qualified voice profile. The service reports its 2,000-word check and channel diversity; it cannot certify the two-register gate because its evidence schema does not yet record registers. The portable workflow can record that separate review explicitly.

## Compose, import and check

Write an opening in which the reader recognizes a real situation and its stakes. Develop the mechanism in connected prose, explaining unfamiliar terms before relying on them. Finish with relevant production-level code or a concrete artifact that the reader can use immediately. Do not let a repeated rhetorical formula stand in for the author's language.

Import opening, mechanism and conclusion sections with citations. Each citation selects a prepared source span and a claim actually present in its named section. This checks reference integrity; it does not prove that the source supports the claim. Record actual provider/model/tool information only when known. Imported prose is labeled AI-generated or unknown; the service cannot establish human contribution from how it sounds.

Include the artifact itself, how to use it, expected result and verification method/result. A supplied `pass` is an operator report, not a test the service ran. The service never executes supplied commands or code. Missing artifact fields or unrun verification stay visible; neither a complete form nor a citation match earns a production-ready claim.

Evaluation is saved with the imported draft and its hash. It reports structural checks, coverage gaps and descriptive word/sentence measures from eligible, evaluation-permitted held-out originals. It supplies no held-out excerpts. These measures are not a voice-fidelity score. Existing access to original sources means evaluator independence is unverified; human voice acceptance remains pending. Revising the draft changes its hash and replaces the evaluation.

## Export and revise safely

Export returns the current Markdown and provenance manifest, including source citations, draft/corpus hashes and operator-reported artifact verification. Read the limitations before sharing. Export is not publication approval. Review factual claims, source permissions, code/artifact behavior and actual voice with the author.

Adding or revoking evidence advances the profile version. Earlier article packets, drafts and evaluations become invalid; the canonical private payloads are removed and stale export is refused. Prepare a fresh packet from the current sources. Downloaded copies are outside this deletion operation and cannot be recalled automatically.

The uncomfortable limitation is a polished article that cites valid spans yet misrepresents their meaning, sounds unlike its author, or ends in code that has not run. Keep those verdicts separate. The local checks support review; they do not replace it.

See the [service setup](service.md) and [article HTTP/MCP contract](mcp/article-workflow.md). HTTP MCP exposes article metadata only; private packet/draft/evaluation/export bodies use authenticated, no-store REST. No additional launch agent is required.
