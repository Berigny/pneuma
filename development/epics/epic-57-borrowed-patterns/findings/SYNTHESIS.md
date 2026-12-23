# Evidence for Epic 57

The third audit (2026-12-23, section 2) compares pneuma with zetl, a wiki tool for agents, and its rule engine. It finds no shared number theory: that tool links pages in a graph, searches their text, matches near-copies with a 64-bit fingerprint and reasons over rules written in the pages. The audit reports its licence as AGPL-3.0, which pneuma's Apache-2.0 code cannot take in. E57-T01 confirms the licence, and every spike is written from public descriptions without reading its source.

Three patterns are worth a spike, and one is a question for the owner:

- **A fingerprint as a similarity fallback.** 64 bits counted from a record's keyed term ids: 400,000 bytes for 50,000 records, against about 470 MB for the lead similarity model ([design](../../../../docs/design.md), section 7). The audit's trials found 88% of near-copies with none falsely matched, on records of 40 terms it generated.
- **What a record still needs for its next grade.** A ticket's grade already says what would raise it ([initiation](../../../INITIATION.md)). A record's `why` says what holds and what would overturn it, not what is missing.
- **A formal second check of the rule engine.** The engine has a Python reference, the Rust crate, vectors, 2,000 random rule sets and mutants. A formal model would be a third reading of a part of it.
- **A build without the similarity model.** The design ships the model inside the app. Whether a build may leave it out is the owner's, and E28's to build.

One thing is not on offer. The other tool's engine lets an unresolved conflict drop the rules that attack it. pneuma's reports the conflict as undecided and passes that on ([reason contract](../../../../docs/contracts/reason.md)), which is what keeps a tainted record from supporting anything. Caching by content hash and a flat layout, which the audit also notes, are already the direction of Epic 48 and E09-T07.

[Roadmap disposition](../../../roadmap.md#0b-work-from-the-third-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

Code or a dependency comes from the other tool, a fingerprint admits a hit, reaches a rule or groups records into a tree, an explanation changes a grade, or the rule engine drops an unresolved conflict. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check the owner's decision, that no file or dependency comes from the other tool, that nothing but `inferred[]` reads a fingerprint, and that grades and the rule engine's results are byte-equal with each spike present. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
