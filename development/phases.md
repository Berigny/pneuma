# Pneuma build phases

2026-12-08

## What the plan answers

Which work comes next, what must hold before it starts, and what shows it is done. Design section 10 sets the phases: phase 0, a macOS first slice, then phases 2 to 5. The foundation plan builds the Linux, synthetic-data half of phase 0 in milestones F0 to F11, with 66 steps and four gates. This folder turns them into epics, each with a contract, a Hence plan, a claim register, findings and tickets: one epic per milestone, except F3, which is split into Epics 04 to 06 along the chunks it was built and reviewed in. [Design section 10](../docs/design.md) · [Foundation sections 7 and 8](../docs/foundation.md) · [Foundation steps](../docs/foundation-steps.json)

**Why it matters.** `pneuma/0` is hashed into every record id, and every grade must replay from the log, so a rule found wrong after the first vault is costly. The gates stop wider work when a design assumption fails, and each epic's claims say what would overturn them. [Foundation 7.2 and 7.3](../docs/foundation.md) · [Decisions](../docs/decisions.md)

**Why now.** F0 to F2 are done and pushed, gate A holds, and F3 is near its end. The owner's Mac is next: it runs Hence on these plans, records the work already done, and runs the phase 0 checks that need a Mac, real clients or a person. Their results decide the first slice's capture paths, similarity model and idle-pass settings. [Foundation 8.1 and 11](../docs/foundation.md) · [Backfill](backfill.md)

## Phases and their epics

| Phase | Epics | Exit check |
|---|---|---|
| Phase 0 · Decisions, foundation and checks | 01 to 09 and 13 to 17 (the foundation, F0 to F11); 18 to 22 (the Mac, real clients and labelling) | Gate D holds ([E17-T99](epics/epic-17-freeze-and-hardening/tickets/E17-T99-finalise.md)), every foundation MVP check CI can run passes on both log kinds, and Epics 18 to 22 have recorded results and owner decisions for capture paths, idle-pass settings, the similarity model and quote limits. |
| First slice · macOS app | 23 to 29 | Every MVP check (a) to (y) passes on the real app, or the owner has recorded why one does not ([E29-T99](epics/epic-29-first-slice-acceptance/tickets/E29-T99-finalise.md)). |
| Phase 2 · Categories, clients and platforms | 30 to 33 (outline) | Epics 30 to 33 accepted. |
| Phase 3 · Kinds and subject walks | 34 (front-loaded; design and contracts active), 40 (follow-on outline), 41 (external ontology modules) | Epic 34 replays an original and revised subject result. Epic 40 adds checked joins, shared vocabulary and offline replay across three kinds. |
| Accounts · Before the first hosted part | 35 and 36 (outline) | Epics 35 and 36 accepted before any hosted part ships. |
| Phase 4 · Capture-card relay | 37 (outline) | Epic 37 accepted. |
| Phase 5 · Sync, signing and the other hosted parts | 38 and 39 (outline) | Epics 38 and 39 accepted. |

**Phase 0.** Design 10's phase 0 locks the rules every record depends on and runs spikes. The decisions are locked: design v3 was accepted on 2026-12-05, and the name and profile ids were fixed on 2026-12-06. The codes-and-walks spike is done (334d092 to 8882a2d). The foundation builds the Linux, synthetic-data half of phase 0 (foundation 8.1). Epics 18 to 22 hold the half that needs the owner's Mac, real clients or a person (foundation 8.1, "What stays outside", and section 11); they gate the first slice's capture paths, similarity model and idle-pass settings.

**First slice.** macOS, one signed binary, one ingester, the MCP server, keychain keys, the capture paths whose phase 0 tests passed, a viewer whose only changes are place claims, retractions and erasure, and the real similarity model. It adds what foundation section 11 defers, with no account and no network (auth.md section 2). [Epic 29](epics/epic-29-first-slice-acceptance/README.md) runs MVP checks (a) to (y) on the real app.

**Phase 2.** Model-proposed pairs and trios with the eligibility, distinctness suggestion and reasoned-rule sets; Codex, Cursor and Gemini CLI; claude.ai, ChatGPT and audit-log imports; Windows and Linux; a Markdown mirror; similarity-proposed links; and hints to models only if a test shows models use them. Decay and counting recalibration by replay (design 12, items 1 and 2) sit here too.

**Phase 3.** Kinds nested in open categories, shared-kind links, subject walks driven by the goal of the turn, and inline record cards with subject status. [Epic 34](epics/epic-34-kinds/README.md) replays the warranted and revised traces offline. Its follow-on, [Epic 40](epics/epic-40-shared-vocabularies/README.md), shares vocabulary and entity references across an obligation, a software implementation and a design-system pattern. [Epic 41](epics/epic-41-external-ontologies/README.md) lets pinned external ontology modules, curated mappings and outside tools' reports take part, without a rival class hierarchy, an outside program in the app or the network. [Epic 42](epics/epic-42-plan-with-own-logic/README.md) plans the project with its own logic: every epic plan runs on pneuma's rule engine beside Hence, and each ticket is walked as a subject whose status the engine derives.

**Accounts.** Accounts arrive with the first hosted part: the phase 4 relay if it is hosted, or phase 5 sync (auth.md, "Short answer"). docs/decisions.md (2026-12-06) names sync, sharing and remote MCP as the hosted parts that bring sign-in. Design 10 has no accounts phase, so release 1 and passkeys sit here, before phases 4 and 5. AGENTS.md's account rules hold from the first line, each with a test.

**Phase 4.** A relay for capture cards in claude.ai and ChatGPT. Accounts come with it if it is hosted.

**Phase 5.** Sync with a merge rule for claims made on different machines, external checkpoint signing and key rotation (design 10). Sharing and remote MCP, which design 10 places in no phase, sit with sync as the other hosted parts that bring sign-in.

