# Independent review of the memory checks

The four [contract](../epic-58.contract.yaml) findings are reproducible within the scripted cases. I found no reason to block that handoff under [CLAIM-58-01](../claim-register.yaml). The cases leave the live client, fact service and release decisions open.

## Evidence checked

I compared the records open at `8d2e896` with the five engineering Results, the changes at `1261cacb0d354d25944f57916d1583dabcbf5326` and the raw reports from [CI run 51511999141](https://github.com/Berigny/pneuma/actions/runs/51511999141), attempt 1. All 32 artifact hashes across 28 distinct files matched the Git blobs. All three report hashes matched. Each of the 41 cited test ids had an `ok` result under a successful command in its named job.

The coordinator verified the run head, outcome and archive digests. The reports identify the pull request merge revision `4f2ff8df`, as [the record procedure](../../../ticket-records.md) allows. This review used the reported runs. I did not repeat the builds or count local checks as evidence.

| Record | File pins | Named cases checked |
|---|---:|---|
| [E58-T01](../tickets/E58-T01-capture-custody.md) | 9 | Four `capture_custody` cases and the signed entry round trip in `macos` |
| [E58-T02](../tickets/E58-T02-taint-paths.md) | 5 | Three `taint_paths` cases in `macos` and the seed 2 case in `vectors` |
| [E58-T03](../tickets/E58-T03-fact-support.md) | 3 | Eight `prompt_pairs::fact_support` cases in `vectors` |
| [E58-T04](../tickets/E58-T04-audit-and-conflict.md) | 6 | Eight `LaterAudit` cases in `vectors`, two depth cases and the pair conflict in `rust` |
| [E44-T06](../../epic-44-replay-and-admission/tickets/E44-T06-vector-crosswalk.md) | 9 | Seven `FirstAudit` cases in `vectors` and six walk, code, grade, rule and depth cases in `rust` |

## Findings and receiving reviewers

- **[Capture](01-capture.md) → E24 and E49.** The adapter marks new deliveries with a stable session and turn. Restart and shared retries leave the log position unchanged. A second turn with the same text and an edit in one drain survive. The tests check client attribution, private scope and refusal after withdrawal. E24 must check device attribution and replay after erasure separately. Finish open chats and upgrade all readers together. Old entries and missing ids still depend on filenames. E49-T04 owns the live observation.
- **[Source history](02-taint.md) → E47, E24, E26, E14 and E15.** Probe `p00006` exposes two scripted outside reads and one label. The reader shows the hook label and omits the unmatched paste from recall while allowing direct access. In a separate admission call only the card earns links. Its display hash leaves tool history unknown. E47 retains the probe. E24 and E26 must establish host reporting. E14 and E15 must check receipt and propagation in a fresh session. The proposed source check supplies history in the test. Automatic citation writes, similarity and the brief remain untested.
- **[Fact support](03-facts.md) → E52.** Matching bytes can occur in a denial, quotation or correction. The fixture grammar rejects those and wrong relationships. Current withdrawal and erasure hide the earlier answer across replay. Changing arrival order can change earlier answers. E52-T02 and T03 still need to derive and replay claims from sources. T07 owns the held-out comparison. T08 needs a replayable transcript witness and prompt withdrawal before serving prompts.
- **[Later examples](04-audit.md) → E55, E56 and E57.** The table has 17 distinct dispositions. E55 receives six reference step cases. Rust's `t17_steps_vectors` directly covers the first five. BT-V6 has a reference step check and separate Rust depth coverage. E56 must retain the group-size assumption and missing refinement maps. E57 has two printed distances without the input word sets. Both rule versions in Python and Rust hold the winner beside an undecided sibling and admit only the requested winner. E57-T04 retains the separate solver decision.
- **[First examples](../../epic-44-replay-and-admission/findings/03-cases.md) → E44 and E46.** The separate 17 dispositions agree with the checked fixtures. The exhaustive Rust depth comparison passed in release and was ignored in debug. The proposed grade needs a cap. Guarded admission depends on held trust in both versions. E46 retains the experimental ranking and zero-vote policy.

The table checks enforce unique ids and existing test names. Review the text against the fixtures on each change. The [roadmap](../../../roadmap.md#0b-work-from-the-third-audit) records why the third report is absent. I checked all 17 later ids and their dispositions against the external report. The weighted result assumes the displayed denominators are group sizes. The report omits the two maps and the full word sets, so the violation counts and fingerprint generation remain unverified.

## When to reopen

Block the handoff if a stable retry adds a turn, an intentional repeat disappears, a writer or scope changes, or a withdrawn source reaches a reader. Reopen for missing history treated as trust, an unsupported fact, a changed answer on identical replay, a lost conflict or admission of the tied sibling. A changed pin, missing case, unexplained divergence or claim beyond a tested limit also requires fresh evidence at the receiving revision.