Phases 2, 4 and 5 and the accounts are outlines. Phase 3 specifies the subject walk and its acceptance checks. Epic numbers 10 to 12 are not used: their ticket ids would match terms of design section 2's table, which the leak scan refuses.

## Gates

Each gate is a claim in its epic's claim register, and its result is a fact in the epic's closure rule. The "Otherwise" column is foundation 7.2's.

| Gate | When | Epic and claim | Holds if | Otherwise | Status |
|---|---|---|---|---|---|
| A | End of F1 | [E02-T06](epics/epic-02-rule-engine/tickets/E02-T06-draft-rule-sets-and-gate-a.md), CLAIM-02-01 | Each first-slice decision is written as a rule set that passes removal and shuffle, with no recursion inside a run and no status set by plain code beside it | That decision moves to plain code, and design 9's table is amended with the owner before F3.3a | Holds: recorded on 2026-12-06 and rechecked after five audits, the last at 2eb0ba7 ([decisions](../docs/decisions.md)) |
| B | End of F5 | [E08-T05](epics/epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md), CLAIM-08-01 | With erasures interleaved in every scripted session, replay from logged check facts gives the written grades; byte re-checks report `erased` for tombstoned records and `blob-altered` or `blob-missing` otherwise | Design 5 and 6 are amended on which counted items survive erasure (question 4) before F6 | Planned |
| C | End of F6, with the quote check at F7.1 and recall again at F9.1a | [E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md), CLAIM-09-01; [E13-T01](epics/epic-13-quotes/tickets/E13-T01-quote-check.md), CLAIM-13-01; [E15-T01](epics/epic-15-recall-in-full/tickets/E15-T01-exact-half.md), CLAIM-15-01 | Every measure in foundation 5.11 is within its limit | Within 3 times, an amendment is recorded. Beyond 3 times, wider work stops until the owner picks the amendment | Planned. The same measures are timed on a Mac in [E20-T02](epics/epic-20-mac-timings-and-idle/tickets/E20-T02-mac-timings.md) |
| D | F11.1 | [E17-T01](epics/epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md), CLAIM-17-01 | The profile's kinds, fields and schema hashes are frozen and every vector passes in Rust, Python and Node | Before gate D, synthetic vaults are disposable and shapes change freely; after it, a shape change is a new profile version | Planned |

## Evidence so far

- The codes-and-walks spike is done (334d092 to 8882a2d): 55 release tests pass and its generator reports 11 vector files matching. [Spike baseline](epics/epic-01-guards-and-plumbing/findings/01-spike-baseline.md)
- F0 is done. Every guard fails its planted fixture while the repository passes, and the F0 review's fixes (5ab41ff to 09fab93) are recorded in the CI and scan contracts. [E01-T99](epics/epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md#result)
- CI ran its ten jobs green at 09fab93 (run 47652809240), again at 7da99aa on GitHub Actions (run 47816222469, 10 of 10 jobs), at 7af4f68 (run 48001745889, 10 of 10 jobs) and at 64bdc67 (run 48066842546, 10 of 10 jobs). [CI runs](epics/epic-01-guards-and-plumbing/findings/03-ci-runs.md)
- F1 is done and gate A holds: recorded on 2026-12-06 and rechecked after five independent audits, through 2eb0ba7. The F1 review's fixes (53f424a to f29dd14) missed no mutant. [E02-T99](epics/epic-02-rule-engine/tickets/E02-T99-finalise.md#result) · [Gate A](epics/epic-02-rule-engine/findings/01-gate-a-holds.md)
- F2 is done. Ids and event times agree in Python, Rust and Node at the CER pin, and the grade crate passes T1-T22 with readings 1 to 8 recorded. The F2 review's fixes (fb8c6cd to fb6806b) are in the git log. [E03-T99](epics/epic-03-profile-and-grades/tickets/E03-T99-finalise.md#result)
- On 2026-12-07 the owner chose the Apache-2.0 licence and kept grade reading 6 (493f83c and 71efc6f, with bff6b91 and 7da99aa after them). Both have been in main since then (7da99aa), and the merge 7af4f68 brought them into the F3 work. [Defaults and licence](epics/epic-01-guards-and-plumbing/findings/05-defaults-and-licence.md) · [Grade readings](epics/epic-03-profile-and-grades/findings/02-grade-readings.md)
- F3 and every fix from the review of the state work (F3.5a to F3.6), to 6c87ed4, are in main at 64bdc67, where CI run 48066842546 passed 10 of 10 jobs. The reviewer's F3 milestone review is recorded, with each claim's disposition in E04-T99, E05-T99 and E06-T99; its 23 findings are fixed in 6975414 to ddd7fcc, committed on main but not yet pushed. Still pending: those fixes pushed with CI green on GitHub, then each F3 ticket's acceptance in Hence through backfill.md on the owner's Mac; until then the F3 tickets stay open. [Milestone review](epics/epic-06-decide-and-state/findings/04-milestone-review.md) · [Backfill](backfill.md)
- F3.1, F3.7, F3.2, F3.3a to F3.3f, F3.4, F3.5a and F3.5b were built and checked locally up to 665f331 (from 596bbad), the commit this plan was written at. The reviews of F3.1, F3.7, F3.2 and F3.3a to F3.3f are recorded in the place, match and decide crate contracts. [Placement and matching](epics/epic-04-place-and-match/findings/01-local-progress.md) · [Rule sets](epics/epic-05-rule-sets/findings/01-local-progress.md) · [Decisions and state](epics/epic-06-decide-and-state/findings/01-local-progress.md)
- Hence 0.7.0 for Linux passes all 36 plans with `hence plan validate --strict`, and a replay of backfill.md in a scratch copy closes Epics 01 to 06 (2026-12-08). The Mac run is E18-T02's. [Hence on Linux](epics/epic-18-mac-workspace/findings/02-hence-linux-run.md)
- F3.6 was built past 665f331, at 42a5e35 to cce1f56. The review of the state work was followed on 2026-12-08 by fixes in three rounds, 024c855 to 6c87ed4, 46 commits: round 1 (024c855 to 0e0f2bc), round 2 (2f31c02 to 40d248f) after round 1's recheck, and round 3 (569af93 to 6c87ed4) after round 2's. Each round was rechecked, and the last recheck found nothing. The first eleven fixes, to c98010e, were in the F3 work when the merge 7af4f68 brought the licence and reading 6 into it: the four F3 crates take the workspace's licence, and the decide contract calls reading 6 the owner's choice, which the state contract marks as chosen. It was pushed to main on 2026-12-08, and CI run 48001745889 at 7af4f68 passed 10 of 10 jobs. So every F3 step was in main, with the fixes from the reviews of F3.1, F3.7, F3.2 and F3.3a to F3.3f and those first eleven; F3.4 has no separate review on record, and the reviewer's F3 milestone review of the decide and state crates, checked in E06-T99, covers it. The later fixes, 8272ec4 to 6c87ed4, followed: 50e7b8a merges main (12109f1) into them, and 64bdc67 rewords how the profile contract names CER's checkout; both were pushed to main on 2026-12-08.
- The fixes resolve the state contract's reading 40: `due_events` lists a relink's recount itself, so a relink and its recount are one list, written in one write batch, and foundation 5.5 stands as written. Reading 1 is now foundation 12's question 28, whose default the plan takes; its alternative, a batch marker in the profile, is the owner's to choose before the profile freezes. Reading 29, place events, stays the owner's question at gate D, and reading 52, the fold's cost, is left to F6.3 and gate C. Round 2 also changed the decide crate's tests: D27 runs each decided batch in the orders the state crate's every-order seam tries, every combination of its lists' orders up to 8! of them, and D39 and D40 are proptest properties over seeded orders and cut batches. The state vectors now hold 49 scripted sessions and 10 random logs. [E06-T04](epics/epic-06-decide-and-state/tickets/E06-T04-state-replay.md#result)

## How the plan maps to the design and the foundation

**Foundation section 7.** Each milestone F0 to F11 is one epic, except F3, which is split into three. Each of the 66 steps in docs/foundation-steps.json is one ticket whose acceptance restates the step's. A dependency inside a milestone is a `completed-` fact; one on another milestone is that epic's handoff fact, which covers the whole earlier epic. F3 has 13 steps, so its three epics have three, six and four steps, in the order it was built and reviewed. Each epic ends with a reviewer's `ENN-T99`, which records the gate result for a gate milestone.

**Foundation section 8.1 and design 10's phase 0.** The foundation's column of foundation 8.1 lands in the foundation epics; its "What stays outside" column lands in Epics 18 to 22, or later.

| Design 10 phase 0 item | Foundation epics | Mac, client and later epics |
|---|---|---|
| Lock order: profile ids and section 5's rules as first rule-version defaults | [Epic 02](epics/epic-02-rule-engine/README.md), [Epic 05](epics/epic-05-rule-sets/README.md), [Epic 07](epics/epic-07-vault-and-spine/README.md) (rule-set records), [Epic 17](epics/epic-17-freeze-and-hardening/README.md) (gate D) | Recalibration by replay: [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md) |
| Codes and walks | The spike (done); exports in [Epic 08](epics/epic-08-erasure-and-recovery/README.md); views in [Epic 15](epics/epic-15-recall-in-full/README.md) | The round trip through MCP: [Epic 24](epics/epic-24-mcp-server/README.md) |
| Grades | [Epic 03](epics/epic-03-profile-and-grades/README.md), [Epic 06](epics/epic-06-decide-and-state/README.md), [Epic 07](epics/epic-07-vault-and-spine/README.md), [Epic 08](epics/epic-08-erasure-and-recovery/README.md), [Epic 14](epics/epic-14-capture-and-verified-use/README.md) | Real display-hook tests: [E19-T01](epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) |
| Supersession and taint | [Epic 05](epics/epic-05-rule-sets/README.md), [Epic 14](epics/epic-14-capture-and-verified-use/README.md), [Epic 15](epics/epic-15-recall-in-full/README.md) | |
| Regrading | [Epic 05](epics/epic-05-rule-sets/README.md), [Epic 14](epics/epic-14-capture-and-verified-use/README.md), [Epic 16](epics/epic-16-idle-pass-and-verifier/README.md) | |
| The rule engine | [Epic 02](epics/epic-02-rule-engine/README.md), [Epic 05](epics/epic-05-rule-sets/README.md), [Epic 06](epics/epic-06-decide-and-state/README.md), [Epic 16](epics/epic-16-idle-pass-and-verifier/README.md) | |
| Distinctness | Overlap bands in [Epic 04](epics/epic-04-place-and-match/README.md); the primes check in [Epic 01](epics/epic-01-guards-and-plumbing/README.md) | Two languages and real overlaps: [E30-T04](epics/epic-30-categories/tickets/E30-T04-distinctness-calibration.md) |
| Clients | Synthetic hook events in [Epic 14](epics/epic-14-capture-and-verified-use/README.md) | Every real-client test: [Epic 19](epics/epic-19-client-tests/README.md) |
| Capture cards | Card logic in [E14-T02](epics/epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) | The local view, the restatement eval and what hosts pass: [E19-T04](epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md) |
| Spikes on a synthetic 50,000-record vault | [Epic 09](epics/epic-09-scale-and-gate-c/README.md) (gate C and the model comparison on synthetic text), [Epic 13](epics/epic-13-quotes/README.md) (the quote check) | Mac timings and the idle pass: [Epic 20](epics/epic-20-mac-timings-and-idle/README.md); the model choice: [Epic 21](epics/epic-21-model-and-quote-limits/README.md) |
| Quote limits | Parameters in [Epic 05](epics/epic-05-rule-sets/README.md); the labelling harness in [E13-T02](epics/epic-13-quotes/tickets/E13-T02-labelling-harness.md) | Labelling at least 300 pairs: [E21-T02](epics/epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md) |
| Security: erasure canary, key restore, injection | [Epic 08](epics/epic-08-erasure-and-recovery/README.md), [Epic 17](epics/epic-17-freeze-and-hardening/README.md), [Epic 14](epics/epic-14-capture-and-verified-use/README.md), [Epic 15](epics/epic-15-recall-in-full/README.md) | The keychain and the show-once screen: [E22-T03](epics/epic-22-security-and-platform/tickets/E22-T03-keychain-restore.md), [Epic 25](epics/epic-25-keys-and-signing/README.md) |
| Security and platform: hostile markdown, the Rust MCP library, protocol revisions, signing | none | [Epic 22](epics/epic-22-security-and-platform/README.md) |

**Foundation section 8.2, the MVP checks.** [E17-T04](epics/epic-17-freeze-and-hardening/tickets/E17-T04-mvp-suite.md) runs every check CI can run on both log kinds. [Epic 29](epics/epic-29-first-slice-acceptance/README.md) runs (a) to (y) on the real app, including the parts the foundation cannot: (a) with real clients, (h), the app's half of (f), and (r) with the real model.

**Foundation section 11, the deferred items.** The MCP server is [Epic 24](epics/epic-24-mcp-server/README.md). The app binary, its ingester, idle scheduling, spooling and licence notices are [Epic 23](epics/epic-23-app-and-ingester/README.md). The keychain signer, the lock and the recovery key's screens are [Epic 25](epics/epic-25-keys-and-signing/README.md), after the checks of [Epic 22](epics/epic-22-security-and-platform/README.md). The viewer is [Epic 27](epics/epic-27-viewer/README.md). Client adapters, hooks, capture cards and per-client taint signals are [Epic 26](epics/epic-26-capture-paths/README.md), after the tests of [Epic 19](epics/epic-19-client-tests/README.md). The similarity model's runtime, floor and step are [Epic 28](epics/epic-28-similarity-runtime/README.md), after the choice in [Epic 21](epics/epic-21-model-and-quote-limits/README.md). Mac timings and the full-flush cost are [Epic 20](epics/epic-20-mac-timings-and-idle/README.md), and quote labelling is [Epic 21](epics/epic-21-model-and-quote-limits/README.md). Decay calibration and similarity-proposed links are [Epic 33](epics/epic-33-links-hints-and-recalibration/README.md); categories, rule sets loaded from the vault, `Open` from logged decisions and distinctness calibration are [Epic 30](epics/epic-30-categories/README.md); live shared-kind links are [Epic 34](epics/epic-34-kinds/README.md); sync, sharing and accounts are [Epic 35](epics/epic-35-accounts-release-one/README.md), [Epic 36](epics/epic-36-passkeys-and-outside-sign-ins/README.md) and [Epic 38](epics/epic-38-sync-sharing-and-remote-mcp/README.md).

## Delivery plan

| Step | Dependency | Evidence of value |
|---|---|---|
| [01 · Build the guards and CI](epics/epic-01-guards-and-plumbing/README.md) | The codes-and-walks spike | A planted lexicon term, `HashMap` or moved canary step fails its CI job, and the repository passes. |
| [02 · Build the rule engine and record gate A](epics/epic-02-rule-engine/README.md) | Epic 01 | X1-X22 and 2,000 random cases agree in Rust and Python, and gate A holds. |
| [03 · Build the profile and the grades](epics/epic-03-profile-and-grades/README.md) | Epic 01 | One id and event time agree in Python, Rust and Node at the CER pin, and T1-T22 pass. |
| [04 · Place records and match text](epics/epic-04-place-and-match/README.md) | Epic 01 | A shuffled band vector gives the same band, and every WordBreakTest case passes at the pinned Unicode version. |
| [05 · Finalise the six rule sets](epics/epic-05-rule-sets/README.md) | Epics 02, 03 and 04 | Every named case decides the same in Python and Rust, and dropping a rule fails a case. |
| [06 · Decide and fold the log](epics/epic-06-decide-and-state/README.md) | Epics 03 and 05 | A vector log replays from scratch and incrementally with equal grades at every seq, and a second `due_events` is empty. |
| [07 · Build the vault and the spine](epics/epic-07-vault-and-spine/README.md) | Epics 01, 03, 04 and 06 | three-turns on SqliteLog gives A Thin, B Established, C Thin, and one changed byte of B's blob fails B only. |
| [08 · Erase, recover and keep the anchor file](epics/epic-08-erasure-and-recovery/README.md) | Epic 07 | erase-one leaves the canary text in no file, the chain verifies, the export checks offline, and gate B is recorded. |
| [09 · Measure scale and record gate C](epics/epic-09-scale-and-gate-c/README.md) | Epics 04, 07 and 08 | timings.json is within foundation 5.11's limits on the Linux runner, and gate C is recorded. |
| [13 · Check quotes](epics/epic-13-quotes/README.md) | Epics 04 and 09 | The quote check is timed within 100 ms at p95, and a 300-pair fixture reports its bound. |
| [14 · Capture in full and count verified use](epics/epic-14-capture-and-verified-use/README.md) | Epics 07 and 13 | quoting-turns takes B to Durable at the full score, and an unused return changes no grade. |
| [15 · Recall in full](epics/epic-15-recall-in-full/README.md) | Epics 07, 09 and 14 | two-clients: a decision captured by one synthetic client is recalled verified by the other. |
| [16 · Run the idle pass and the full verifier](epics/epic-16-idle-pass-and-verifier/README.md) | Epics 08 and 15 | idle-rerun's second run appends nothing, and the verifier finds each planted edit. |
| [17 · Freeze the profile and harden](epics/epic-17-freeze-and-hardening/README.md) | Epics 08, 09, 15 and 16 | Gate D holds as a checklist CI runs, and the MVP suite passes on both log kinds. |
| [18 · Set up the Mac and Hence](epics/epic-18-mac-workspace/README.md) | The owner's Mac, with read access to CER's private repository | The checks pass on the Mac, every plan validates in Hence, and the backfill matches the ticket Results. |
| [19 · Test real clients and capture cards](epics/epic-19-client-tests/README.md) | Epic 18 | Each client and capture-card test has a result, and the owner picks the capture paths. |
| [20 · Time the Mac and set the idle pass](epics/epic-20-mac-timings-and-idle/README.md) | Epics 18, 07, 09 and 16 | Mac timings sit beside the Linux runner's, and the owner's idle-pass settings are recorded. |
| [21 · Choose the similarity model and quote limits](epics/epic-21-model-and-quote-limits/README.md) | Epics 18, 09 and 13, and the owner's approval of the test text | Two runs give identical inferred lists, and at least 300 labelled pairs bound false use. |
| [22 · Check security and platform](epics/epic-22-security-and-platform/README.md) | Epics 18 and 08 | Hostile markdown renders inert, and the MCP probe passes every protocol revision. |
| [43 · Make the evidence store the app's own](epics/epic-43-own-evidence-store/README.md) | None: the owner's decision of 2026-12-16 | The workspace builds and tests with no access to CER, and every record format keeps its bytes. |
| [23 · Build the app binary and its ingester](epics/epic-23-app-and-ingester/README.md) | Epics 17, 18 and 20 | A delivery made while the ingester is down is written once, with no network connection. |
| [24 · Serve MCP](epics/epic-24-mcp-server/README.md) | Epics 23 and 22 | Recall over stdio returns codes as strings, and stdout holds only the protocol. |
| [25 · Keep keys in the keychain and sign the binary](epics/epic-25-keys-and-signing/README.md) | Epics 23 and 22 | Touch ID opens the vault, and the recovery key alone restores it. |
| [26 · Ship the capture paths](epics/epic-26-capture-paths/README.md) | Epics 23, 19 and 24 | Every turn of a scripted Claude Code session lands in the signed log at its grade. |
| [27 · Build the viewer](epics/epic-27-viewer/README.md) | Epics 23 and 22 | A place correction shows in the record's history, and the turn's bytes are unchanged. |
| [28 · Run the chosen similarity model](epics/epic-28-similarity-runtime/README.md) | Epics 23 and 21 | The same recall twice on one Mac gives identical inferred lists. |
| [29 · Accept the first slice](epics/epic-29-first-slice-acceptance/README.md) | Epics 23 to 28 | Each MVP check (a) to (y) has a result on the real app. |
| [30 · Open categories by reasoned rules](epics/epic-30-categories/README.md) | Epic 29 | A proposed category runs the distinctness test, and the person picks its outcome. |
| [31 · Add clients and imports](epics/epic-31-more-clients-and-imports/README.md) | Epic 29 | A synthetic export matches a captured reply. |
| [32 · Build for Windows and Linux, with a Markdown mirror](epics/epic-32-windows-linux-and-mirror/README.md) | Epic 29 | Erasing a record removes its mirror file. |
| [33 · Propose links and recalibrate](epics/epic-33-links-hints-and-recalibration/README.md) | Epic 29 | Every confirmed link names the links set, and decay is recalibrated by replay as a new rule version. |
| [34 · Add kinds](epics/epic-34-kinds/README.md) | Epic 30 | A kind under an open category confirms a link, with its event. |
| [40 · Share vocabulary across kinds](epics/epic-40-shared-vocabularies/README.md) | Synthetic case first, then E34-T99 for implementation | A checked requirement change identifies the API's verified behaviour and stale design guidance. Both snapshots replay offline. |
| [41 · Admit external ontology modules](epics/epic-41-external-ontologies/README.md) | E41-T01 and E41-T02 now, then Epic 40 for the case | Epic 40's case runs with a pinned module and admitted reports, and a changed fact and a revised module replay offline and are told apart. |
| [42 · Plan pneuma with its own logic](epics/epic-42-plan-with-own-logic/README.md) | E42-T03, E42-T04 and E42-T06 now, then Epic 34 for the ticket kind | Every plan runs on pneuma's engine beside Hence and agrees, and each completed ticket's status is derived from its pinned record. |
| [35 · Build accounts, release 1](epics/epic-35-accounts-release-one/README.md) | Epic 29, once the owner chooses the first hosted part | The ten account-rule tests pass, and a vault links to its DID by signed challenge. |
| [36 · Add passkeys and outside sign-ins](epics/epic-36-passkeys-and-outside-sign-ins/README.md) | Epic 35 | A passkey and a Google sign-in map to one DID. |
| [37 · Relay capture cards](epics/epic-37-capture-card-relay/README.md) | Epic 29, and Epic 35 first if the relay is hosted | A web chat's card reaches Thin once its witness arrives. |
| [38 · Sync, share and serve MCP remotely](epics/epic-38-sync-sharing-and-remote-mcp/README.md) | Epic 35 | Conflicting place claims made offline merge by the stated rule, with no silent fork. |
| [39 · Sign checkpoints externally and rotate keys](epics/epic-39-checkpoint-signing-and-key-rotation/README.md) | Epic 29 | After a key rotation the whole log verifies, old checkpoints and new. |

## Risks and uncertainties

The first ten rows are foundation 7.3's risk register; the next are design 11's risks; the last are open points of this plan.

| Risk or open question | How to resolve it |
|---|---|
| **Results that depend on order** (risk 1) | Retired at F1: X1-X22 hold under every permutation, the 2,000 random cases agree with Python, and gate A holds. [Epic 02](epics/epic-02-rule-engine/README.md), CLAIM-02-02. |
| **Grades that do not replay** (risk 2) | Retires with F3.5a, F3.5b and F3.6, which have been in main since 7af4f68 (CI run 48001745889); the state review's fixes, rechecked after each of their three rounds, are in main at 64bdc67 with CI green (run 48066842546). The reviewer's F3 milestone review of the decide and state crates is recorded, and E06-T99 records CLAIM-06-01 as supported; the risk retires when E06-T99 is accepted, once the review's fixes are pushed with CI green and the owner's Mac step has run. [Epic 06](epics/epic-06-decide-and-state/README.md), CLAIM-06-01, [E06-T04](epics/epic-06-decide-and-state/tickets/E06-T04-state-replay.md). |
| **Erasure that breaks verifiability** (risk 3) | Gate B replays after seeded erasures. If replay needs erased bytes, design 5 and 6 are amended with the owner before F6. [Epic 08](epics/epic-08-erasure-and-recovery/README.md), CLAIM-08-01. |
| **A single writer that stalls, loses or repeats** (risk 4) | Batches, idempotency and fault points in F4.2a and F4.2b, rotation in F5.1a and the capture wait in F6.3; the full-flush cost on a Mac (question 25). [Epic 07](epics/epic-07-vault-and-spine/README.md), CLAIM-07-02; [E20-T01](epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md). |
| **Scale at 50,000 records** (risk 5) | Gate C on the Linux runner, re-checked at F7.1 and F9.1a, then the same measures on a Mac. The state crate contract's reading 52 leaves the fold's cost to F6.3: the fold keeps each write batch's evidence and each record's place whole, but each item still costs time in proportion to the log, so F6.3's timing of the full recount decides whether the fold goes on to derive only what each item touches or gate C is amended ([E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). [Epic 09](epics/epic-09-scale-and-gate-c/README.md), CLAIM-09-01; [Epic 20](epics/epic-20-mac-timings-and-idle/README.md), CLAIM-20-01. |
| **Hidden nondeterminism** (risk 6) | Guards: `BTreeMap` for `HashMap`, the toolchain and Unicode pin, canonical rule-set hashes and the pinned word breaks. [Epic 01](epics/epic-01-guards-and-plumbing/README.md), CLAIM-01-04; [Epic 04](epics/epic-04-place-and-match/README.md), CLAIM-04-01. |
| **Content in what cannot be erased** (risk 7) | The leak scan, the erasure canary and the content canary. [Epic 08](epics/epic-08-erasure-and-recovery/README.md), CLAIM-08-02; [Epic 17](epics/epic-17-freeze-and-hardening/README.md), CLAIM-17-02. |
| **A profile frozen wrong** (risk 8) | The profile stays a draft until gate D, and the owner reviews kinds and readings first. [E17-T01](epics/epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md), CLAIM-17-01. |
| **Inferred facts in counted conclusions** (risk 9) | Retired at F1.2 by the checker's lint. [Epic 02](epics/epic-02-rule-engine/README.md), CLAIM-02-03. |
| **Vectors and CI that drift** (risk 10) | Retired at F0.2 by the vector manifest. [Epic 01](epics/epic-01-guards-and-plumbing/README.md), CLAIM-01-02. |
| **Capture cards and cloud-run chats** | The restatement eval and the host tests decide whether cards ship; otherwise paste. A relay for web chats waits for phase 4. [E19-T04](epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md), CLAIM-19-01; [Epic 37](epics/epic-37-capture-card-relay/README.md). |
| **Inferred care and automated prompts** | Automated prompts are recorded as a non-person actor with no care, and real clients are tested for them. [Epic 14](epics/epic-14-capture-and-verified-use/README.md), CLAIM-14-01; [E19-T01](epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md). |
| **An untested display-hook witness** | Compare displayed text with Stop's message byte for byte on real clients. [E19-T01](epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md), CLAIM-19-02. |
| **Decay windows and counting not tuned for chats** | Recalibrate by replay on chats collected under a rule version, as a new rule version (design 12, items 1 and 2). [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md). |
| **Regrading that feeds itself** | Only a verified use from a captured, untainted reply counts, once per citing session, and an unused return changes no grade. [Epic 14](epics/epic-14-capture-and-verified-use/README.md), CLAIM-14-02; [Epic 16](epics/epic-16-idle-pass-and-verifier/README.md). |
| **A model that quotes every hit** | Each quote adds at most one use per record per session, the model's own recall or `get` adds nothing, and its notes, decisions and supersessions start no higher than thin. [Epic 14](epics/epic-14-capture-and-verified-use/README.md), CLAIM-14-02; [E14-T04](epics/epic-14-capture-and-verified-use/tickets/E14-T04-verified-use.md); [E14-T05](epics/epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md). |
| **Idle-pass cost and starvation** | Time batches, checkpoints and a day of steady capture on a Mac, then set the idle-pass settings with the owner. [Epic 20](epics/epic-20-mac-timings-and-idle/README.md), CLAIM-20-02; [E20-T04](epics/epic-20-mac-timings-and-idle/tickets/E20-T04-idle-settings.md). |
| **Inferred lists, model size and index content** | Choose the model on a Mac, check identical lists on one machine, and keep tainted records and planted tokens out of similarity entries. [Epic 21](epics/epic-21-model-and-quote-limits/README.md); [Epic 28](epics/epic-28-similarity-runtime/README.md), CLAIM-28-01; [Epic 15](epics/epic-15-recall-in-full/README.md), CLAIM-15-02. |
| **A rule engine that fails as DSS's did** | Removal, shuffle, lints, hand mutants and canonical hashes on every shipped set. [Epic 05](epics/epic-05-rule-sets/README.md), CLAIM-05-01; [Epic 06](epics/epic-06-decide-and-state/README.md), CLAIM-06-02. |
| **Secrets and personal data the screen misses** | Six secret classes on every sealed stream now, and personal-data classes later as a new screen version (question 14); sealing is the backstop. [Epic 07](epics/epic-07-vault-and-spine/README.md), CLAIM-07-03. |
| **Injected content** | Taint passes to every turn that receives a tainted record and changes nothing else. [Epic 14](epics/epic-14-capture-and-verified-use/README.md), CLAIM-14-03; [Epic 15](epics/epic-15-recall-in-full/README.md), CLAIM-15-03. |
| **A rebuilt store, without CER's real-data gate** | Today only the anchor file the person keeps detects a rebuilt store; external checkpoint signing comes in phase 5. [Epic 08](epics/epic-08-erasure-and-recovery/README.md); [Epic 39](epics/epic-39-checkpoint-signing-and-key-rotation/README.md). |
| **Backups made before an erasure** | A limit design 11 states. No epic changes it; the erasure result lists the copies the vault itself holds. [E08-T02](epics/epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md). |
| **Uncalibrated distinctness bands** | Calibrate on real overlaps in phase 2. [E30-T04](epics/epic-30-categories/tickets/E30-T04-distinctness-calibration.md). |
| **Sync that forks claims made offline** | A stated merge rule, written as a rule set, before sync ships. [Epic 38](epics/epic-38-sync-sharing-and-remote-mcp/README.md), CLAIM-38-01. |
| **Real text for calibration** | AGENTS.md allows only synthetic data in tests, but the model choice, quote labelling and decay calibration need real text or chats. The owner approves the test text first (`test-text-approved`). [Epic 21](epics/epic-21-model-and-quote-limits/README.md); [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md). |
| **Passkeys in the first account release** | docs/decisions.md (2026-12-06) lists a passkey as a second factor among the first methods, while auth.md puts passkeys in release 2. The plan follows auth.md until the owner says otherwise. [Epic 35](epics/epic-35-accounts-release-one/README.md); [Epic 36](epics/epic-36-passkeys-and-outside-sign-ins/README.md). |
| **Hence in beta** | Record `hence --version` in every Result, validate every plan with `--strict` on the Mac, and keep the ticket Results as the record of what was checked. [E18-T02](epics/epic-18-mac-workspace/tickets/E18-T02-hence-validation.md). |
| **Whole-epic handoffs** | A handoff covers a whole earlier epic, so some steps wait longer than docs/foundation-steps.json needs: F6.1 waits for E04-T99, though it needs only F3.2. Each such ticket's Notes name the step it needs. [E09-T01](epics/epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md). |

## Open questions

### Foundation section 12

| Question | Status | Where |
|---|---|---|
| 1. Licence | The owner chose Apache-2.0 on 2026-12-07 (493f83c), in main since then | [Epic 01 finding](epics/epic-01-guards-and-plumbing/findings/05-defaults-and-licence.md) |
| 2. Record kinds and field names | Default taken on 2026-12-07; frozen at gate D after the owner's review | [E17-T01](epics/epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md) |
| 3. Rule-set versions | Default taken on 2026-12-06 | [E02-T06](epics/epic-02-rule-engine/tickets/E02-T06-draft-rule-sets-and-gate-a.md) |
| 4. A cited record later erased | The fold's part taken at F3.5a; the verifier's part is F5's | [E06-T02](epics/epic-06-decide-and-state/tickets/E06-T02-state-reference-fold.md), [E08-T05](epics/epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md) |
| 5. Grade readings | Defaults taken; reading 6 is the owner's decision (71efc6f, in main since 2026-12-07); reviewed before gate D | [E03-T05](epics/epic-03-profile-and-grades/tickets/E03-T05-grade-crate.md), [E17-T01](epics/epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md) |
| 6. Rule-engine semantics | Default taken on 2026-12-06 | [E02-T01](epics/epic-02-rule-engine/tickets/E02-T01-reason-contract.md) |
| 7. Recovery with a key-encryption key that changes at each erasure | Open; due at F5.5 | [E08-T06](epics/epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md), [E25-T03](epics/epic-25-keys-and-signing/tickets/E25-T03-recovery-screens.md) |
| 8. Quote and witness normalisation | Default taken on 2026-12-06; client tests may change it by a new evidence-set version | [E19-T05](epics/epic-19-client-tests/tickets/E19-T05-capture-paths-record.md) |
| 9. Whose scope the quote check counts | Open; due at F7.1 | [E13-T01](epics/epic-13-quotes/tickets/E13-T01-quote-check.md) |
| 10. Term normaliser v1 | Open; due at F4.5 | [E07-T06](epics/epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md) |
| 11. Index storage | Open; due at gate C | [E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) |
| 12. Python reference depth | Default taken on 2026-12-06 | [E01-T02](epics/epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) |
| 13. Vector layout | Default taken on 2026-12-06 | [E01-T02](epics/epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md) |
| 14. Secret-screen scope | Open; due at F4.3 | [E07-T04](epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md) |
| 15. Abstain order | Default taken on 2026-12-06 | [E05-T04](epics/epic-05-rule-sets/tickets/E05-T04-recall-set.md) |
| 16. Brief contents | Open; due at F9.2 | [E15-T03](epics/epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md) |
| 17. Clearing taint | Default taken on 2026-12-07: not in the foundation | [E05-T02](epics/epic-05-rule-sets/tickets/E05-T02-evidence-set.md) |
| 18. A `cites` parameter | Open; due at F4.5 | [E07-T06](epics/epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md) |
| 19. Relinking in the first slice | Default taken on 2026-12-06 | [E16-T02](epics/epic-16-idle-pass-and-verifier/tickets/E16-T02-links-and-relinking.md) |
| 20. Rebuilding the write-ahead log at erasure | Open; due at F5.1b | [E08-T02](epics/epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) |
| 21. Default place for several modes | Default taken on 2026-12-07 | [E04-T01](epics/epic-04-place-and-match/tickets/E04-T01-place-crate.md) |
| 22. Mutation policy | Default taken on 2026-12-06 | [E01-T05](epics/epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md) |
| 23. The 50,000-record run | Open; due at F6.3 | [E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) |
| 24. Signing between checkpoints | Open; due at F4.6 | [E07-T07](epics/epic-07-vault-and-spine/tickets/E07-T07-thin-verify.md) |
| 25. Durable writes on macOS | Open; due at F4.2a, with the cost measured on a Mac | [E07-T02](epics/epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md), [E20-T01](epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md) |
| 26. A re-delivery after erasure | Open; due at F5.1b | [E08-T02](epics/epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md) |
| 27. What `history` returns | Open; due at F9.3 | [E15-T04](epics/epic-15-recall-in-full/tickets/E15-T04-views.md) |
| 28. Distinct batch times | Default taken on 2026-12-08 for F4.2a and F4.4; the owner may still choose its alternative, a batch marker in the profile, before gate D freezes the profile | [E07-T02](epics/epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md), [E07-T05](epics/epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md), [E17-T01](epics/epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md) |

### Design section 12, still to decide

| Item | Status | Where |
|---|---|---|
| 1. Counting checks | Open; needs chats collected under a rule version | [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md) |
| 2. Decay calibration | Open; needs chats collected under a rule version | [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md) |
| 3. The similarity model | Compared on synthetic text at F6.4, then chosen on a Mac | [E09-T04](epics/epic-09-scale-and-gate-c/tickets/E09-T04-model-comparison-spike.md), [E21-T01](epics/epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md), [E21-T04](epics/epic-21-model-and-quote-limits/tickets/E21-T04-model-and-limits-record.md) |
| 4. Distinctness bands | Phase 2 | [E30-T04](epics/epic-30-categories/tickets/E30-T04-distinctness-calibration.md) |
| 5. Abstain reasons | Default taken as question 15 | [E05-T04](epics/epic-05-rule-sets/tickets/E05-T04-recall-set.md) |
| 6. Name | Decided: pneuma | |
| 7. Clearing taint | Default taken as question 17 | [E05-T02](epics/epic-05-rule-sets/tickets/E05-T02-evidence-set.md) |
| 8. Quote limits | The harness at F7.2, then labelling on a Mac | [E13-T02](epics/epic-13-quotes/tickets/E13-T02-labelling-harness.md), [E21-T02](epics/epic-21-model-and-quote-limits/tickets/E21-T02-quote-labelling.md), [E21-T04](epics/epic-21-model-and-quote-limits/tickets/E21-T04-model-and-limits-record.md) |
| 9. Idle-pass settings | Open; set from the Mac measures | [E20-T04](epics/epic-20-mac-timings-and-idle/tickets/E20-T04-idle-settings.md) |
| 10. Category budgets | Phase 2 | [E30-T01](epics/epic-30-categories/tickets/E30-T01-category-claims.md) |
| 11. Motion and Measurements formats | Phase 2 | [E30-T04](epics/epic-30-categories/tickets/E30-T04-distinctness-calibration.md) |

### Accounts (auth.md section 6)

| Decision | Status | Where |
|---|---|---|
| 1. Scope | Decided on 2026-12-06: no account in the first build | |
| 2. First sign-in | Default: password, a required one-time code and recovery codes; passkeys in release 2 | [E35-T01](epics/epic-35-accounts-release-one/tickets/E35-T01-build-or-buy.md) |
| 3. Build or buy | Default: an own Rust service, compared first with a managed identity service (auth.md section 3) | [E35-T01](epics/epic-35-accounts-release-one/tickets/E35-T01-build-or-buy.md) |
| 4. Outside sign-ins | Default: Google, then Microsoft, after passkeys; ChatGPT only if its conditions hold | [E36-T02](epics/epic-36-passkeys-and-outside-sign-ins/tickets/E36-T02-google-sign-in.md), [E36-T04](epics/epic-36-passkeys-and-outside-sign-ins/tickets/E36-T04-chatgpt-sign-in.md) |
| 5. Where the DID is born | Default: the account service mints it | [E35-T02](epics/epic-35-accounts-release-one/tickets/E35-T02-account-service.md) |

Next: push the F3 milestone review's fixes, 6975414 to ddd7fcc, and see CI green on GitHub at a revision that holds them, then accept [E04-T99](epics/epic-04-place-and-match/tickets/E04-T99-finalise.md), [E05-T99](epics/epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E06-T99](epics/epic-06-decide-and-state/tickets/E06-T99-finalise.md) through backfill.md on the owner's Mac, now that the review is recorded in their Results; [E07-T01](epics/epic-07-vault-and-spine/tickets/E07-T01-vault-core.md) and [E07-T04](epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md) once the epic-01 and epic-03 handoffs are asserted in Epic 07; and [Epic 18](epics/epic-18-mac-workspace/README.md) once the owner's Mac is ready.
