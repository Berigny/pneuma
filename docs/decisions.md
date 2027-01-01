# Decisions

The owner's decisions, newest first. [design.md](design.md) is the source of truth; this log records when each decision was made.

## 2026-12-28

### Early selection

The owner authorised [E71](../development/epics/epic-71-early-selection/README.md). Compare related objects and their attributes, select before loading complete bodies and test on independently written longer synthetic histories, followed by real local inference. Keep the trial isolated from default recall and stored formats. The model has no authority to admit a fact.

### Selective chat

The owner authorised [E70](../development/epics/epic-70-selective-chat/README.md). Test recursive relevance and exclusion, competing interpretations and extended synthetic conversations through the real local chat. Keep checks at each subject level and count supported answers, correct refusals, context and elapsed time. Use a disposable vault and offline replies. No change to stored formats, default recall policy or release authority follows.

## 2026-12-27

### Subject interpretation and selective continuity

The owner accepted the E67 infrastructure and findings and kept all six readers experimental. Begin [E68](../development/epics/epic-68-assertion-walk/README.md) and [E69](../development/epics/epic-69-selective-continuity/README.md) in parallel. Test whether applying the existing [subject walk](contracts/subject-walk.md) recursively to the parts of an assertion helps distinguish interpretations. Reuse the rule engine for constraint and adaptation. Compare direct and indexed versions on the same inputs. Evaluate independent read boundaries and explicit corrections for selective continuity.

Use new synthetic controls. An index can identify what to examine. Only checked support can justify release. No change to the stored format, live rules, default tools or erasure behaviour is authorised.

### Independent recall and continuity

The owner approved the [audit follow-up](recall-audits.md), its recommendations and the [Epic 67 experiments](../development/epics/epic-67-blind-recall/README.md). This permits synthetic experiments only. Keep all shipped rules, record bytes, default tools and standing unchanged.

- **Doubt and time.** A later incompatible report about the same subject and relationship in scope may raise doubt. Capture order never selects a winner. Withhold disputed current values. Allow at most one neutral invitation for missing evidence without naming a candidate. Respect a refusal. Offer separately requested dated attribution only on still valid sources.
- **Forgetting.** Forgetting an exchange reaches the prompt, reply and derived material. Losing either side ends the pair. A request for one record leaves independently permitted records alone. For the new trial version `current-authority/1`, losing a correction cannot automatically revive an earlier answer. Require fresh witnessed current authority or explicit reinstatement. Preserve earlier trial readings. Never infer or retain the content of erased records.
- **Source checks.** Compare raw turns with disposable checked views, using time, witness, identity and doubt as separate required checks. Keep the two subject passes and their constraints intact. Words and local similarity can only propose. Do not retain verification across reads. Leave stored formats, key handling, checkpoint signatures and erasure machinery in place. Test invalidation of new views, including changes and restored inputs.
- **Evaluation.** Use the [frozen protocol](../spikes/blind-recall/README.md) with two independent synthetic authors. Count rare facts once. Separate user assistance and unaided answers. Compare plain notes, recent context and the vault. If plain search is within three percentage points on both positive sets at comparable safety and cost, defer extra storage. Investigate support among the first twenty candidates below 88 percent overall or 75 percent for rare facts. Consider a new index only if filtering takes at least 10 percent of recall time and a matched test at 50,000 to 100,000 or more assertions gives equal evidence and at least 10 percent lower recall time or 25 percent less space without material regressions.
- **Existing tickets.** For E13 question 9 count siblings once in the replying session's default read scope at the batch read position. For E15 questions 16 and 27 use a bounded untainted brief with a use event and text-free history of grade, place and link changes with the changing event, ids, codes and reasons. For E20 start measurements at fifteen idle minutes and a daily time chosen by the person. Measure caps and durable writes before changing defaults. E21 may use separately approved synthetic calibration text outside the repository. Keep it separate from the sealed set. Select an actual corpus and human labeller before marking it approved. Compare local proposals on the Mac and retain 12 words, the three-other-record skip and 0.01 step for calibration on at least 300 labelled pairs. No model is chosen for shipment here.
- **Gate C.** Keep the 50 ms limit and the full 200-event comparison. [The nightly run](https://github.com/Berigny/pneuma/actions/runs/51922841396/job/160533955022) at `ee518f72` measured recall p95 of 85.429 ms at 50,000 records. Reopen the measurement under E09-T03 and require the reviewer to check the new run. Epic 48's accepted handoff stands.

## 2026-12-26

### Keep the real-browser run of the page spike as a by-hand script

On 2026-12-26 the owner watched the page spike run in a test browser on their Mac and asked for the run to be kept in the repository as a by-hand script and a short finding. [E50-T04](../development/epics/epic-50-browser-capture/tickets/E50-T04-real-browser-run.md) adds them. The terms of [the experiment](#explore-local-browser-capture-on-synthetic-pages) stand unchanged: the script opens no port, resolves no host name, matches no site, and uses a profile and a vault of its own outside the repository. CI runs no browser, and a by-hand run supports no claim on its own. No capture path and no standing changes.

## 2026-12-25

### Measure the paired reading of checked facts

On 2026-12-25 the owner asked for a ticket that measures the answers on [sources, replacement and doubt](#sources-replacement-and-lasting-for-checked-facts), and for its run. [E59-T10](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T10-paired-sources.md) builds them as plain code in the assistant-eval spike. This grants a trial only. It changes no stored data, shipped rule, tool result or live recall.

The [finding](../development/epics/epic-59-order-and-fact-axes/findings/10-paired-sources.md) leaves three questions with the owner: whether the doubt mark may read the order of capture, whether a doubted topic is marked or withheld, and whether a person's retraction or erasure should reach the prompt as well as the reply.

### Epic 48's handoff accepted for Gate C

On 2026-12-25 the owner accepted [Epic 48's handoff](../development/epics/epic-48-compact-index/tickets/E48-T99-finalise.md#result) to [E09-T03](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md), answering "Yes let's accept". The handoff is the compact exact index: its revision, its scale run and its memory figure.

What the owner was shown, from the [review](../development/epics/epic-48-compact-index/findings/99-review.md), at 50,000 records on the Linux runner:

| Measure | Limit | Result |
|---|---:|---:|
| Index memory | 300,000,000 bytes | 80,912,384 bytes |
| Snapshot load, p95 | 2 s | 0.856649 s |
| Peak memory added by a load | 256,000,000 bytes | 104,345,600 bytes |
| Replies from the loaded snapshot and from a rebuilt index | equal | equal on all 200, with 1,622 hits and 78 abstentions |

The figures are from the scale job of run [51460743861](https://github.com/Berigny/pneuma/actions/runs/51460743861) at `ed47ad1` and the comparison job of run [51483987420](https://github.com/Berigny/pneuma/actions/runs/51483987420) at `1f82426`. Both jobs passed. `crates/pneuma-recall`, `crates/pneuma-vault` and `crates/pneuma-synth` have no commit on main after `1f82426`. None of the review's blocking conditions applies: no reply differs, no older snapshot is read as valid, and no figure comes from a smaller run.

Two things go with the acceptance and are E09-T03's to settle, not Epic 48's:

- **Recall's margin is thin.** The passing run gave 44.474 ms p95 against 50 ms. Two later runs at `b6e3f58` gave 68.121 ms and 60.124 ms, with the full-size comparison in the same job. The comparison now runs in a job of its own.
- **No Mac figure.** No macOS runner took the job on these runs, so every figure is from Linux.

The acceptance says the evidence is enough for Gate C's rerun to go ahead. It does not say Gate C holds. `epic-48-handoff-accepted` is asserted in Epic 9's plan.

### Which sources can support a lasting fact

The owner approved the twelve recommendations together on 2026-12-25. The sections below give the implementation limits of that approval. These are experiments. No prototype moves to the product in this decision. Keep the shipped rules, tool outputs and stored bytes unchanged.

For [E59-T08](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md) use the [four synthetic reruns](../development/epics/epic-52-lasting-facts/findings/02-rerun.md) and [subject controls](../development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md) as the baseline. Counts are local measurements.

- **Prompts.** A word present only in the prompt accounted for 190 of 695 original misses. Graded prompts raised recall from 351 to 523 of 1,046 but disclosed closed facts on 47 probes. In the spike only, accept an explicit assertion from the person when the host supplies the original prompt, its own independent transcript witness matches, and plain code can identify the subject, relationship, value and source span. Reject hypothetical, quoted, ambiguous or relayed assertions about the person. A transcript verifies what was said. It cannot establish the truth of every assertion. Grade the prompt on its own, exclude Collapsed sources, take at most the weakest support and cap a model proposal at Thin even after independent confirmation.
- **Pastes.** Of the original misses 192 involved pastes. All 22 predicate matches in 4,416 scanned turns came from pastes and none qualified. Require an independent original transcript, verified source document or export, or a permitted and independently verified browser capture. Bind the same statement and provenance to the original. A repeat, paraphrase, summary or similar text is insufficient. A witnessed confirmation is a new assertion with its own date and grade. It cannot upgrade the rest of a paste. An extension is optional.
- **Subjects.** The rerun had zero eligible derived facts. On the separate two-resident probes the vault recovered both homes on 15 of 188. Neither run measures an alias benefit. Use exact scoped keyed ids by default. Allow an explicit, independently supported alias with a cited event, validity interval and reversible link. Withhold ambiguous or conflicting joins. Similarity can propose a check only. Recompute support after corrections. Tainted, withdrawn and erased sources support no facts or links.
- **Versions.** Use separate experimental source and alias rules under `fact-sources/0` with the existing closed predicate list. Extending those wordings requires a new predicate revision. Before shipping, E14 must version capture and verified use for prompts and corroboration, E33 must version alias links, E15 must version recall and E44 must verify admission, replay, correction, withdrawal and erasure on each new version. No rule may silently reinterpret an earlier record.
- **Retrieval.** Keep standalone prompts out of shipped recall. Continue paired prompts, source checks, time, retention and the bounded brief in the spikes. Require replay, erasure, withdrawal and zero closed disclosures before considering promotion. Ordering gained 30 hits and lost 28, with 213 false answers unchanged. The single common-word shortcut would sacrifice 54 hits to prevent 100 errors. Keep every term searchable. Test corroboration by subject, relationship, time and reliable sources on held-out probes, retaining the target of fewer than 5% false answers. All 564 missing-subject controls returned something and all 200 rare probes after three months were missed. Epic 60 follows both failures. Compare the approved index with simple columns. Defer the similarity bridge until a real model is measured. E52-T99 hands off findings only.

### Count completed replies for capture reliability

For E49-T01 use every completed scripted turn per host as the denominator. A success requires exactly one stored capture after folding and a match to the independently observed final visible reply for that turn under the existing normalisation. Carry the 95% target on this comparison. Report its one-sided 95% lower bound. Missing observations make the full rate unmeasured. Report observed and missing counts separately.

Fold identical normalised text only within the same session and turn, returning the first id. Preserve different text and count the turn as a miss if more than one distinct capture remains. A post-turn check may report a missing turn without writing an unseen answer. Keep the historical pre-call measure (52/60, six repeats and two call-only replies) and folded reconstruction (57/60, five identical repeats) visible. The latter cannot establish the final-reply target.

### Explore local browser capture on synthetic pages

For E50-T01, test bounded native messaging and two independent reads on synthetic local pages only. The only candidate sites are ChatGPT and claude.ai. The permitted live-site list is empty. The [first site's consumer terms](https://openai.com/policies/terms-of-use/) restrict automatic or programmatic extraction. The [second site's consumer terms](https://www.anthropic.com/legal/consumer-terms) restrict harvesting and automated access without permission. Checked 2026-12-25. Recheck applicable terms, permission and privacy before proposing any live integration. No browsing history, credentials, live text, network listener or remote service belongs in this experiment.

Give the experiment no more standing than a paste. Reading the same response twice does not make it independent. A future permitted capture could corroborate a separately acquired paste only under the source checks above. Keep the first release's capture paths unchanged.

### Prepare a limited local trial

For E51-T01, prepare an owner-only local run before E45, followed by a small invited group of consenting people in audit-sensitive work only after the safeguards pass. Include local hook capture, the vault, recall and brief over standard input and output, plain provenance cues and a minimal record view. Require the Gate C handoff, offline checks, installation, uninstall and erasure on a clean Mac and a pinned build. Exclude hosted accounts, live browser capture, unproven prototypes, sync and telemetry. Each person's data stays on their machine. Only voluntary answers to agreed usability and return questions come back. No conversations or personal details go in the repository. No invitations are sent by this decision.

### Record batches outside the trust core

For E51-T05 allow milestone evidence batches for explicitly listed product and experimental paths under [Milestone batches](../development/INITIATION.md#milestone-batches). Use targeted local checks for product work and isolated checks for experiments. Keep individual claims, exact pins, named evidence and full integration validation. The scan job enforces the path list. Default to full checks and records for mixed, unknown and infrastructure changes, including changes to the guard. The evidence store, vault, rule engine, grading, verifier and scanner always keep every check. Preserve ordinary CI on pull requests and pushes to main.

### Try sealed folder exchange and defer timestamps

For E53-T01 permit an opt-in synthetic folder experiment before accounts. Use the existing offline export as the baseline when only checkable evidence needs sharing. Test exchange for two devices that need the same changing recall view. Allow only sealed synthetic per-device segments containing canonical evidence, place claims, withdrawals, erasure evidence and checkpoints with the public verification material and routing metadata needed to verify delivery. File sizes and delivery times can be visible. Keep plaintext, secrets and unsealed keys on the source machine. Verify updates offline before indexing. Test replay of older backups in both orders. No production sync, external service or account change is approved. Defer E53-T02 and send no root to any timestamp service. E38 still waits for its product decision.

### Try a fact index on four axes in the two spikes

For [E59-T01](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T01-axes-decision.md), the owner answered “Approve the limited trial under those conditions”. Try an index over derived facts by source place, subject, versioned predicate and first valid day. Try turning a question into ranges and assembling a working set from ranges. Keep the work in the lasting-facts and assistant-eval spikes, behind switches off by default.

- Preserve stored bytes, shipped crates, rules and tool results. Use integers only and replay every result from the log. Recheck support and standing. A tainted, withdrawn or erased record supports nothing. Similarity may propose a candidate and cannot admit a fact.
- A place can widen retrieval. It cannot exclude a fact recall would return. A single path range over records as its own retrieval layer and a single number representing a set of facts both stay rejected.
- Keep the index only if it beats plain sorted columns on the new probes or does the same work more simply. The trial leaves the choice of sources and any product change open.

## 2026-12-24

### Every build keeps the similarity model, for now

One part of [E57-T01](../development/epics/epic-57-borrowed-patterns/tickets/E57-T01-patterns-decision.md) was left undecided on 2026-12-23: whether a build may leave the similarity model out. Asked "May a build leave the similarity model out and use the term fingerprint instead?", and then, with a recommendation of no, "Shall I record "no, for now" and close E57-T01, T02 and T03 on main?", the owner answered: "Yes, record no for now and close them - merge and push to main then please".

- **What it means.** No build leaves the similarity model out. The design ships it inside the app, and that stands.
- **Why.** The fingerprint of term ids from [E57-T02](../development/epics/epic-57-borrowed-patterns/tickets/E57-T02-term-fingerprint.md) is no stand-in for it ([finding 02](../development/epics/epic-57-borrowed-patterns/findings/02-term-fingerprint.md), section 1). It finds a near-whole copy of a longer record and little else. On the assistant eval's records, with one word of a copy changed, it found 390 of 552 with 10,108 false matches where the test model found 396 with 2,736.
- **The fingerprint spike** stays where it is, wired into nothing. It still feeds `inferred[]` alone if it is ever used, and similarity still admits no fact.
- **For now.** What would reopen it: a build that cannot carry the model, or a fingerprint measured close to the model on edited copies.
- **Left open.** [E57-T04](../development/epics/epic-57-borrowed-patterns/tickets/E57-T04-formal-check.md), the formal second check: it runs only by hand, so no CI job checks its claim, and what its record may cite is still the owner's to say.

### Merge on the Linux and Windows jobs when no macOS runner comes, for now

On pull requests 62 to 66 and 68 GitHub had no macOS runner to give: the `macos` job was cancelled with no step run, and each run was marked failed though every other job had passed. Told that pull request 68 was waiting on that job alone, the owner said: "with this issue with mac lack of runner, happy we leverage windows or linux for now".

- **What it means.** A pull request the owner has said to merge is merged on its Linux and Windows jobs when no macOS runner takes the `macos` job. The merge commit says that the job did not run. Pull request 68 was merged so.
- **What it does not cover.** A `macos` job that ran and failed is a failure like any other.
- **Tickets.** A record's check reads the conclusion of each job the record cites, not the run's ([ticket records](../development/ticket-records.md)). So a ticket whose record cites no `macos` job can be pinned to a run in which only that job was cancelled, and one that cites the `macos` job, or a test in its report, still needs a run in which it passed.
- **Tried, and not kept.** The owner first asked for the `macos` job to be made unable to fail a run, and it was given `continue-on-error: true`, as the `stable` job has ([pull request 69](https://github.com/Berigny/pneuma/pull/69), closed unmerged). That pull request's own run, [51449755858](https://github.com/Berigny/pneuma/actions/runs/51449755858), met the case: no runner took the job, it was cancelled after 15 minutes with no step run, every other job passed, and the run was still marked failed. The line covers a job that runs and fails, not one GitHub cancels for want of a runner, so it would have given up a run's failure on a real macOS test failure for nothing. Shown that, the owner chose: "Record decision only". The workflow is unchanged, and a run still shows as failed when no macOS runner comes.
- **Not taken up.** Moving the `macos` job to a workflow of its own would let the main run conclude without it; the workflow rules, the test report, the record check and the CI contract all take the job to be part of the main run. Nor were GitHub's Intel macOS runners tried.
- **For now.** The owner's words. No date is set.

### Gate C scale recheck

The Linux scale job at `ed47ad1` met the F6.3 limits at 8,000 and 50,000 records. At 50,000 records capture-wait was 219.100 ms p95 over 200 full 200-event idle batches, recall was 44.474 ms p95, and snapshot load was 0.856649 s p95. Peak memory added by a load was 104,345,600 bytes against 256,000,000, and index memory was 80,912,384 bytes against 300,000,000. The quote check belongs to its later stage. The macOS job did not start. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420)

The exact index continues to use the saved snapshot and rebuild it from the log when needed, as in question 11. Question 23's scale job runs nightly or by hand. The separate 50,000-record review job confirmed equality of loaded and rebuilt recall at `1f82426`, outside the timing sequence. The E09-T03 Result retains the two subsequent timed recall misses and links the comparison. This recheck goes to the Gate C reviewer with the Epic 48 handoff. [E09-T03](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md#passing-scale-job-on-main) · [Snapshot recall job](https://github.com/Berigny/pneuma/actions/runs/51483987420/job/159103216861)

### Five answers on the third audit's work

With eleven tickets of epics 54 to 57 built and open as pull requests 62 to 65, the owner was asked five questions and answered: "1. Merge, 2. Build, 3. 256. 4. Install 5. Yes". Each question, and how its answer is read:

1. **Merge pull requests 62 to 65 into main once each one's CI passes, or hold them for review?** Merge. All four were merged with merge commits on 2026-12-24. Every CI job had passed on each but the macOS one, which no runner took, so no ticket is closed by those runs.
2. **[E54-T04](../development/epics/epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md), the snapshot read in pieces: withdraw it, or build it anyway?** Build. The owner had the figures that it would save 31 to 63 MB of a 184 MB peak and asked for it all the same. It gets a sealed form of its own under a new format id, for the exact index's snapshot alone; the other derived stores keep `pneuma-snapshot/0`.
3. **Lower the most memory a load may add from 512 MB, now that the peak is 184 MB?** 256 MB (256,000,000 bytes) at Gate C's 50,000 records, in place of the 512 MB of 2026-12-22. At 50,000 records a load added 183,750,656 bytes (scale run [51338185804](https://github.com/Berigny/pneuma/actions/runs/51338185804)). The scale job judges the peak on Linux and fails past it.
4. **May a solver be installed on the owner's Mac for [E57-T04](../development/epics/epic-57-borrowed-patterns/tickets/E57-T04-formal-check.md)?** Yes. Z3 5.5.0 was installed as the Python package `z3-solver` 5.5.0.0 in an environment of its own outside the repository. Nothing in the build, the tests or CI uses it.
5. **Should AGENTS.md gain the line that [E55-T03](../development/epics/epic-55-place-paths/tickets/E55-T03-arithmetic-limits.md) drafted?** Yes. It is added under Meaning as drafted.

## 2026-12-23

### The third audit's epics go ahead

Shown the four epics planned from the third audit ([roadmap](../development/roadmap.md#0b-work-from-the-third-audit)) and the three decisions they wait on, the owner answered: "Please just go ahead and implement all those new epics". The answer is read as follows, and the owner may correct any of it:

- **The index's snapshot** ([E54-T02](../development/epics/epic-54-snapshot-in-pieces/tickets/E54-T02-snapshot-format-decision.md)). It gets a compact body and a sealed form read in pieces, each under a new format id. A snapshot in the old format is stale: the index rebuilds from the log and nothing reads the old file as good. The idempotency map and the other derived stores keep `pneuma-snapshot/0`. The limit on what a load may add stays at 512 MB (2026-12-22) until the scale job reports the new format's figures, and a lower limit is then the owner's to set. The answer came before E54-T01's figures. They are still measured first, and a figure that shows the format would not help comes back to the owner before it is built.
- **A finer `near` and the spread notice** ([E55-T04](../development/epics/epic-55-place-paths/tickets/E55-T04-near-decision.md)). Both may be tried behind a switch, outside the shipped order, once recall in full arrives. Shipping either still needs the comparison and a new recall version. Not decided: whether AGENTS.md gains a line for the limits of E55-T03. The ticket drafts it and the file stays as it is.
- **Patterns from another tool** ([E57-T01](../development/epics/epic-57-borrowed-patterns/tickets/E57-T01-patterns-decision.md)). All three may be tried as spikes: the fingerprint of term ids, what a record still needs for its next grade, and a formal second check of the rule engine. Nothing is copied from or linked to that tool, and none of its source is read. Its own pages, read on 2026-12-23, give AGPL-3.0 for the tool and LGPL-3.0-or-later for its rule engine; its repository pages could not be read. The rule engine keeps reporting an unresolved conflict as undecided. Not decided: whether a build may leave the similarity model out. The design ships it inside the app until the owner says otherwise.

### The trial may share one memory across chats and devices

Asked whether one memory could serve every chat, the owner answered: "We can use a git repo as an option to use across devices; can you try that and fix lock (as optional too)". [E24-T09](../development/epics/epic-24-mcp-server/tickets/E24-T09-shared-memory.md) builds both as options of the [thin trial](spikes/mcp-thin.md#one-shared-memory). The answer is read as follows, and the owner may correct any of it:

- **For the trial only.** Scripted or trial text, in throwaway projects. What may leave the machine in the product stays with [E53-T01](../development/epics/epic-53-durable-across-years/tickets/E53-T01-durability-decision.md).
- **Off unless asked for.** `--shared` and `--git` each have to be given.
- **What may leave the machine:** sealed hook entries, with their times and sizes, and each device's public keys. The memory's key leaves only sealed to a device the person let in.
- **One memory is one memory.** Claude Code and Codex read each other's records in it, since the owner uses one on each device.

The owner then pointed to two earlier projects "for how it does this by providing a DID for the agent that is minted on the [record] it writes, as the human too", and answered "Yes please" to adding this before the trial on two computers:

- **Ids.** The person has one random id, and each client on each device its own, in the forms a record's actor takes. The setup makes them. No model is asked who it is, and no id comes from a name or an address.
- **Stand-ins only.** They are not the DID that an account will give ([auth.md](auth.md)), and no record holds them. A captured reply is still written under the app's own id. Changing that changes a record's format, which stays the owner's to decide.
- **Signatures.** Each shared entry is signed by the device that wrote it. That shows which installed client on which device sent it, not which model wrote the words.
- **Joining and leaving.** The first device lets another in by a code the person reads on it, and can put it out. No key file is copied.

### Prompts are graded as replies are

The owner decided that "prompts would need to adopt the same grading as replies", and, asked what stands for the constraint half, answered "Yes, use transcript". A prompt takes the reply's four counts, levels, grades and windows, each counted from the prompt's own evidence:

- **Intact:** the same six checks.
- **Linked:** its unique turn id, the reply that names it, and the turn before that reply.
- **Constraint:** the client's transcript holding the same prompt. Without it a prompt has no constraint item and is Collapsed, so recall never serves it.
- **Adaptation:** the project setting and the next prompt; the person's own acts once an act may name a prompt.

A prompt never takes its reply's grade or taint label, nor lends its own. [E52-T08](../development/epics/epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md) prototypes the grading behind a switch and [E52-T07](../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) measures it on and off. The shipped rules, where a prompt carries no grade ([state.md](contracts/state.md), section 4.1), change only after that, under a new rule version (item 3 below).

### Lasting facts: which prototypes go ahead

Asked the six questions of [E52-T01's proposal](../development/epics/epic-52-lasting-facts/findings/01-proposal.md), each with a recommendation, the owner answered "Yes, do both": record the recommendations as the owner's decisions, and add the term-order requirements below.

1. **Prototypes.** E52-T02 to E52-T06 go ahead, with a new [E52-T08](../development/epics/epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md) (prompt pairs), each in a spike outside the shipped rules. The limits: no stored byte changes; similarity never admits a fact; a tainted, withdrawn or erased record supports nothing; integers only; every result can be replayed from the log.
2. **The taint label on hits** is a fix, since design section 7 already requires it. It is an acceptance criterion of [E15-T01](../development/epics/epic-15-recall-in-full/tickets/E15-T01-exact-half.md).
3. **Prompts in the shipped recall** are decided after [E52-T07](../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) measures E52-T08.
4. **Pastes.** A Collapsed paste stays out of recall until a second copy can check it, as the design has it. The browser extension ([Epic 50](../development/epics/epic-50-browser-capture/README.md)) is a possible source of that copy and keeps its own decision.
5. **Prompts on the card path.** The person's prompt comes from the host's own data, where a host passes it. A prompt relayed by the model is not minted as the person's. The extension waits on Epic 50's decision.
6. **RULE-52-01** means that every finding of E47-T03 goes to a prototype, a ticket or a decision.

### The record tree's order of terms

A review of the design's number theory asked what orders the term ids in the record tree (design section 8). Nothing did: ties between records were settled, the order of terms was not. In the same answer the owner approved three requirements:

- the order of terms is named and versioned with the rules;
- one order holds throughout a measuring window, since a saturation mark counts new branches and a changed order would move them;
- the cost of working out the order is bounded.

[E46-T03](../development/epics/epic-46-category-experiments/tickets/E46-T03-branch-study.md) compares the orders under these requirements, and [E30-T06](../development/epics/epic-30-categories/tickets/E30-T06-record-tree.md) builds the one chosen. No order is chosen yet.

## 2026-12-22

### Memory a snapshot load may add

The owner set the most memory a load of the exact index's snapshot may add at its peak to 512 MB (512,000,000 bytes) at Gate C's 50,000 records, answering "Yes go with that for now". It is a short spike at open, apart from the 300 MB the indexes may hold after it. At 50,000 records the load added 427,130,880 bytes at its peak (scale run [50997228538](https://github.com/Berigny/pneuma/actions/runs/50997228538)), most of it the 200 MB snapshot held encrypted and decrypted at once. A lower limit means decrypting the snapshot in pieces, which needs a new sealed snapshot format. The scale job judges the peak on Linux and fails past it. The limit is looked at again when the full eval runs over five simulated years ([E47-T04](../development/epics/epic-47-assistant-eval/tickets/E47-T04-full-run.md)). [E48-T03](../development/epics/epic-48-compact-index/tickets/E48-T03-compact-snapshot.md)

### Acceptance scope for capture, taint and folder sync

The owner asked to plan the completed-reply comparison, a taint check across sessions, and folder sync building on the existing portable evidence records. The plans put the checks in [E49-T04](../development/epics/epic-49-capture-card-reliability/tickets/E49-T04-host-rerun.md), [E14-T05](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md) and [E53-T03](../development/epics/epic-53-durable-across-years/tickets/E53-T03-folder-sync.md).

### Ordinary CI triggers

The owner approved running the full ordinary CI suite on pull requests and pushes to `main`. Use `gh workflow run ci.yml --ref <branch>` when a standalone branch needs CI evidence. The nightly run, manual scale runs and PR mutation checks continue on their own triggers. [CI contract](contracts/ci.md#13-the-scale-job) · [Process tiers decision](../development/epics/epic-51-first-users-sooner/tickets/E51-T05-process-tiers.md)

## 2026-12-21

### Exact index snapshot load before Gate C

The owner moved the thin exact index's sealed snapshot path and its load timing to [E09-T09](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T09-snapshot-load.md). [E09-T03](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) measures that path on the 50,000-record Linux run, including the actual open-time root check. It keeps the 2 s load limit and the separate 60 s rebuild limit.

[E15-T01](../development/epics/epic-15-recall-in-full/tickets/E15-T01-exact-half.md) takes the snapshot path from the Epic 09 handoff and checks it with full recall after its existing handoffs.

### Acceptance scope for E44-T04

The owner approved the wording at `56e45e2` on 2026-12-21. The guarded synthetic cases require a held trust conclusion in both engine versions. The shipped evidence batch has its own criterion for verified matches, refusal explanations and the effects of a person's taint clearance. The approval concerns the ticket's acceptance wording. [E44-T04](../development/epics/epic-44-replay-and-admission/tickets/E44-T04-admission-cases.md#acceptance-criteria) · [Earlier disputed criterion](../development/epics/epic-44-replay-and-admission/findings/01-admission.md#earlier-disputed-criterion)

## 2026-12-18

### Owner's decisions: `rustix`, the test signing identity and the old tokens

Asked to accept `rustix` in the vault, to run E22-T02's signing check and to revoke the tokens behind the deleted secrets, the owner answered "Yes for testing for now, later need Windows solution", "Yes for testing too" and, for the tokens, "Yes".

- **`rustix` in `pneuma-vault`.** Accepted for testing, on Apple targets only, as [E09-T05](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md) added it for a plain `fsync` ("Readings of the batched syncs", 2026-12-17). Windows needs its own way to flush a capture batch once; it is part of [E32-T01](../development/epics/epic-32-windows-linux-and-mirror/tickets/E32-T01-windows-and-linux-builds.md)'s durable writes, measured before they are relied on.
- **The signing identity.** The self-signed certificate made on the owner's Mac, trusted once for E22-T02's run, is for testing only. The shipped binary needs an identity that a fresh Mac trusts ([Epic 25](../development/epics/epic-25-keys-and-signing/README.md), exit check 4).
- **The old tokens.** The owner revoked the tokens behind `PAT11`, `PAT1` and `CER_PAT`, the secrets deleted after Epic 43's review. Nothing in the repository or CI used them.

### Owner's decision: gate C's amendment, a layered fold

Asked after gate C's entry (2026-12-17) found verification, the full recount and the capture wait beyond 3 times their limits, the owner proposed that records settle into layers by grade, as their earlier work did: the better-founded a record, the deeper and steadier its layer, and the fold's working set stays small. Asked whether to build the fold that way, the owner answered "Yes, build it this way". Gate C keeps its 50,000 records and every limit of foundation 5.11; its scope is not reduced, and question 11's SQLite index is not taken.

- **Why the measures fail.** Each item the fold applies derives every record's view again from the whole log (state contract, reading 52). In the scale run the recount's average cost per item rose from 6.3 ms over 3,734 items to 22.7 ms over 6,704 and 95.6 ms over 12,027, so the fold grows faster than the square of the log. The capture wait is the same fold, run by the capturer on what the log gained, and verification runs it again with a scan of earlier items for each event it replays.
- **The layered fold** ([E09-T06](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T06-layered-fold.md)). The grades already are the layers: Durable holds, Established fades on a fixed schedule, Thin rolls off and Disputed expires (design 5). A record whose state cannot change until an item names it is settled, and the fold leaves it as it is: a Durable record, one already rolled off or expired, and a Collapsed one. Each other record carries the period at which it next changes by itself: a Thin record's roll-off, a Disputed record's expiry, an Established record's next fade tick. An item derives only the records it names, those whose period has come, and those whose standing reads a grade that changed. So an item's work follows what the person is doing now, not the length of the log.
- **What does not change.** The layers organise the fold's work and decide nothing. The fold one item at a time still equals the fold from scratch at every seq of every vector log (state contract T17), and a test counts each item's work, not its time, against a bound that does not grow with the log. A time budget decides when work is written, never whether it is: the idle pass and the recount already write in batches and resume, and no record is passed over because the machine is slow, so every grade still replays from the log, the rule version and the model version.
- **Verification** (E09-T07). It runs the layered fold once and finds each event's earlier events of its kind and subject through an index, not a scan. It still checks the whole log every run and trusts no stored result. If it is still past 60 s at 50,000 records, resuming from the newest checkpoint is the next step, and that needs the owner first.
- **Then.** The `scale` job is run again by hand at 50,000 records, and E09-T03 closes on that run. Until the layered fold lands, the nightly `scale` job fails, and is left running as the signal.

## 2026-12-17

### Readings of the batched syncs

Found at [E09-T05](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T05-batch-vault-syncs.md), which carries out the owner's choice below to batch the vault's syncs. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Gate C's amendment stays the owner's: the ticket's Result gives the Mac's numbers and chooses none.

- **What "once per batch" means.** On a Mac every `File::sync_all` is a full flush of about 19 ms, whatever it flushes, and a blob file, its folder and `blobs/` were each synced once per blob already, so fewer syncs of the same kind could not make a batch much cheaper. Reading: a capture batch hands each blob file, each blob record's folder and `blobs/` to the drive once with plain `fsync`, which on a Mac does not flush the drive's cache, and flushes the cache once with the key file, since `F_FULLFSYNC` is `fsync` and then a flush of everything the drive holds ([vault.md](contracts/vault.md), section 8.4 and reading 82).
- **Why the key file keeps two full flushes.** A drive may write what it holds in any order. Reading: the key file's temporary file is flushed in full before its rename, so `keys` is never renamed over before its bytes are on the disk, and the vault folder after it, so the commit never reaches the disk before the rename that holds the batch's data keys. With the log's own flush after the commit, which the owner kept, a capture batch makes three full flushes, whatever its blobs, where it made 3n + 3; the vault's own files take two.
- **Plain `fsync` on a Mac.** std exposes no plain `fsync` on Apple targets, where both `sync_all` and `sync_data` issue `F_FULLFSYNC`, and the workspace forbids unsafe code. Reading: `pneuma-vault` takes `rustix`'s safe `fsync` on Apple targets only, already in the lock through `tempfile` and allowed by the `deny` job's licences; Linux keeps std's `fsync` (foundation 3.2 and 4.3).
- **Where the batch is measured.** As E20-T01 measured it: `pneuma-flush-cost` on the 2,000-record vault from seed 193 on `SqliteLog`, flush on and off, three runs each, on the owner's Mac under E20-T01's quiet-machine rule. Reading: the runs before the change are taken again beside the runs after it, on the same day and machine, from release builds of `origin/main` and of the branch, so the two compare under the same load; the meter counts write-outs apart from full flushes (`pneuma-flush-cost/1`, [synth.md](contracts/synth.md), section 9).

What the runs found, from E09-T05's Result: with the flush on, a capture batch took 196 to 199 ms at the median and 274 to 283 ms at p95 before the change, and 80 to 87 ms and 122 to 138 ms after it, within the capture wait's 250 ms for the batch alone. Gate C's capture wait, measured during an idle batch, and its amendment are unchanged by this and stay the owner's.

### Owner's decisions: the Mac flush cost and the signing check

Asked after [E20-T01](../development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md) and [E22-T02](../development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md), the owner answered "Batch the vault's syncs (Recommended)" and "Trust it once, by you (Recommended)".

- **Question 25, the Mac flush.** On the owner's Mac a capture batch with full flushes took about 300 ms at p95, over gate C's 250 ms; about 150 ms of that is `pneuma-vault` flushing each blob, its folders and the key file one by one, and the store's WAL takes about 19 ms. The vault is to flush once per batch rather than once per record, and a receipt still goes out only after its bytes are durable. The store's own flush stays as it is. A ticket of its own changes the vault and measures the batch again on the Mac.
- **The signed binary.** `codesign` refuses the self-signed certificate until it is trusted for code signing. The owner approves that trust in the system dialog for one run on their Mac; the binary is signed and checked with `codesign --verify --strict`, and the trust and the throwaway keychain are then removed. No key, certificate, IP address or machine name is recorded.

### Gate C

**Recheck of 2026-12-25: it holds at 50,000 records on the Linux runner.** Every measure of foundation 5.11 that F6.3 times is within its limit at every size. This is a check of the plan against a run. The owner's decisions that got here are the [layered fold](#owners-decision-gate-cs-amendment-a-layered-fold), the [snapshot load](#exact-index-snapshot-load-before-gate-c), the load-memory limit of 256,000,000 bytes and the acceptance of [Epic 48's handoff](#epic-48s-handoff-accepted-for-gate-c).

**The run.** The `scale` job, started by hand as CI run [51784271680](https://github.com/Berigny/pneuma/actions/runs/51784271680) at commit `c855a64`. It ran on GitHub's `ubuntu-latest` runner, `linux` on `x86_64` with 4 CPUs, from release builds of the pinned toolchain, with seed 193 and the sizes 2,000, 4,000, 8,000, 16,000 and 50,000 records. The whole driver took 1,304 s. The artefact `timings` holds `timings.json`, sha256 `60bc762e897c5f4716bb0f8fd5b2caf616d428eb33c5d2d91fb81a6904b87f27`. No verdict in it is outside its limit.

| Measure at 50,000 records | Limit | Result |
|---|---:|---:|
| `recall`, p95 over 200 queries | 50 ms | 41.309 ms |
| `capture-wait`, p95 over 200 full 200-event idle batches | 250 ms | 185.797 ms |
| `index` load from the snapshot, p95 | 2 s | 1.074527 s |
| Peak memory a load adds | 256,000,000 bytes | 91,222,016 bytes |
| `index` rebuild, p95 | 60 s | 1.929902 s |
| `memory` of the indexes | 300,000,000 bytes | 95,457,280 bytes |
| `verify` | 60 s | 8.155160 s |
| `recount`, total | 60 s | 3.839110 s |
| `erase`, p95 | 5 s | 2.814255 s |
| `similarity`, p95, in each of two processes | 50 ms | 31.253 ms and 31.979 ms |
| `write`, total | report only | 308.62 s |
| `checkpoint`, p95 | report only | 35.632 ms |

**What stays open.**

- **Recall's margin.** Two runs of the scale job alone gave 44.474 ms at `ed47ad1` and 41.309 ms here, within 50 ms. Two runs at `b6e3f58`, with the full-size reply comparison in the same job, gave 68.121 ms and 60.124 ms and failed. That comparison now runs in a job of its own. The nightly job is the watch on this margin.
- **The Mac.** These are Linux timings. No macOS runner took a job on these runs. The same binaries run on a Mac in E20-T02.
- **The quote check** is F7.1's and is not timed here.

**Defaults, as they stand now.**

- **Question 11, index storage.** The default stands: in memory, rebuilt from the log, sealed to a snapshot. Gate C holds, so the SQLite file is not taken.
- **Question 23, the 50,000-record run.** Unchanged: the `scale` job runs nightly and on demand, never on a push or pull request.

**As first recorded, before the amendments.** Foundation 7.2's gate C, recorded at F6.3 ([E09-T03](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). **It does not hold.** Three measures are beyond 3 times their limits at 8,000 records: verification, the full recount and the capture wait. The 50,000-record vault could not be built inside the job. By foundation 7.2 and risk 5, wider work stops until the owner picks the amendment. This records the facts and the options. It is not an owner's decision.

**The run.** The `scale` job ([ci.md](contracts/ci.md), section 13), started by hand as CI run 49943964682 at commit `639e3e4`. It ran on GitHub's `ubuntu-latest` runner, `linux` on `x86_64` with 4 CPUs, from release builds of the pinned toolchain. It used seed 193 and the sizes 2,000, 4,000, 8,000, 16,000 and 50,000 records, inside the driver's deadline of 18,000 s. The artefact `timings` holds `timings.json`, sha256 `f607deb29756da20c4152a172a374100dd5c570f33054e3def6807749291e2ea`, and each measure's line. Every number below is read from that file ([synth.md](contracts/synth.md), section 10). The run step failed with exit 3, as foundation 4.5 asks of the job outside gate C's limits. The table and the artefact were kept.

| Measure | Limit | 2,000 | 4,000 | 8,000 | 16,000 |
|---|---|---|---|---|---|
| `write`, total | report only | 8.17 s | 46.36 s | 425.05 s | 3952.45 s |
| `index` rebuild, p95 | ≤ 60 s | 85.9 ms | 166.7 ms | 346.6 ms | 755.7 ms |
| `recall`, p95 | ≤ 50 ms | 3.3 ms | 4.2 ms | 5.3 ms | 11.3 ms |
| `verify` | ≤ 60 s | 12.48 s | 82.83 s, within 3 times | 817.51 s, beyond 3 times | killed after 5515.05 s |
| `memory` of the indexes | ≤ 300 MB | 27.8 MB | 48.3 MB | 85.5 MB | not run |
| `checkpoint`, p95 | report only | 2.9 ms | 4.7 ms | 7.3 ms | not run |
| `capture-wait`, p95 | ≤ 250 ms | 110.3 ms | 1.83 s, beyond 3 times | 35.09 s, beyond 3 times | not run |
| `recount`, total | ≤ 60 s in all | 23.40 s | 152.21 s, within 3 times | 1150.24 s, beyond 3 times | not run |
| `erase`, p95 | ≤ 5 s | 187.6 ms | 307.1 ms | 637.5 ms | not run |

At 16,000 records the vault took 3952 s to write, and verification was killed at the deadline after 5515 s. No measure ran at 50,000 records.

- **Similarity.** Over 50,000 seeded entries of 384 numbers the p95 was 32.5 ms in the first process and 33.4 ms in the second, within 50 ms. The two lists were identical.
- **Gate A's fate cases**, reading 54, are reported only:
  - two candidates under one key for each of 8,000 records: 0.34 s;
  - one record with n unranked heads: 0.87 s at 1,000, 3.68 s at 2,000, 16.25 s at 4,000 and 63.62 s at 8,000, about four times per doubling, so the comparisons grow with the square of the heads as the reading says;
  - n standing supersessions of one target: 0.63 s at 8,000, 2.33 s at 16,000 and 8.97 s at 32,000;
  - 8,000 supersessions with 8,000 contradictions: 8.18 s.
- **Not measured.** The index load from a snapshot (limit 2 s): no snapshot is written yet. The quote check is F7.1's.

**What the numbers show.** Each smaller plan is a prefix of the 50,000-record plan, so each vault is the start of the 50,000-record vault ([synth.md](contracts/synth.md), reading 38). A measure whose work grows with the log takes at least as long at 50,000 records as at 8,000. Three measures are therefore beyond 3 times at 50,000 too:

- **Verify** grew 6.6 times from 2,000 to 4,000 records and 9.9 times from 4,000 to 8,000, faster than the square of the records. At 8,000 it is 13.6 times its limit.
- **The full recount** is `pneuma-state`'s fold item by item: 6.5 times, then 7.6 times, and 19.2 times its limit at 8,000. This is state reading 52's cost, which the incremental fold was to remove.
- **The capture wait.** At 8,000 records its p95 is the capturer's fold of what the log gained after the idle batch: a fold p95 of 34.32 s, against an idle batch p95 of 54.5 ms and a capture p95 of 1.40 s.
- **The capture wait on a Mac.** These are Linux timings, where a sync is `fsync`. E20-T01 found that on the owner's Mac, where each sync is a full flush (`F_FULLFSYNC`), one capture batch of the 2,000-record vault takes about 300 ms at p95 with the flush on: 300.7, 301.4 and 304.4 ms in three runs, against 61.4 to 64.1 ms with it stubbed out ([E20-T01](../development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md), Result). That is past the capture wait's 250 ms on its own, before any wait for an idle batch or a fold, so an incremental fold alone would not bring the capture wait within its limit on a Mac. Question 25's amendment stays the owner's, as E20-T01 left it, and is not chosen here.

The same fold makes the vault slow to write: 425 s at 8,000 records and 3952 s at 16,000. So the 50,000-record vault cannot be built inside the job's six hours until the fold is incremental. The index rebuild, recall, erasure, memory and similarity are within their limits at every size reached. They stay unproven at 50,000 records.

**The options, for the owner** (risk 5; state reading 52):

1. Finish the incremental fold that state reading 52 left to F6.3. The fold would keep each record's evidence, place and grade between seqs and derive only what an item changes. This is the cost behind the recount, the capture wait and the build itself.
2. Incremental verification: verify from the last checkpoint and replay only the items since, keeping what an earlier run established. This is the cost behind `verify`.
3. A persistent index in a SQLite file with the exact `rusqlite`, question 11's fallback. The numbers do not call for it: the index's own measures are within their limits at every size reached, and the measures that fail are the fold's and verification's.
4. A smaller scope: a limit, or a size of vault, that the owner accepts in place of foundation 5.11's.

Options 1 and 2 together cover each measure that fails. Until the owner picks, the nightly `scale` job fails, as foundation 4.5 asks of it.

**Defaults taken.**

- **Question 11, index storage.** Default: in memory, rebuilt from the log, sealed to a snapshot; a SQLite file only if gate C fails. The plan's reading is that the default stands. Gate C fails on the fold and on verification, not on the index: its rebuild, recall and memory are within their limits at every size reached. Whether the failure takes the SQLite file is among the owner's options above. The snapshot and its 2 s load are not built yet, so they are not measured.
- **Question 23, the 50,000-record run.** Taken at its default. The `scale` job runs nightly and on demand, never on a push or pull request. Each push runs only the 2,000-record determinism check ([ci.md](contracts/ci.md), section 13; [synth.md](contracts/synth.md), section 7).

### Readings of the flush cost

Found at [E20-T01](../development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md): readings of the plan where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change either. Question 25 itself stays the owner's: the ticket's Result puts it with the Mac's numbers.

- **Where the flush is timed.** E09-T03's `scale` job and timing binaries do not exist yet. The flush is timed on the generated vault of [synth.md](contracts/synth.md) section 7, 2,000 records from seed 193 on `SqliteLog`, written through the runner's capturer with a durability seam that counts every sync and either flushes and times it with `sync_durable` or stubs it out (section 9, reading 36). A batch's time is the capturer's write alone, from the event to its receipts.
- **Which call `sync_durable` makes.** A test in `pneuma-vault` reads the call from the error the system gives for `/dev/null` and a pipe, which on a Mac differs between `fcntl(F_FULLFSYNC)` and `fsync`, and the `macos` job runs it on each push; the `fcntl` command, `F_FULLFSYNC` (51), is read from the release binary's disassembly at the pinned Rust (synth reading 37; [vault.md](contracts/vault.md), section 5.3).

### Owner's decisions on the review of Epic 43

The review of Epic 43 ([finding 02](../development/epics/epic-43-own-evidence-store/findings/02-review.md), at E43-T99) left its "must" and "should" findings for the owner, each with a recommended choice. The owner's words: "Please merge and push latest then do all recommended fixes". So each takes the recommended choice:

- **R01, plans that named CER as a live dependency.** Every plan that is not yet done now says that the evidence store changes only through this app's tickets and keeps its record formats' ids and bytes, and names CER only as where the store came from: the entry lines of sixteen epics' contracts, RULE-20-02, RULE-23-05 (the binary ships the repository's `LICENSE` and `NOTICE`, which carry CER's notice), RULE-39-03, and the tickets E20-T01, E20-T99, E22-T02, E23-T04, E25-T01, E29-T01 and E39-T01. The plans of epics already done keep their text, as the record of what ran.
- **R02 and R06, RULE-43-06.** The rule stands as written, wider than the decision below: a mutant that changes only what the store does for root is caught by the crate's tests run as root in the `mutants` workflow (ci reading 55), and copied code may change only to let a test reach a mutant (a hook point that does nothing outside the crate's own tests) or to drop an equivalent mutant cargo-mutants cannot exclude, keeping every byte the code writes. Its time bound is worded as ci reading 54 has it: every test binary of `pneuma-evidence`, `pneuma-coordinate` and `pneuma-log`, and `pneuma-store`'s unit tests.
- **Finding 01 and R04, the lints.** The four crates stay off the pure-crate list, with the workspace lints they do not meet named in their manifests, and `unwrap_used` stays off in all four, since each use outside tests follows a check of the same value. `unsafe_code` in `pneuma-store` is to be denied in its manifest and allowed, with its reason, only on the five blocks that call `libc`, which changes no byte the crate writes.
- **Finding 01 and R08, the kept list.** `scan/kept.toml`, which pins by SHA-256 the vectors the scan would otherwise refuse, is how the scan passes CER's 20 deliberately broken vectors (scan contract, section 4.4 and reading 52).
- **R03, the secrets.** The repository secrets that were set for CER's token, `PAT11`, `PAT1` and `CER_PAT`, were deleted on 2026-12-17; no workflow named them. Revoking the tokens behind them is the owner's step on GitHub.

### Owner's decision: the copied crates meet the mutants bar

E43-T01 copies four crates into the workspace ([Epic 43](../development/epics/epic-43-own-evidence-store/README.md)), and its pull request's `mutants` run mutates all of their code, which CER's own tests were never held to. That run found mutants the copied tests miss, and [finding 01](../development/epics/epic-43-own-evidence-store/findings/01-copy-and-rules.md) left the owner to choose between new tests and exclusions. The owner's words: "Yes write those tests". So the four crates stay in mutation testing and meet the bar every crate of the app meets (the mutation policy, 2026-12-09): each mutant their tests miss is killed by a new test in the crate's own tests, or excluded in `.cargo/mutants.toml` with its reason only when it cannot change behaviour, and E43-T01 does not merge until its pull request's `mutants` run passes. A new test adds cases and changes no copied logic.

### Owner's decision: the signing identity for E22-T02

Epic 22's contract left the signing identity of the shipped binary to the owner ([E22-T02](../development/epics/epic-22-security-and-platform/tickets/E22-T02-signing-check.md)). The owner's words: "for epic 22; use the mac IP address as machine credential identity assurance with owner (me) approval for this delegation". An IP address cannot sign code and is weak as identity assurance, which was explained, and the owner then chose "Self-signed on this Mac (Recommended)". So the identity is a self-signed code-signing certificate for this machine, approved by the owner as its identity: made on the Mac in a throwaway keychain, free and offline, and not trusted by Gatekeeper on other Macs. No key, certificate, IP address or machine name is recorded. E22-T02 found that `codesign` finds no identity in the certificate while it is untrusted, so signing with it waits on the owner's choice of how the certificate is trusted on the Mac (the ticket's Result).

## 2026-12-16

### Owner's decisions on the F5 milestone review

The F5 milestone review ([finding 03](../development/epics/epic-08-erasure-and-recovery/findings/03-milestone-review.md), at E08-T99) left five "should" findings for the owner, each with a recommended choice. The owner's words: "Take all five". So each takes the recommended fix:

- **L01, withdrawals across a restore.** The anchor file carries the person's `withdraw` and `restore` acts as it carries erasure tombstones, and a vault opened with it writes again each act the restored log lacks. Until that holds for a file, `RestoreCheck` says that acts after the backup cannot be restored.
- **L02, the store key across a restore.** The store key's seed is sealed in the key file, so a restore from the recovery secret alone recovers it and checkpoints work after a restore. This changes the key file's format and its vectors.
- **L03, a capturer kept across an erasure.** On resume the capturer drops erased records from its copy index, and from wherever else it can still name an erased record.
- **L04, the event of an erasure re-applied.** An `erasure-reapplied` event's subject must be an `erasure` record: the fold's reference table gives the kind its row, and a verifier log rule checks that the event shares its tombstone's write batch.
- **L05, a withdrawal's copies.** Capture lists a withdrawal's matching copies with the withdrawal, so the app can offer to withdraw each; nothing is withdrawn with it.

### Owner's decision: drop CER, and take its evidence store into the app

The owner chose to drop CER as a dependency. The app no longer fetches CER at a pinned commit; the four parts of it the app uses, the evidence core (canonical JSON, time, objects and digests), coordinate/0 codes, the store/0 log and the SQLite store, are copied into the app's own workspace from CER commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` and become the app's own crates. CER is published under Apache 2.0, the same licence as this app, so the copy keeps CER's licence and its notice and says which files came from it and that they have changed since. The owner chose copying over rewriting only the parts the app uses, because the code that wrote every existing vault and vector is the code that stays. The record formats keep their ids (`evidence/0`, `store/0`, `coordinate/0`) and their bytes: a record, hash, root or code the app wrote before the move is what it writes after it, and the vectors CER and the app already pass prove it before the git dependency goes. The CI token for CER, the fetch of CER in the `node` job and the CER section of the rules for changing the app go with it. Planned as Epic 43.

### Owner's decision: withdrawal as the everyday act, erasure kept for secrets

The owner prefers an append-only, immutable vault, where taking a record out of use is a matter of access rather than destruction, as the dss codebase does with a redaction entry that points to the original and changes its metadata. The owner chose both: the person's everyday act is to withdraw a record, an appended event that hides it from recall, `get` and the brief and can be undone by a later restore, and keeps its content; erasure, which shreds the blob key and deletes the blob, stays as the rare act for a captured secret or a request to delete someone's data. Design 6 ("Withdrawal and erasure"), its recall step 6 and the first slice's viewer now say so. The erasure tickets already closed, E08-T01 to E08-T06, stand as built; withdrawal is planned as a new Epic 08 ticket.

### Readings of erasure across a restore

Found at E08-T07 ([E08-T07](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md)): readings of design 6's "Erasure" and the ticket where the design and foundation are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in the [vault contract](contracts/vault.md) (readings 72 to 79 and section 17), the [synth contract](contracts/synth.md) (reading 35 and sections 4.10 and 6.4) and the [profile contract](contracts/profile.md) (reading 1).

- **The anchor file's format changes.** It is now `pneuma-anchor/1`, which adds a `tombstones` member: every erasure tombstone the checkpoint covers, in seq order, each with its seq, its id, its entry's canonical text, its object and the inclusion proof of its entry against the signed root. The vault writes `/1` only and still reads `pneuma-anchor/0`, F5.3's format. The offline check also checks each listed tombstone, so an edit of one fails as `signature`; a list with a tombstone left out cannot be seen offline, since a proof shows inclusion and not absence.
- **Behind.** A vault opened with `Vault::open_with_anchor_file` compares its log with the file after the key file is opened and before the log is read into memory. The log is behind when its head ends before the file's size, or it holds no object of a listed tombstone's id.
- **Re-applied from the tombstone alone.** Each listed tombstone the log lacks, whose record the log holds as a blob record no tombstone names, is re-applied in the anchored seq order through the erasure's own six steps, then one batch: the tombstone, written again byte for byte from the record its object holds, and an `erasure-reapplied` event naming it. A tombstone whose record the restored log never held is not written.
- **A new profile kind.** `erasure-reapplied`, the 24th, after the `session` kind, subject the tombstone's id, actor the ingester, with inline `seq` and `size`. It changes the profile's schema list and the vectors that count its kinds, and no other kind.
- **What the vault says.** `RestoreCheck`: `Checked` with the file's verdict, `Behind` with the verdict after and the erasures re-applied, or `Unchecked` with why: no file, a file of another log or that fails offline, a `pneuma-anchor/0` file, or one older than the log's last erasure. The vault still opens and reads when unchecked. After a re-application the verdict stays a mismatch, the rolled-back notice, at every later open with the same file.
- **The scenario's steps.** The scenario runner adds `backup`, `anchor` and `restore`. A backup copies the closed vault's folder and opens it again; a restore copies the backup into a folder of its own and puts the key back from the recovery secret the step carries. Both need a log on disk, so `restore-after-erase` runs on `SqliteLog` only, and the vault's restore tests too.
- **The ticket's command.** Its verification names `cargo test --locked -p pneuma-synth --test scenarios -- restore-after-erase`, but the crate has no `scenarios` test target and a test name cannot hold a hyphen; the scenario's test is `cargo test --locked -p pneuma-synth --test restore_after_erase`.

### Readings of withdrawal

Found at [E08-T08](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T08-withdrawal.md): readings of design 6's "Withdrawal and erasure", made under the owner's decision above where the design is silent. They are the plan's readings, not the owner's decisions, and the owner may change them.

- **An act, not a new kind.** A withdrawal and a restore are acts of kinds `withdraw` and `restore`, as the person's clearing of taint is: by the person, naming one record and none `with` it, at the capture clock ([profile](contracts/profile.md), reading 38). A 24th kind would add a schema, a hash and a path through the fold for the same shape. The act schema's hash changes, and with it the id of every act record in the vectors.
- **Withdrawn is the latest act.** A record's view gives `withdrawn` when the latest `withdraw` or `restore` naming it, by seq, is a `withdraw`. Neither act counts an item, and neither is a copy, reuse or attach, so no grade, count, standing, place or link changes, and nothing becomes due ([state](contracts/state.md), reading 58).
- **Uses still count.** A later quote or use of a withdrawn record counts as before: the withdrawal is the person's choice of what is served, not evidence against the record. The owner may prefer that a withdrawn record gain nothing while withdrawn.
- **Recall skips it by a rule.** The recall set's enum `state` adds `withdrawn`, and an overturn condition of that name keeps such a record from `eligible`, in a new version of the set under its id with a new hash; `why_not` lists it after `erased` ([decide](contracts/decide.md), reading 91; [recall](contracts/recall.md), reading 19). The spike's `get` refuses it with `withdrawn`, as it refuses an erased record with `erased`.
- **Capture's refusals.** With no person set, either act is `record`, so no model's hook, flag or tool can withdraw or restore, and the spike lists no tool that does. A withdrawal or restore of an unknown record is `record`, of an erased record the new code `erased`; a withdrawal of a withdrawn record is `already-withdrawn`, and a restore of one not withdrawn `not-withdrawn`, so the log holds no act that changes nothing. Each is written alone, with no lineage event after it ([capture](contracts/capture.md), reading 51).
- **The verifier.** It replays both acts as it replays any act, with no finding, and does not list withdrawn records: what is served is recall's ([verify](contracts/verify.md), reading 20).
- **Left for later.** The viewer's withdraw and restore controls, and lineage shown beside a withdrawal, are [Epic 27](../development/epics/epic-27-viewer/README.md)'s; the brief, which arrives with F9, reads the same skip.

### Readings of capture settings and recorded gaps

Found at [E14-T07](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md): readings of design 6's "Gaps are recorded" where the design and foundation are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [capture.md](contracts/capture.md) (section 11, readings 52 to 56) and [profile.md](contracts/profile.md) (reading 39).

- **Capture on and off.** `capture-on` and `capture-off` are `setting` records whose `capture` is `on` or `off`, so no new kind. The project's replaces the scope's latest project setting; a chat's off replaces the setting that minted its key, and a chat's on is its capture mode, which mints a new key. A switch to the state in force writes nothing.
- **What off drops.** While the project's capture is off, a turn's hook events (prompt, stop, edit, display copy, tool use) write nothing and are not met, so the next turn shows the gap; the session's end is still taken. Pastes, cards, acts, flags, starts and ticks are taken, but a card of a chat whose capture is off is dropped. The owner may prefer the hooks themselves to stop; the drop holds either way.
- **A recorded gap.** A 25th profile kind, `not-captured`, after `erasure-reapplied`, its subject the session's key, `{client, cause, after, before}` naming turn keys only. Turn close writes it first in the batch of the turn whose client names a turn before it that the capturer never met. The session record gains `gaps`, `visible` when the client gives the turn before each turn and `hidden` when it gives none, so a client with no ids says gaps cannot be seen. `session@1`'s hash changes, and with it every session record id in the vectors.
- **The gap causes.** Four, read by plain code from what the capturer knows when the turn is first met: `capture-off` when the project's capture went off since the session's turn before was met; `hook-lost` when the capturer had met the session, with capture on; for a session first met at a turn naming one before it, `app-not-running` when the log held no capture at start and capture never went off, and `unknown` otherwise, as after a restart, when the capturer cannot tell a turn it missed from one an earlier run captured. A cause is likely, not a finding.
- **Late turns.** A turn written late, from the hook spool ([E23-T02](../development/epics/epic-23-app-and-ingester/tickets/E23-T02-hook-spool.md)) or after its turn closed, is met when it arrives, so a turn naming it after that shows no gap. A spooled turn that arrives after the turn naming it has closed cannot take back the gap, since the spool drains before live events.
- **A gap counts nothing.** No fold reads `not-captured` for a count, grade or link, and a switch is read only as the setting it is: a gap moves no grade, count or recall result, and is never an abstention.
- **Which clients give the turn before.** [E19-T01](../development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) has not run. The thin MCP spike reads Claude Code's `prompt_id` as the turn id and the transcript at a stop, whose user lines carry a `promptId`; the turn before is the previous user line's `promptId`, or the first turn when there is none. The spike gives `Prior::NotGiven` today, so its sessions say `gaps: hidden` until it maps that.

### Readings of session lineage

Found at [E14-T06](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md): readings of design 6's "Session lineage" and design 9's "Reported facts" where the design and foundation are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [capture.md](contracts/capture.md) (section 10, readings 48 to 50), [profile.md](contracts/profile.md) (reading 37), [state.md](contracts/state.md) (reading 57), [decide.md](contracts/decide.md) (reading 90) and [reason.md](contracts/reason.md) (reading 73).

- **A start event.** A fourteenth hook event, `SessionStarted`, carries the parent session a client's hook input names and how the session was made from it, `continued`, `forked` or `resumed`. It writes nothing on its own; the first start of a session holds.
- **A session record.** A 23rd profile kind, `session`, so no other kind's schema or record id changes, written last in the batch of the session's first hook capture: `{client, how, parent, why-not}`, `how` `not-given` when no parent was named. A paste, a card and the person's acts write none.
- **Not given, with a reason.** A parent the capturer never wrote a record of is `never-captured`, and a chain of parents that comes back to a session it passed is `loop`; each keeps `how` and leaves `parent` empty. The capturer keeps the starts in memory as it keeps sessions, so after a restart a fork's parent is `never-captured`.
- **Counting by family.** The state fold reads each session's family, the oldest session its chain of `session` records reaches, as of each evidence batch, walking the chain again so a hand-made log with a loop or an unknown parent counts each session alone. The evidence batch gives a record's `family` beside its `session`; the builder keys `already_counted` by it, and a `counted` entry's session is the family. Taint stays per session.
- **The `reported` origin.** A fifth predicate origin, under `pneuma-reason/1` only: a given fact that never rests on checked facts, so `inferred-only-counted` refuses a counted rule on reported and inferred facts alone. Under `pneuma-reason/0` it is `bad-value`, so the six shipped sets keep their engine and hashes. No shipped predicate is reported: the session facts the evidence set reads are checked facts plain code computes from the log's keys.
- **Which clients give a parent.** [E19-T01](../development/epics/epic-19-client-tests/tickets/E19-T01-claude-code-hooks.md) has not run. Read from Claude Code's hooks reference on 2026-12-16, as E24-T06's readings above record: no hook input names a parent session id. `SessionStart`'s `source` (`startup`, `resume`, `clear`, `compact`) says how a session began but not from which session, so the thin MCP spike, which has no start entry, writes every session's record `not-given`, and nothing maps `source` to a parent the client did not give. If a later hook gives the parent's id, `resume` would map to `resumed` and `compact` to `continued`. Codex CLI, Cursor and the desktop app are untested here and are treated as giving none until E19's tickets say otherwise.
- **Left for later.** The `lineage` view and the `session://` resource, which show the parent and a model's name as reported, are [E15-T04](../development/epics/epic-15-recall-in-full/tickets/E15-T04-views.md)'s and [E24-T02](../development/epics/epic-24-mcp-server/tickets/E24-T02-read-tools.md)'s, and neither exists yet. The vault's export writes each record as it is, so a session's record goes out with the relation its client reported. A turn's model name is captured today as the `model` label only, not as a value, so there is no model name to label; a step that captures it names it `reported` in any set that reads it.

### Readings of taint sources

Found at F8.1c ([E14-T03](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T03-taint-sources.md)): readings of design 7's "Taint" and design 12's item 7 where the design and foundation are silent. They replace the thin capture's refusal of a taint source's tool with `later-step`. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in the [capture contract](contracts/capture.md) (readings 44 to 47 and section 9), the [decide contract](contracts/decide.md) (readings 88 and 89), the [state contract](contracts/state.md) (reading 55) and the [profile contract](contracts/profile.md) (reading 36).

- **A read taints at once.** A tool use of a kind the evidence set's `taint_sources` lists is kept with its turn, and its session's `taint` event is written at once, alone, after any turn its arrival closed. Every reply of the session closed after it is tainted to the session's end, and none closed before it. A second delivery is known by a keyed hash and writes nothing. A late tool use still taints.
- **A model's flag** is the event `TurnFlagged`, naming a turn the capturer's fold grades (`record` otherwise) of the flagging session's own (`not-own-session` otherwise, the `why_not` the tool returns). It writes a `taint` event of source `flag` naming the turn, so the turn and every later turn of the session are tainted. A flag writes no grade and clears nothing.
- **The person's clearing** is an act of kind `taint-cleared`, the person's alone, naming one turn and none `with` it. The evidence set reads it as an overturn condition on that turn's taint, in a new version of the set under its id with a new hash: taint is now a conclusion of a default rule, `taint-of-session`, which the overturn condition `cleared` overturns. Clearing one turn leaves the taint its session's later turns carry, and no model act clears.
- **Two new enum values.** The profile's `taint` source adds `flag` and its `act` kind adds `taint-cleared`, which changes those two schemas' hashes and the ids of records of those kinds in the vectors.
- **Earlier batches.** A batch's evidence decision stays whole once the batch is; a flag or clearing written later changes a record's taint as of the head, and deciding again the uses of earlier batches it reaches is F8.2's, which writes verified use.
- **The hook tool names.** `ToolUse` carries one of the evidence set's six tool kinds, and each client's hook tool names map to them as below. For every client, a tool of an MCP server, `mcp__<server>__<tool>`, is `outside-tool`, except pneuma's own server's, which have no kind; for the client `other`, a kind's own name is that kind. Any other name is refused with `unknown-tool`, so the taint list is never read for a kind it does not know.

| Client | Hook tool names | Kind |
|---|---|---|
| `claude-code` | `WebFetch` | `web-fetch` |
| `claude-code` | `WebSearch` | `web-search` |
| `claude-code` | `Bash`, `BashOutput`, `KillShell` | `shell` |
| `claude-code` | `Read`, `Grep`, `Glob`, `LS`, `NotebookRead` | `file-read` |
| `claude-code` | `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | `file-edit` |
| `codex-cli` | `web_search` | `web-search` |
| `codex-cli` | `shell`, `local_shell` | `shell` |
| `codex-cli` | `view_image` | `file-read` |
| `codex-cli` | `apply_patch` | `file-edit` |
| `cursor` | `web_search` | `web-search` |
| `cursor` | `run_terminal_cmd` | `shell` |
| `cursor` | `read_file`, `list_dir`, `grep_search`, `file_search`, `codebase_search` | `file-read` |
| `cursor` | `edit_file`, `search_replace`, `delete_file` | `file-edit` |
| `desktop` | `web_fetch` | `web-fetch` |
| `desktop` | `web_search` | `web-search` |
| `desktop` | `repl` | `shell` |
| any | `mcp__<server>__<tool>`, the server not `pneuma` | `outside-tool` |
| `other` | a kind's own name | that kind |

### Owner's request: Code tab hook capture in the thin MCP spike

The owner asked for the thin MCP spike to capture the Claude Code tab's turns through Claude Code's hooks, so a person's Code tab turns are written to the vault and come back from `recall`. The hooks write a spool beside the vault, and the spike's server drains it into the vault. Epic 26's Claude Code plugin, through the ingester, replaces it. [E24-T06](../development/epics/epic-24-mcp-server/tickets/E24-T06-code-tab-hooks.md), [docs/spikes/mcp-thin.md](spikes/mcp-thin.md#hooks-for-the-code-tab).

### Readings of the Code tab hooks

Found at E24-T06: readings where the design and foundation are silent or the spike cannot follow them yet. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in the spike note's [Hooks for the Code tab](spikes/mcp-thin.md#hooks-for-the-code-tab).

- **The hook input.** Read from Claude Code's hooks reference on 2026-12-16: every event has `session_id`, `transcript_path`, `cwd` and `hook_event_name`, and `prompt_id` once the person has typed; `UserPromptSubmit` adds `prompt`; `Stop` adds `last_assistant_message`, the final reply's text, and `stop_hook_active`; `SessionEnd` adds `reason`. No event gives a message id, a model or a prompt's origin, and the transcript's format is not documented.
- **A spool, drained by the server.** `pneuma-mcp-thin hook --vault DIR` writes each hook call as one entry in `<vault>.spool` beside the vault, by a temporary file and a rename, and never opens the vault, which the server holds. It writes nothing on standard output and never exits 2. The server drains the spool at start and before each tool call, oldest first, removes an entry only once its events are in the vault, and moves one that does not parse or that capture refuses to `rejected`, reporting it with `spool-rejected`.
- **One capturer.** The server feeds the hook entries to one capturer kept across calls, detached between them, so a session's turns link while the server runs.
- **The opt-in.** Before its first hook capture the server writes the project setting with capture on for `claude-code`, as the synth runner does: installing the hooks in a project is the person's opt-in.
- **The witness.** `Stop`'s own `last_assistant_message` is the reply's version. The transcript's last assistant message, read at hook time and only when the transcript shows it ends the turn of the hook's prompt id, is the displayed copy, the witness, and only beside the hook's own copy. With no `last_assistant_message`, the transcript's text is the version and there is no witness, so no witness comes from one source twice.
- **Turn ids.** Claude Code's `prompt_id` is the turn id, with the `turn-id` label. The request read that Claude Code gives no turn id; its hooks reference documents `prompt_id`, so the spike takes it, and mints a number per session in spool order only when it is absent, with no label.
- **Labels.** `actor` and `client` from the hook input, `turn-id` with `prompt_id`, and `model` when the transcript names the reply's model. `prompt-origin` is never set, since no hook input says whether the person typed the prompt, and every prompt is origin `person`.
- **The grade.** A first turn with a witness is Thin, which recall returns: score 40 closed by the next prompt, 16 by the session's end. A stop with no witness stays at the lowest grade.
- **A client per server.** Recall's read scope is the client and the project, so the server takes `--client claude-code` for the Code tab, from the person's configuration; its default stays the desktop chat.
- **Install.** The spike note shows how to install the hooks and the server in one throwaway project's `.claude/settings.local.json` and `.mcp.json`, by hand. Nothing is installed in a real configuration.
- **Left out.** Tool use and taint signals (E26-T01, E14-T03), session lineage (E14-T06), capture gaps and the capture-on event (E14-T07), and the idle timeout.

### Readings of the recovery key

Found at F5.5 ([E08-T06](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)) on 2026-12-16: the default of the open question due at this step, and readings of the foundation where it is silent. They are the plan's readings and default, not the owner's decisions, and the owner may change any of them. Each is in full in [contracts/vault.md](contracts/vault.md), section 16 and readings 58 to 66.

- **Question 7, recovery with a key-encryption key that changes at each erasure: default taken.** Each generation's key-encryption key is sealed to the recovery public key, at init and at every change, as `keys.recovery`; a change is given the public key alone, so no rotation reads the recovery secret. The secret opens the copy in the vault folder, which each change replaces, so a restore opens every record not erased and none that is. A copy kept outside the folder from before an erasure still opens its own generation; that is a backup made before, which the tombstone lists, and erasure across a restored backup is E08-T07's.
- **The copy `pneuma-recovery/0`**: the format id, a zero byte, the generation, an ephemeral X25519 public key drawn fresh for each copy, a nonce, and the key sealed with XChaCha20-Poly1305 under a wrap key that HKDF-SHA256 derives from the agreed secret, salted with both public keys. The header is the AAD. HKDF is built from `hmac` and `sha2`, already in use; `x25519-dalek` 3.0.0 is the one new crate, with default features off and `zeroize` and `static_secrets`, so the ephemeral secret comes through the entropy seam.
- **Keys of small order are refused** with a new error code, `low-order-key`, at the seal and when a copy is opened, since X25519 with such a key agrees a secret anyone can compute. The thin MCP spike, whose vault carried an all-zero key, now draws a secret, gives the vault its public key and keeps the secret nowhere until the app's screen shows it once.
- **Generation 1's copy is written at init**, with the vault's own seal, after `keys` and before its key is put, so `init` takes no new parameter. Its two draws move every later draw of a seeded vault, which changes the record ids a seeded test sees but no vector.
- **The seal stays a parameter of a change and an erasure**, and the caller passes `X25519Seal`, which holds nothing; tests can still make a seal fail. The tests' stand-in is gone.
- **A restore** puts into an empty key store the key of the newest copy that opens a key file of its generation, `keys.recovery.next` before `keys.recovery`, and only reads the vault folder; the start-up finishes a change whose next copy it took.
- **The secret is 32 raw bytes**, an X25519 secret. How the app shows it once and keeps the vault key in the keychain are E25-T03's and E22-T03's.

### Readings of the erasure canary

Found at F5.2 ([E08-T03](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md)): readings of foundation 5.8's "Erasure canary" and "Matching copies", and of MVP (e) and (k), where they are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [contracts/vault.md](contracts/vault.md), section 15.8 and readings 67 to 71.

- **Where a hit lies.** A hit of the record id, content hash or blob id is placed by what holds it. In CER's SQLite files, and in an export made after the erasure, it lies in the classes of the log's lines that hold the id: the record's entry, its object, a checkpoint, an attestation, another record naming it (`events`), or the tombstone itself, which is always allowed; a hit there that no line holds has no class. An export made before is `exports`; an export's codes for the record are its `object`; a key row of the map naming it is the kept key's `idem-key`. Anything else, and any path's name, has no class, so a hit there fails.
- **What is searched.** Each needle raw and as lowercase hex; the canary text whole and word by word; the wrapped key as its wrap and as the sealed bytes inside it; generation n's key-encryption key. The key file, the map and the derived snapshots are also opened under the vault's keys after the erasure and their bodies searched.
- **Similarity folders.** None exists before F9, since `pneuma-similar` has no snapshot file; the search reads every file under the vault folder, so it covers them once they exist, and E09-T01 tests their entries.
- **The old generation no longer opens.** The key store holds generation n + 1's key alone, no file holds generation n's, and n + 1's key does not open generation n's key file. A backup made before the erasure is the restore's concern, E08-T07.
- **Recall finds the paste, read through the index and the vault's check.** The exact index reaches the paste alone once the tombstone is applied, the paste is the hit when it is a candidate recall would return, and the erased record is never a hit. For the owner: the fold grades a paste by the person Collapsed, and the matched paste of `pastes-and-siblings` stays Collapsed, so through the fold's own grades a paste whose hook capture is erased is skipped by recall, not found. Whether a matched paste should then be recalled, as foundation 5.8's "recall ... then finds the paste" reads, is a grade rule's question, not the canary's.

### Gate B: erasure replay holds

Foundation 7.2's gate B, run at E08-T05 ([E08-T05](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md)): with seeded erasures interleaved in every scripted session, written through a vault on `SqliteLog`, replay from the logged check facts gives the written grades, and the byte re-checks report `erased` for the erased records and `blob-altered` or `blob-missing` for the others. The gate holds, so design 5 and 6 need no amendment. The tests are `crates/pneuma-synth/tests/erasures.rs` ([contracts/synth.md](contracts/synth.md), section 8): the state contract's 55 scripted sessions make 83 erasures, 10 of them of turns a verified use cites, and each scenario of `scenarios/` is played twice with seeded erasures. In every one the verifier gives no finding and nothing deferred, lists exactly the erased records, and gives the fold's grade for every record; every newest grade event gives the fold's grade; every erased record keeps the items it counted before its erasure and counts none after.

The gate found one gap, closed in the same change: the vault erases a prompt, but the fold refused an erasure whose subject was not a graded record, so a vault holding a prompt's tombstone could not be folded or verified. The fold now takes it, and counts nothing for it ([contracts/state.md](contracts/state.md), reading 56).

### Defaults taken: question 4's verifier part

Question 4's default (2026-12-07) had its fold part taken at F3 (state reading 30). Its verifier part is taken at E08-T05: the verifier lists a cited record that was erased in `erased` and in no finding, replays its grade as written, and the events about it stay as inline records that hold its id and never its text; the tombstone lists them as the class `events`. Tested by `erasure::a_cited_record_erased_is_listed_as_erased_and_its_events_hold_ids_only` ([contracts/verify.md](contracts/verify.md), reading 19).

### Readings of erase-one and gate B

Found at E08-T05: readings of foundation 3.3's `erase` and `checkpoint` steps and of 7.2's gate B, where they are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [contracts/synth.md](contracts/synth.md), readings 31 to 34, [contracts/verify.md](contracts/verify.md), reading 19, and [contracts/state.md](contracts/state.md), reading 56.

- **The erase step.** `Vault::erase` with no kept key and no derived store; `checkpoint` signs with the setup's signer. The Python reference models both, so `erase-one`'s outcomes are written by the reference and compared by the crate.
- **"A cited record" in `erase-one`.** The thin capturer writes no verified-use check yet, so `erase-one`'s t1 is cited by recall's use fact and by t2's `previous`; an erasure of a record a quote-match check cites is gate B's, over the state contract's sessions, and the verifier's test of question 4.
- **Scripted sessions through a vault.** Each blob record of a session gets a blob of its own and so a new id, remapped in every later record; stamps are read at the vault's seqs; the fold's own events are written as due after each batch, not copied. A session's second erasure of one record is left out, since the vault refuses it.
- **Erasures in a scenario fall after its last capture.** The capturer and the vault read two scripted clocks, so an erasure between captures could take a reading past the next capture's. The interleaving between capture batches is the scripted sessions'.
- **An erasure of a prompt.** An erasure's subject is a graded record or a prompt; a prompt's erasure counts nothing.

### Readings of the MCP library check

Found at [E22-T01](../development/epics/epic-22-security-and-platform/tickets/E22-T01-mcp-library-check.md), whose Result holds the run. These are the plan's readings, not the owner's.

- **`rmcp-macros` held at 3.12.1.** rmcp 3.12.1's requirement allows `rmcp-macros` up to 3.15.0, the newest release on 2026-12-16. Its generated code calls `rmcp::handler::server::common::reject_cursor`, which rmcp 3.12.1 lacks, so the probe does not build with it. The probe's lock file holds `rmcp-macros` at 3.12.1, as the thin MCP spike's does (2026-12-15). Any manifest on rmcp 3.12.1 needs the same hold in its lock file.
- **In CI.** The probe's tests run in the `macos` job, and the `deny` and `msrv` jobs check its graph and its build on 1.89. [CI contract](contracts/ci.md), reading 52.

## 2026-12-15

### Owner's decision: a thin MCP spike before the freeze

The owner chose to run a thin MCP server over the vault as it stands now, early and in parallel with the foundation, rather than wait for Epic 24's server after the E23 and E22 handoffs. The Claude desktop app is its first client. The spike lives outside the workspace at `spikes/mcp-thin/` and serves `capture_answer`, `recall`, `get` and `verify` over stdio. It waits only for the Epic 07 handoff in the Epic 24 plan. Epic 24's server, through the ingester, replaces it. [E24-T05](../development/epics/epic-24-mcp-server/tickets/E24-T05-thin-mcp-spike.md), [docs/spikes/mcp-thin.md](spikes/mcp-thin.md).

### Readings of the thin MCP spike

Found at E24-T05: readings where the design and foundation are silent or the spike cannot follow them yet. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [docs/spikes/mcp-thin.md](spikes/mcp-thin.md).

- **The server writes the vault.** The design makes the app's ingester the vault's only writer. There is no app yet, so the spike holds the vault itself, as the synth runner does. Epic 24's server writes through the ingester.
- **One server per vault folder.** CER's SQLite log holds an exclusive lease on `store/LOCK` while open, so a second server on the same folder is refused with `S_LOCKED`.
- **A file key store.** The keys are in a file key store beside the vault folder, by default `<vault>.keys`; the keychain is E22-T03's. The store key is a random seed kept there as `store-key`. The recovery public key is all zeros until E08-T06 sets its format, so the vault has no recovery copy.
- **The folders.** `--vault` is required. A vault or key folder inside the repository is refused (`inside-repository`), and a new vault is made only in a folder that is absent or holds what an earlier start that stopped part-way left (`folder-not-empty` otherwise).
- **A capture is a stop and the session's end.** `capture_answer` gives the capturer a stop event with the text, then the session's end, so the turn is written at once as one batch. The turn number is the log's next seq, unique and in log order. The client is the desktop chat. The origin is automated, and there are no labels.
- **The grade stays the capturer's.** The server sees no prompt, host id or displayed copy, and writes no setting, so a capture keeps the lowest grade, which recall skips. `why_not` holds `session-unknown`, as design 7 says when the session id resolves to no logged setting, and then each reason recall would skip the record.
- **One capturer per call.** The capturer borrows the vault, and recall and `get` write use facts between captures, so each capture makes its own capturer with fresh session and turn keys. A turn links to no previous turn, which the design does not link without a logged setting either.
- **One scope.** Every record and query uses one fixed project scope key. Use facts carry a session key drawn once per process.
- **`get` is served.** The vault offers one record's blob and its hit check, so `get` returns a record's redacted parts after the check recall makes, with the reasons recall would skip it, and writes a use fact with call `get`.
- **Results.** Each result's JSON is both its text and its structured content. Every code, count, seq, score and turn is a decimal string, and no result holds a JSON number. A refusal is a tool result with `isError`. Input that breaks a tool's schema is the library's invalid-params protocol error, since the tool never sees it.
- **The log.** The server writes every log event to standard error, at `warn` by default. At `debug` and `trace` the library quotes whole messages, captured text included.
- **Protocol revisions.** rmcp 3.12.1 offers all five revisions from 2024-11-05 to 2026-07-28, and the tests run in each. 2026-07-28 has no `initialize`; its requests carry the revision in `_meta`.
- **`rmcp-macros` 3.12.1.** rmcp 3.12.1 allows `rmcp-macros` 3.14.0, whose code calls what rmcp 3.12.1 lacks, so the lock file holds `rmcp-macros` at 3.12.1.
- **In CI.** The spike's tests run in the `macos` job, the platform of its first client, and the `deny` job checks its graph and that `chrono` is absent. [CI contract](contracts/ci.md), reading 50.
- **Left out.** The capture card, `card_shown`, `/capture-mode`, `place`, `flag_turn` and the `record_*` tools are Epic 24's and Epic 26's. The similarity half, the idle pass and taint marking are also left out.

### Readings of adaptation events

Found at F8.1b ([E14-T02](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md)): readings of foundation 3.3's "Pastes", "Capture cards", "Automated prompts" and "Provenance items", and of MVP (l) and (q), where they are silent. They replace the thin capture's refusal of pastes, cards and acts with `later-step`. They are the plan's readings, not the owner's; [capture.md](contracts/capture.md), readings 30 to 42, and [synth.md](contracts/synth.md), readings 29 and 30, hold them in full.

- **Folding at CER seqs.** The capturer folds each log item at its own seq, as the state contract now allows, so the lineage events it lists read at real seqs. This replaces numbering the fold from 1.
- **An automated prompt** is the client's report: its `origin` is `automated`, the record's actor the service as for every hook capture, and the fold counts no next-prompt adaptation from it.
- **A paste** carries the app's id for it, is written at once by the person (a person must be set) as a `paste` turn with no prompt, previous turn or provenance item, and is kept out of recall until its copy group holds a capture by another path. It joins the latest capture of its text by another path, else the latest paste of it; a reply or card joins the latest paste of its text while no capture of it came before. A second paste is the person's copy, never a witness.
- **The copy index** of each text's latest paste and capture is kept in memory, as the keys are, by keyed text hash; it does not survive a restart.
- **A chat's capture mode** is an event: it mints the chat's session id and writes a chat setting, whose subject is a scope keyed by that id, since each setting replaces the one before it in its own subject. Cards are numbered again under the new id.
- **A capture card** is a `card` turn by the service with no prompt or provenance item, naming the card before it. Its shown hash, a content hash of the text the chat rendered, is its witness when equal, once; anything else writes nothing. The fold makes it Thin once the witness and the setting naming its session are both logged.
- **The person's acts** carry the app's id, a kind (`attach`, `copy`, `reuse`) and the records `with` them; each named record must be graded. The fold counts each kind once per record per UTC day.
- **Lineage events at capture.** After an act or a batch whose witness joins a paste or a capture of an earlier batch, the capturer writes, in a batch of its own, the lineage events the fold lists as due for the records it named. Age events stay with the idle pass.
- **Provenance items** are the hook event's labels only; a paste and a card carry none.
- **The capture rules** (`automated`, `paste-match`, `paste-repeat`, `card-chain`, `card-witness`, `lineage`) are `CaptureRule::ALL`, each with a removal test that fails a vector when it is left out.
- **A capturer's memory** can be detached from the vault and resumed, so the synth runner keeps one capturer for a whole run, and a recall can come between a paste and the capture that matches it.

### Readings of the erasure steps

Found at F5.1b ([E08-T02](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T02-erasure-steps.md)) on 2026-12-15: readings of the foundation where it is silent, and the defaults of the two open questions due at this step. They are the plan's readings and defaults, not the owner's decisions, and the owner may change any of them. Each is in full in [contracts/vault.md](contracts/vault.md), section 15 and readings 46 to 57.

- **Question 20, rebuilding the write-ahead log: default taken.** Step 6 checks that `store/` holds only CER's names, then drops CER's writer and opens it again through `SqliteLog::open`, so SQLite folds `log.db-wal` into `log.db` on the last connection's close; CER is unchanged, and the vault holds no reader of its own open. The writer's epoch, one higher on the tombstone's entry, is what the tests see; the canary that no stale page survives in any file is F5.2's ([E08-T03](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T03-erasure-canary.md)).
- **Question 26, a re-delivery after erasure: default taken.** A key built from the client's own event id stays in the map as an erased row, a key row naming the erased record with no witness row, and the tombstone names it, so a map rebuilt from the log keeps it. A batch whose blob records are all held, the last by an erased row, returns `Written::Erased` with the original receipts, each marked duplicate, and writes nothing. A key built from the witness hash is dropped, so a re-delivery keyed by it writes a new record.
- **The caller names the kept key.** Both kinds of key are HMACs under the id key, and the log keeps neither the client's ids nor which delivery a key came from, so the vault cannot tell them apart; `ErasureReason::kept` names it, and the vault refuses with `wrong-key` a key that is not the record's. A blob layout that tags each key with its delivery would let the vault choose instead.
- **The call takes the vault and gives it back**, in `Erased { vault, result }`, since step 6 drops the writer, where foundation 3.3 sketches `&mut self`. It also takes the recovery seal, as a change does until F5.5.
- **Step 1** drops the data key of each blob file in the record's folder that no other record folder holds, as the sweep keeps such a key, and writes the key file again at its generation; step 2's change starts from that file.
- **Derived stores** give their body and seq, and the vault seals them under the new snapshot key with their role and writes each in the vault folder under its role's name, so no derived store holds a key; foundation 3.3 sketched `reseal(k)`. The exact and similarity indexes implement `Derived` when each gets a snapshot file.
- **The tombstone** lists the record's object, its entry and exports always; attestations, checkpoints and events when the log holds them; copies and the kept key when there are any; and all five removed classes always. It is checked against the profile before step 1, so a tombstone the profile would refuse stops nothing half done.
- **Matching copies** are the turns of the record's client, session, turn key and prompt, the versions a fold names with it, the records witness events join to it either way, and the records with its keyed witness hash in the map; none erased already, and none erased by the vault.
- **A retry** after a crash runs every step again, changing generation again when step 3 had passed; a same-hash copy is found again only before step 3, while the map still holds the record's witness row; after the tombstone it is `already-erased`.
- **New error codes**, after `no-checkpoint`: `already-erased`, `wrong-key` and `bad-role`.
- **The capturer** looks keys up before it builds a batch, and returns `Written::Erased` when the record a held key names is erased, so a re-delivery through capture is marked erased too.

## 2026-12-14

### Owner's decisions from the F4 milestone review

The owner's choices on the findings of the F4 milestone review that needed a decision ([finding 04](../development/epics/epic-07-vault-and-spine/findings/04-milestone-review.md), [E07-T99](../development/epics/epic-07-vault-and-spine/tickets/E07-T99-finalise.md)).

- **K01, the start-up sweep never deletes on damage.** The owner chose that a record is held when an object entry of the log names it, as the open-time check reads the entries, not when `log.object` finds its row; and that the sweep removes nothing when the open-time check finds any damage, so the verifier can report it and nothing is destroyed. [docs/contracts/vault.md](contracts/vault.md), sections 7.2 and 8.5, readings 17 and 25.
- **K02, init refuses a folder that holds records.** The owner chose that `init` refuses `exists` when `blobs/` holds a record folder or the key file holds a data key, so `init` over a vault whose `store/` is gone never makes a new log beside its blobs. [docs/contracts/vault.md](contracts/vault.md), section 7.1, reading 15.
- **K04, a sync before receipts read back.** The owner chose that the vault keeps the seq through which it has synced the log, 0 at each start-up, and syncs once before `Written::Already` or `lookup` returns receipts past it, as foundation 3.3's "before any receipt is returned" says, so receipts read back after a stop between `commit` and the sync are durable before they are handed out. [docs/contracts/vault.md](contracts/vault.md), sections 8.4 and 9.2, reading 23.
- **K10, screen v2 at the lens's minimum (question 14).** The owner chose a screen v2 that reads the commonest forms of the six classes, which screen v1 left in sealed streams with no hit and no leftover: a JSON string's decoded value is scanned too, secret names match in any case and inside a quoted name (a quoted value's hit is the value alone, so JSON stays JSON), a private-key header and footer may begin with blanks, and a provider key may be up to 256 bytes (a leftover up to 512). The classes, placeholders and redaction rules are v1's. The screen's version is 2, recorded in each new record's `screen.version`; records written under v1 keep "1". [docs/contracts/screen.md](contracts/screen.md), sections 1.1, 1.2, 1.6, 1.8, 1.9, 3.2 and 5, reading 1, vectors S57-S78; [docs/contracts/capture.md](contracts/capture.md), section 3, vector W12.
- **K11, a refused close keeps its closing prompt.** The owner chose that "a refused event changes nothing" applies only to refusals of the event itself: when the vault or the fold refuses a close, the closing prompt is kept as the next turn's start, and the session's next event first closes the open turn again with it. [docs/contracts/capture.md](contracts/capture.md), sections 1.2 and 4.2, reading 16, vector W11.
- **K18, recall skips a record written after the caller's period.** The owner chose that recall skips a record written in a later period than the caller's `now`, rather than failing the query with `batch`. The skip shows in no hit, `why`, `why_not` or use fact: no skip reason of the recall set fits, and a new one would change a shipped rule set. [docs/contracts/recall.md](contracts/recall.md), section 4.1, reading 18, vector Q14.

### Readings of the checkpoint, anchor file and export

Found at F5.3 ([E08-T04](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)) on 2026-12-14: readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [contracts/vault.md](contracts/vault.md), readings 37 to 45, and [contracts/verify.md](contracts/verify.md), reading 18. No open question of foundation section 12 falls to this step.

- **The size an anchor is checked at** is the log's newest checkpoint's, since a checkpoint's own two lines follow the entries it covers and the head is never a checkpoint's size. At equal size the roots are compared; after growth a consistency proof runs to the newest checkpoint; a log with no checkpoint, or an older one, is behind the file and does not match.
- **The anchor file** is canonical JSON whose eight members are strings: the checkpoint object and its witness line are carried as the texts CER stores, `size` is a decimal string, and there is no final line feed. The tombstone list is E08-T07's, as `pneuma-anchor/1`.
- **The signature check** also fails a file that does not hold together (its checkpoint names another size, head, root or log) and one signed by another key or signer than the log's genesis, so a rebuilt store's own anchor never matches.
- **The anchor file lies where its caller says**, and the vault keeps no copy, since a copy beside the log is rebuilt with it. Another anchor over a kept one is `exists`; an identical one succeeds and syncs the folder once.
- **A checkpoint is a batch of its own**: the signer's key is checked first, so a wrong key writes nothing; then it opens past the last batch's time and is synced before it returns. The caller decides when to write one.
- **An export written again** succeeds when the folder holds this export byte for byte, and writes `pneuma.json` when an export cut after CER's files left it out; anything else is CER's `S_EXISTS`, with nothing written.
- **The anchor file's vectors** come from a Python model of CER's `MemLog` with a pure Python Ed25519, standard library only, and the Rust tests play each script on CER's own `MemLog` and compare the bytes.
- **A new error code**, `no-checkpoint`, for an anchor file of a log that has no checkpoint.
- **Names**: `check_anchor_file`, `write_anchor_file` and `spikes/vectors/vault/anchor-file.json`, where foundation 3.3 and the step write `check_anchor` and `anchor.json`, since the leak scan refuses the design's term in a declared name unless "file" follows it.
- **`anchor-mismatch` before the full verifier**: F5.3 reports it from `verify_vault_anchored`, naming `log-id`, `signature`, `size` or `root`; F10.3 adds it to `Finding::ALL` and checks the anchor over an export, as its ticket says.

### Readings of the thin capture

Found at F4.4 ([E07-T05](../development/epics/epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/capture.md](contracts/capture.md), "Readings".

- **A tool's content** is carried by `ToolUse` and stored, screened, as the turn's `tool-use` and `tool-result` parts; the log never holds it. This departs from foundation 3.3's sketch, whose `ToolUse` has no content, so that its "Streams" and spine check 12 can screen each tool's input and output, and so that B's default place reads Actions.
- **The stored parts** of a blob are laid out per part as a kind byte, a form byte and a four-byte length. Recall reads the same layout from the contract, since it cannot depend on capture.
- **Grade inputs, not a grade record.** A capture batch holds the facts the fold counts and no grade event, as design 6 says; foundation 3.3's vault paragraph lists "the grade record". Each capture's grade is read from the fold as soon as its batch lands; due grade events are the idle pass's (F8).
- **The fold is numbered from 1.** `pneuma-state` folds each item one seq above its head, and the vault's fact log leaves out CER's genesis lines, so the capturer folds the log's records numbered from 1 in log order. The spine and recall meet the same gap; a state reading letting the fold start at the log's first record would replace this.
- **`build_batch` returns records**, pure, from the closed turn and the shipped sets; the capturer seals each blob once, as the vault's reading 10 asks. This departs from the sketch's `build_batch(state, t, keys) -> CaptureBatch`.
- **One turn id per open turn.** A stop, display copy or tool use of another turn id, or a second stop or display copy with other bytes, is refused with `later-step`: siblings and late deliveries are F8's. So are pastes, cards, acts and taint sources' tools, refused rather than written untainted.
- **The display copy.** One equal to the stop after the witness normalisation, over the bytes before the screen, is a witness; one that differs is its own `display-hook` turn with its own place and a `display-differs` check on the reply; one with no stop is the reply.
- **Keys.** A prompt is keyed by its event id, else its turn id; a reply by its event id, else the keyed witness hash of its bytes. The reply's key decides whether the batch was written, else the prompt's. The vault gains `holder`, `idem_key` and `witness_hash`, so no key leaves it.
- **Random keys and salts** come from the capturer's own entropy seam in a fixed order, and session and turn keys are kept in memory only until F8.
- **Times.** The capturer reads its clock once per written batch for the `at` of its captures; derived events take the deterministic `at` of the head before the batch.
- **A prompt alone** is written with no `next-prompt`, and does not change the reply carried forward.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault.

- **Distinct batch times** (question 28, for F4.4; taken for the vault at F4.2a, and recorded at F3.6 on 2026-12-08): the capturer writes each closed turn as one batch through the vault, which opens each batch past the last batch's `received_at`, so two captures under a `ScriptClock` that repeats a reading, and two whose next reading falls in the same millisecond as the last batch's, are two write batches to `pneuma-state`. The tests are in [contracts/capture.md](contracts/capture.md), section 6. The question's alternative, a batch marker in the profile at gate D, would remove this criterion; the owner may still choose it before the profile freezes.
- **Term normaliser v1** (question 10, for F4.5): the record's text view, so a JSON tool payload gives its string values and never its keys, numbers or literals; then UAX #29 words at Unicode 17.0.0; then std's `to_lowercase`; no NFC or NFD. The normaliser's version (`pneuma-terms/1`), the text view's (`pneuma-text-view/0`) and std's Unicode version are in the exact index's bytes, so a compiler with other tables gives another index, which is rebuilt; a test fails, naming both, when `char::UNICODE_VERSION` differs from the value recorded in `rust-toolchain.toml`. The alternative, folding tables pinned in the repository, is not taken ([contracts/recall.md](contracts/recall.md), section 1).
- **A `cites` parameter** (question 18, for F4.5): `cites?`, a decimal string, refused above 16 with `cites-above-16`, as decided for the spike on 2026-12-06. "Cites at least k" counts a record's verified citations, its `citation` items ([contracts/recall.md](contracts/recall.md), sections 3.2 and 3.3).

### Readings of the thin recall

Found at F4.5 ([E07-T06](../development/epics/epic-07-vault-and-spine/tickets/E07-T06-thin-recall.md)): readings of the foundation where it is silent, recorded as RULE-07-01 asks. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/recall.md](contracts/recall.md), "Readings".

- **A place at the core abstains, and is not refused.** This settles the decide contract's reading 42, which left it to F4.5. Like any unknown place, it matches no record, nothing is checked, and the recall set abstains `unknown-place` with no hit, as spine check 7 and the codes-and-walks default of 2026-12-06 have it. This departs from the refusal list in foundation 3.3 and 5.10, which names the core. The tool refuses only on `limit` and `cites`.
- **The term key** is lent out by the vault through `Vault::term_key()`, for recall's index only.
- **A `limit` of 0** is refused with `limit-zero`. A `cites` that is not a canonical decimal is refused with `bad-cites`, and every refusal that applies is listed, in a fixed order.
- **`place` is "under X"**: X and its kinds, read from the path of the place in force. **`includes`** reads the top block of the place in force and of each "also" entry. In the first slice the only known place is a mode, `b1` to `b6`. Tests check both filters against the codes' divisibility tests.
- **Checking stops at the limit.** Hits are checked through the vault in order, until `limit` have passed. A record left unchecked is no hit and is never reported as failing.
- **The thin order is tier, then record id.** The order key's other positions arrive with F9.1a, between these two.
- **`why_not`** lists the abstain reasons, then the skip reasons of the matching records that were skipped, each once, whether or not a hit survives. That is what spine check 8 asks.
- **The thin `why`** gives `under`, `terms <n> of <m>`, `grade` and `score` through one template, with no query text.
- **The candidates** are the records the query's terms reach in the caller's scope. A query with no words abstains `no-match`.
- **The text source** is a trait giving a record's parts from its redacted bytes. Neither recall nor capture depends on the other, so the implementation over capture's blob layout arrives with the spine (F4.7).
- **The index's bytes** are an ASCII form with its versions in the header and term ids, never words. F9.1a will seal that form, and it is what "byte-identical" compares. `rebuild` takes a seq, and `recall` refuses an index and a state at different seqs with `not-in-step`.
- **The use fact** takes the caller's clock for its `at` and the query's period. Its `hits` is a set of ids and its `inferred` is empty until F9.1b. A refused query writes none.

### Readings of the thin verifier

Found at F4.6 ([E07-T07](../development/epics/epic-07-vault-and-spine/tickets/E07-T07-thin-verify.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/verify.md](contracts/verify.md), "Readings".

- **Signing between checkpoints** (question 24, for F4.6): the recommended default is taken under the approval of recommended defaults on 2026-12-05. Entries since the newest checkpoint stay hash-chained and unsigned until the next one; the verifier reports their count as the unsigned tail, never as a finding, and each finished idle-pass run will write a checkpoint (F10.1). The tail is the seq checked less the newest checkpoint's size, so a checkpoint's own two lines are in it. The alternative, a signature per capture batch, stays open to the owner before the first vault.
- **The checks** are `verify_vault(vault, as_of)` and `verify_export(dir)`, each giving a report or, only when the source cannot be read at all, an error; each has its own removal seam in place of the foundation's one `verify_without`.
- **Dependencies, a departure**: beyond foundation 3.2's list, the crate names `pneuma-decide` for the shipped rule sets, `pneuma-lattice` for the dictionaries, and CER's `evidence-core` and `evidence-log`, already in its tree; it does not yet name `pneuma-walks` or a rules crate.
- **Blob findings**: no blob file is `blob-missing`; a blob id with no data key, `decrypt-failed`; a file that does not open as its record's, or two files, `blob-altered`, as spine check 9 asks of one changed byte; one that opens to another plaintext, `hash-mismatch`. The vault gives the reason as `Vault::blob_detail`, its four states unchanged.
- **The fold over a vault, a change to the state contract**: `pneuma-state` took only seq head + 1, and a vault's fact log skips the seqs of CER's own lines, so its fold refused every vault. It now takes any seq after the head ([contracts/state.md](contracts/state.md), reading 54), in the crate, the Python reference and the vectors.
- **An item the fold refuses** is `profile-invalid` naming the refusal's code and left out, and the fold runs again, so the findings after it are still found. The log rules of the profile contract, section 5.1, are `profile-invalid` naming the field.
- **The full verifier's codes** that `pneuma-state` already gives, `decay-mismatch`, `demotion-mismatch`, `rule-replay-mismatch` and `rule-set-unshipped`, are listed in the report as deferred, and a report that lists any has not passed.
- **Codes**: in a vault, which stores none, a placed record's codes must derive; in an export, `pneuma.json`'s codes must equal the walk rule's, named as the codes crate names them, with a kinds dictionary's code under the name, a colon and its profile.
- **Findings that follow from another** are reported as found, not traced to a cause; a line CER refuses is reported once, by CER, and is not folded.
- **No vector file yet**: the thin verifier's planted edits need keys and blobs that only its tests write; F10.3 adds `spikes/vectors/verify/`.

### Readings of the spine

Found at F4.7 ([E07-T08](../development/epics/epic-07-vault-and-spine/tickets/E07-T08-three-turns-spine.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/synth.md](contracts/synth.md), "Readings".

- **The expectations** in a scenario are written by the Python reference, `tools/ref/synth.py`, from its own modelled vault, fold, index and recall set; the crate compares each step's outcome and never writes one.
- **Pseudo-words** are xorshift64* over a table of 32 consonant-vowel syllables whose consonants are no hex digit, so the canary search never meets a word inside a hash.
- **The thin runner** takes capture, idle, recall, clock, export, verify and expect steps; the foundation's other steps are refused with `later-step`.
- **The text source** over capture's stored parts, which recall's reading 13 left to the spine, is `VaultTexts` in `pneuma-synth`.
- **The idle step** writes exactly the due events at the head's period, as one batch, with no budget or checkpoint until F8 and F10.
- **Use facts** are written after each answered recall; an identical one is CER's duplicate and adds no line.
- **Clocks**: the vault and capture clocks are scripted lists, and the `clock` step moves only the caller's clock, which recall and the use facts read.
- **A hand-edited log on `MemLog`**, which has no file, is the same edit made in every read; the runner keeps the fold and index from before the edit and opens only the vault again, so B's word is found and its check fails (`none-verified`).
- **"`log-invalid` for B only"**, a departure in wording: `log-invalid` names B and no other record, and one names none (the projection). As the verifier's reading 7 has it, findings that follow from B leaving the fact log are reported too: `profile-invalid` for the four records whose subject is B, and `grade-mismatch` for C, whose grade event counted B as linked. No finding names A.
- **No JSON number** reads every record's values but a rule-set record's inline set, which is the rule engine's own JSON (profile reading 24).
- **The binary** is built by cargo from the spine test, since cargo names only a package's own binaries to its tests.

### Readings of the generated vault

Found at F6.2 ([E09-T02](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T02-record-generator.md)): readings of the foundation where it is silent, and the open questions' defaults this step meets. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [docs/contracts/synth.md](contracts/synth.md), section 7 and readings 16 to 28.

- **A record** is one that capture's batches write; the genesis, the shipped sets, the project setting and the query set's use facts are not counted. A plan ends at the first turn whose batch brings the records to the count, so a vault holds it with at most four over: 50,001 for 50,000, 2,002 for 2,000.
- **The shape's numbers.** Foundation 3.3 states the shape in words, from archived ledgers this repository does not hold. The plan `pneuma-generated/0` draws it in integers from one xorshift64* generator seeded with 193: sessions of one turn one time in 16, of 2 to 10 mostly, and of 200 to 599 one time in 128; one session in eight ending with a prompt and no reply; replies empty one time in 32, else log-normal in bytes with a median of 300, sigma about 1.82 and a cap of 150,000; one reply in five with one to three `shell`, `file-read` or `file-edit` tools, each input JSON; and periods of 20 to 60 turn slots, one in 20 a burst of 300 to 420.
- **The stated shape as bounds.** Eleven ranges around the foundation's words, held by a vault of 50,000 records or more; the 50,000-record plan from seed 193 keeps every one in every build. A 2,000-record vault is too small for them, so the per-push check holds a vault to its own plan's shape, statistic for statistic.
- **Integers only.** The log-normal is twelve uniforms summed (Irwin-Hall) and a power of two in Q32 fixed point from integer square roots, so the Python reference, `tools/ref/generated.py`, gives the same plan, events' digest and shape, which `spikes/vectors/synth/generated.json` fixes (P1-P10). The reference models no vault at this size.
- **The per-push check** is foundation 5.11's: two processes build the 2,000-record vault from seed 193 on `SqliteLog` through the capturer and answer a fixed query set of seven recalls, and the outputs, which hold both shapes, the counts written, the log's head hash and the answers, are compared byte for byte. It runs in a release build only, in the `rust` job's release tests, since the debug fold takes minutes, and with a durability seam that never syncs, since a sync changes no byte and on macOS each is `F_FULLFSYNC`.
- **Question 23, the 50,000-record run**, at its default: nightly and on demand, never on a push. This step gives the binary `pneuma-synth-vault`, whose run with no option but `--root` builds that vault with syncs; the `scale` job that runs it and times it is F6.3's ([E09-T03](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)). A test over the workflows fails if a push or pull request runs the binary or this crate's ignored tests.
- **What the 50,000-record run costs now.** Measured on 2026-12-14 on a loaded Mac, in release builds without syncs: 2,000 records took 108 s and 4,000 took 385 s, of which 46 s and 308 s were spent computing: the time grows at least as the square of the records. `pneuma-state`'s fold derives every graded record again at each item it folds, and the capturer folds each batch it writes, so at 4,000 records two thirds of the time is the fold. At that rate 50,000 records would take some 17 hours or more, so F6.3's `scale` job cannot build the vault until the fold is incremental: an early sign for gate C's "full recount" and "write 50,000 records" measures, which E09-T03 records.

### Readings of the status built-ins

Found at [E34-T10](../development/epics/epic-34-kinds/tickets/E34-T10-status-built-ins.md): readings where the ticket, the subject walk contract and the proposal are silent. The owner confirmed the engine id `pneuma-reason/1` on 2026-12-14; the rest are the plan's readings, not the owner's decisions, and the owner may change any of them. The rules contract states them as readings 68 to 72 ([contracts/reason.md](contracts/reason.md)).

- **Two built-ins under a new engine.** `["unknown:<predicate>", arg...]` and `["unresolved:<predicate>", arg...]`, in bodies only, under `pneuma-reason/1`; a set runs under the engine it names, and under `pneuma-reason/0` a status built-in is still `bad-atom`. The six sets under `rules/` stay on `pneuma-reason/0` with their ids and hashes, which tests in Rust and Python pin.
- **A registered claim** is an atom of a derived predicate that some rule concludes and some conflict names, since the subject walk gives a claim and its opposite matching conflict keys. A status built-in of any other predicate is `unknown-predicate`.
- **The status read.** From the claim's completed earlier stage, in the subject walk's first-matching order: held, a held opposite, its key undecided (unresolved), any candidate, and unknown when there is none. A claim with no candidate whose key is undecided between others is unresolved, not unknown.
- **A test, as a comparison is.** A status built-in binds nothing, so another atom of its body binds its variables (`unbound-comparison` otherwise), and a join tests it once they are bound. Why gives `null` for its atom, and why not lists it as missing when it fails.
- **Requests for a check** are a fourth origin, `request`, under `pneuma-reason/1` only: concluded by rules, never counted or model-writable. Only a rule concluding a request may read a claim's status, directly, through another request or through the undecided key of a conflict over requests; no conflict joins a request to a claim; and no overturn condition reads any of them (`status-outside-request`, `overturn-reads-status`). So a status never supports a claim, its opposite, an evidence item, a link, a hit, eligibility, a band or an opening; plain code reads the held requests. A new origin, not a flag, leaves every `pneuma-reason/0` set's hash as it was.
- **Earlier stages.** A status built-in adds an edge to the stages; `status-not-earlier` refuses one whose claim shares its rule's class or is reached from it, and `loop` and `conflict-across-stages` leave those edges out, so each cycle has one code.
- **The new lints' fixtures** are L15 to L17, since L13 and L14 already name cases of several lints and of the edges.

### Readings of key-file rotation

Found at F5.1a ([E08-T01](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T01-key-file-rotation.md)): readings of the foundation where it is silent, recorded as RULE-08-01 asks. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. No open question is due at F5.1a: question 7, recovery with a key-encryption key that changes at each erasure, is taken at F5.5 ([E08-T06](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)), and this step leaves its default whole. Each is in full in [docs/contracts/vault.md](contracts/vault.md), section 13 and "Readings", 32 to 36.

- **The recovery copy through a seam.** A change takes a `RecoverySeal`, which seals the new key-encryption key to the key file's recovery public key, and writes its bytes as `keys.recovery.next`, renamed over `keys.recovery` at the end. Its layout, question 7's sealing, generation 1's copy at init and `restore` are F5.5's, which may make the seal the vault's own. Until then a vault has no recovery copy before its first change, and the tests seal with a stand-in.
- **The copy before the key is put**, a change to part 1's section 6.1, which had it between the put and the delete: foundation 3.3's erasure step 2 seals the new key as it writes generation n + 1, before step 3 puts it. So the start-up never seals, a copy whose key was never put is left with its `keys.next` for the next change to overwrite, and every copy in the folder names a key file still there.
- **Six steps, each with its fault point**: the next key file written, its recovery copy written, its key put, the previous key deleted, the copy renamed into place, the key file renamed into place.
- **Deleting the previous generation** is the key store's delete of its key, then the two renames over its copy and its key file; a change has no removal call of its own.
- **The map after a change** is not sealed again by the vault: its file, under the previous snapshot key, no longer opens, and the next start-up rebuilds it. Erasure's step 5 reseals it, and any caller may.
- **After an error** the caller opens the vault again. From the new key's put, a batch that adds data keys to the vault in hand is refused with `wrong-generation`.

### The similarity model comparison

Built at F6.4 ([E09-T04](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T04-model-comparison-spike.md)); the [spike note](spikes/similarity-models.md) has it in full. The spike's harness, `spikes/similarity/`, is outside the workspace, and its `similarity-models` workflow, outside `ci.yml`, runs only when started by hand and never blocks. It compares the two candidates of design 12, item 3, multilingual-e5-small and paraphrase-multilingual-MiniLM-L12-v2, on synthetic text only.

- **Measured on 2026-12-15 by run 49541340825**, at `af8fe89`, on a GitHub-hosted runner with 4 processors: 50,000 synthetic entries, 200 timed queries, two runs of each model in two processes. Each cell gives run 1, then run 2; the note has the breakdown.

| Model | Build time | Query median / p95 at 50,000 | Added size | Identical lists |
|---|---|---|---|---|
| multilingual-e5-small | 191.9 s, 192.1 s | 8.0 / 12.7 ms, 10.0 / 16.5 ms | 607.3 MB | yes |
| paraphrase-multilingual-MiniLM-L12-v2 | 182.6 s, 180.9 s | 8.0 / 10.2 ms, 10.5 / 19.4 ms | 599.3 MB | yes |

- **No hash is pinned.** The design gives no sha256 for either model's files, so the job records the size, sha256 and repository commit it sees for each, and a later fetch can be pinned to them.
- **The floor and the 0.01 step stay open.** The lists are kept at a floor of 0, with design 7's limit of 5 and whole hundredths rounded down from the 32-bit cosine, as `pneuma-similar`'s float adapter gives them. The 8-bit form and the choice of model stay open too; the choice on real text, with Mac timings, is [E21-T01](../development/epics/epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md)'s.
- **Both models' files were fetched**, so no row of foundation 11 needs to stand for want of them; had a fetch failed, the note would say which files, and foundation 11's row on the real similarity model would stand.

### Readings of turn close in full

Found at F8.1a ([E14-T01](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md)): readings of foundation 3.3's "Turn close", "Witness", "Siblings" and "Late and out-of-order deliveries" where they are silent. They replace the thin capture's readings that refused siblings, late deliveries and other turn ids with `later-step`. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in [docs/contracts/capture.md](contracts/capture.md), "Readings" 7 to 12 and 20 to 29.

- **Four close causes.** The next prompt (or another event of a new turn id), the session's end, the idle timeout and a late delivery, `CloseCause::ALL`, each with a removal test that fails a vector when it is left out.
- **The idle timeout** is a setting in milliseconds with no default, never a rule input; with none set, no turn closes by time. It reads the ticks' own times, not the capture clock: the first tick after a session's last event marks when it was last heard, and the session closes at the first tick the timeout or more after that. The vectors use five minutes.
- **What is late.** A delivery for a turn the session's end or the idle timeout closed is flagged `late`; one for a turn the next prompt closed is not, being a rewind or a delivery out of order. Either is written at once in a batch of its own, and a written batch is never reopened.
- **A stop after its next prompt.** The prompt that closed a turn with no reply is kept with that turn; the turn's first version is then closed at once, with that prompt, if new, and its `next-prompt` in its batch. Tool uses wait with the turn for it.
- **Siblings** are versions with the same turn key and prompt; no event links them. The last version before the turn closed is carried forward; a version after it is carried forward by nothing, unless it is the turn's first. A new version equal to an earlier one of the same turn, after the witness normalisation, is witnessed by it, so the two are one copy group.
- **Display copies.** With a stop, a copy matches the last equal version that arrived before it, else the first after it, and one equal to none is its own capture with a `display-differs` check on the carried version. With no stop, the copies distinct after the witness normalisation are the versions.
- **The person's edit** is a tenth hook event, `ReplyEdited`, whose actor is the person's id from the capturer's settings, since hook input is unauthenticated; with no person set, an edit is refused with `record`.
- **Second deliveries.** A stop or edit, display copy or tool use equal to one that arrived is a second delivery and writes nothing; so is a late one whose key is held, or a late display copy equal to a copy or witness the turn has. Every event delivered twice writes once.
- **What is kept of a closed turn** is in memory only, as the keys are: record ids and, for each version and kept copy, the keyed witness hash of its normalised text, so no text is kept.
- **The copy-group cut.** Capture lists each batch's copy groups from the witness events in the log, cut at 128 as the decide contract's reference cuts them, the batch's own turns and the two earliest of each capture path first; when those alone pass 128 it refuses with `copy-group`. It writes nothing for them; verified use (F8.2) carries them into the evidence batch.

## 2026-12-13

- **Categories that earn their place by use.** [Proposed growth](proposed-growth.md) is accepted into the design. A candidate that is mutually exclusive under stricter automatic bands opens without the person, on probation, and stays only if paired use beats the parent's records by 6 to 5, two-thirds of independent sessions agree, and its records move toward durable no slower than the parent's. A captured semantic assessment can only retire it, the person's act outranks every rule, and every other outcome is still the person's to pick. Saturation is marked per category at two-thirds and one-third of records gained, and steers growth below and never past the caps. The first slice is compared with built-in memory and a plain memory server, and real chats measure how much reuse is verbatim. Chosen over keeping every opening for the person, which stalls the categories when the person does not review, and over learned tree models, which fit a given tree and cannot be replayed (design 8, 10, 11, 12). Tickets: [E30-T05](../development/epics/epic-30-categories/tickets/E30-T05-probation.md), [E30-T06](../development/epics/epic-30-categories/tickets/E30-T06-record-tree.md), [E29-T06](../development/epics/epic-29-first-slice-acceptance/tickets/E29-T06-memory-comparison.md).
- **Records may cite the mutants workflow.** A capture may name a `mutants.yml` run. It is established only when every shard passed on content matching the claim's pins and the run mutated something in the claim's files. A pull request's run counts for the merge commit when the two hold the same bytes for every pinned file. Chosen over naming such runs only in a ticket's Result, where E07-T04's mutants evidence sits today, and over starting the whole-workspace run by hand at each pinned commit. ([E42-T13](../development/epics/epic-42-plan-with-own-logic/tickets/E42-T13-mutants-capture.md))

### Readings of the similarity crate

Found at F9.1 ([E09-T01](../development/epics/epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)): readings of the foundation where it is silent, recorded as RULE-09-01 asks. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/similar.md](contracts/similar.md), "Readings".

- **The test model's words** are `pneuma-match`'s compare normalisation with no case folded. The Python reference splits only ASCII text, by UAX #29's ASCII rows, checked against all 477 ASCII lines of `WordBreakTest.txt`.
- **Buckets** take the digest as a big-endian number modulo 64, so the low six bits of its last byte.
- **A text with no words** scores 0 hundredths.
- **At most 2^24 words** per entry, so the hundredths stay exact in 128 bits. The test model refuses more with `too-many-words`.
- **Another model version** is refused with the notice `model-changed`, since its entries cannot be compared with the index's.
- **A record with no entry** is skipped and listed by a build, never failing it, and is never listed in `inferred[]`.
- **Folders.** Each index is in `similarity/<model hash>/<generation>/index`, with `current` naming it. `swap` is one rename and returns the index it switched to.
- **Old generations stay.** Erasure rewrites every one, and pruning them is left to a later step.
- **The adapter** holds both the folder access and the float score, which reaches the rest only as hundredths.

### Readings of the vault's formats

Found at F4.1 ([E07-T01](../development/epics/epic-07-vault-and-spine/tickets/E07-T01-vault-core.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/vault.md](contracts/vault.md), "Readings", 1 to 8.

- **The Python reference makes the vectors' bytes.** It implements the cipher itself, checked against the published vectors, and opens what it seals; the crate reproduces every byte from the same seed.
- **Every key is exactly 32 bytes.** A longer one is refused as `long-key`, never cut.
- **The entropy seam can fail** with `entropy`, so a failure never leaves a key or nonce of zeros.
- **The keyed witness hash** is HMAC-SHA256 under the witness key of the bytes before redaction, with no label.
- **Each key is wrapped on its own**, its AAD naming format, generation, role and blob id, and the body is sealed again under the KEK, so no key can be swapped between files.
- **A backup path** is a folder a backup copies: the vault folder always, and any the caller names. Only KEKs are refused there.
- **A change** writes `keys.next`, puts its KEK, deletes the old KEK, and only then renames `keys.next` over `keys`, so a crash at any step leaves a file the newest key opens.
- **The blob's idempotency keys** are stored as their 32 raw bytes each, after a four-byte count.

### Readings of the vault's writes

Found at F4.2a ([E07-T02](../development/epics/epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/vault.md](contracts/vault.md), "Readings", 9 to 19.

- **Where a record's blob lies.** No record names its blob, so each blob lies in a folder named by its record id, `blobs/<record>/<blob id>`, and the sweep asks the log for that record. This departs from the foundation's flat `blobs/<random id>`; a map beside the log, or record ids in the key file, would keep the flat layout.
- **The caller seals each blob once** with the vault's keys and passes it in the batch, so a retry passes identical bytes.
- **Heads are compared** for kinds whose `prev` replaces; a kind whose `prev` is always empty cannot fork and is appended with no comparison.
- **A batch waits for its clock** at most 100 readings, 1 ms apart, then refuses with `clock-behind`, writing nothing.
- **A log in memory** has no file to sync after its commit.
- **Rule-set records come from the caller**, so the vault does not depend on the rule engine; a set's hash is held when a head of its subject in the rule-set lane names it.
- **An init cut short** is taken over: a key file whose key the store holds is kept, one whose key was never put is replaced, and what a killed CER init leaves in `store/` is CER's to remove. `open` finishes rule sets a cut init missed, and refuses any name in `store/` that CER does not write.
- **The sweep** removes an orphan's folder and its data keys, and a cut write's temporary files, without a tombstone or a new generation.
- **The key file** is written again at its generation before each batch's commit that brings new data keys.
- **CER's refusals** are `store` with CER's code only.

### Readings of the vault's reads

Found at F4.2b ([E07-T03](../development/epics/epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md)): readings of the foundation where it is silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them before the first vault. Each is in full in [docs/contracts/vault.md](contracts/vault.md), "Readings", 20 to 30.

- **The map's file** is `idem` in the vault folder, sealed as `pneuma-snapshot/0`, a format the index snapshots of F9.1a can share: format, role and seq in a header that is the AAD, the body sealed under the snapshot key.
- **The map is sealed only when the caller asks**, beside the index snapshot; a start-up reads the rest from the blobs past the file's seq, and a file that does not open, or names a seq past the head, is ignored and the map rebuilt from the first entry.
- **A batch with some blobs held** is refused with `partly-held`, writing nothing; one with all held is `Written::Already` with the receipts of the last blob's batch. The capturer looks up keys first with `Vault::lookup`.
- **The original receipts** are every entry with the record's `received_at`, read back from the log, each marked a duplicate. A retry of a committed capture is now `Written::Already` and syncs nothing.
- **The fact log** is a `MemFactLog` held in memory and read on after each batch; `facts()` returns a reference to it.
- **A record that fails its checks** is left out of the fact log, and the vault opens; its hit check reports it.
- **Blob states.** A tombstone naming the record is `Erased`; no folder, no blob file or no data key is `Missing`; two blob files, or one that does not open or hash as its record's, is `Altered`.
- **A broken chain** unverifies both entries of the failed link and every later one; the last entry is checked against the head; any refusal of the inclusion proof unverifies every covered entry.
- **The open-time check keeps a verdict per entry**, not its leaf hash: a departure from the foundation, since no leaf hash is read again once the proof has run.
- **An export's codes come from the caller**, checked as decimal strings below 2^1024 for held records, and are written with the rule-set records as `pneuma.json` beside CER's files.
- **Export retries, offline checks and checkpoints** are F5.3's; an export to a folder that exists is CER's `S_EXISTS`.

### Readings of the kind profiles as data

Found at [E40-T07](../development/epics/epic-40-shared-vocabularies/tickets/E40-T07-profile-data.md): readings where the epic's sources are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. Each is in full in the ticket's Result.

- **A profile's hash** is the sha256 of its file's bytes, pinned in `profiles.toml` beside the files. A file whose bytes differ is refused, so a change is a new version in a new file.
- **O requirements** are finding 03's "Fixed" lines, and **X** its defaults and exceptions. Each names the rules that realise it, checked only to exist. `draft-satisfies` stays a default rule although finding 03 calls the draft case fixed; no rule text changed.
- **A kind's result is read through its profile's statuses.** The spike's output now names each kind's status, or null.
- **Every snapshot names all three profiles and the rule set**, by id and sha256.
- **Terms.** Each term belongs to the profiles whose nodes name its local predicate. `swo:0000002` is used by no profile. `swo:is-version-of` has no register row, so its version and licence are recorded as unrecorded. No term affects a conclusion, which the run checks.
- **Task 5's new version is made in the run and in tests, not committed.**
- **The spike runs in CI as a test** in the `vectors` job, so a claim can cite its id ([contracts/ci.md](contracts/ci.md), reading 48).

### Readings of the derived passes

Found at [E34-T09](../development/epics/epic-34-kinds/tickets/E34-T09-derive-passes.md): readings where the ticket, the subject walk contract and the proposal are silent. They are the plan's readings, not the owner's decisions, and the owner may change any of them. The contract's section 2 states the map and its check.

- **The pass map** is `spikes/subject-walk.passes.toml`, beside the rule set. It names the set by id, lists the four passes in walk order, and gives each its rules, overturn conditions and declared reads. A spike trace records the set's id and hash and the map's SHA-256.
- **What a pass may read.** Checked facts, and its own conclusions. An earlier pass's conclusion, or an inferred fact such as the harness's proposal, only when the pass declares it: an inferred fact is not a checked fact. A later pass's conclusion is refused even when declared. Overturn conditions are checked as rules are.
- **One pass each.** Every rule and overturn condition is in exactly one pass, an overturn condition is in the pass of the rules it targets, and a predicate is concluded in one pass only.
- **Heads are about the subject.** A rule in the map takes the walk's subject as its head's first argument and has no other variable there, so "why not" can be asked of one ground head.
- **O** lists the checked facts that fit a body atom of the pass's rules or overturn conditions with the subject bound, the fixed-rule conclusions held, and as gaps the rules whose "why not" is a missing premise. Its `reports` list is empty until Epic 41 admits outside tools' reports.
- **X** lists each candidate of a default rule of the pass, with its fate and status. "No default or exception in the pass" is read as none with a candidate in the run, so it records `no-applicable-adaptation`; a default with no candidate shows as a gap at O.
- **O and X under the decision of 2026-12-12.** An overturn condition's checked premise is listed at O, as checked evidence the pass reads, and its effect on the default at X. A fixed rule over a default premise is held at O and keeps the default's strength, so a conclusion at O is not therefore beyond defeat.
- **The spike's rules.** Two fixed rules replace hand-written passes: the recorded timeout in the pass from node 0, with the 30-second limit as a `count`, and observed adoption in the pass from node 6, whose missing premise is the gap at node 7. The report rule is in the pass from node 6, which starts at Coupling. The set keeps the id `pneuma-rules-subject-spike/0`, since it is a spike's set that no vault holds; its hash changes.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault.

- **Durable writes on macOS** (question 25, for F4.2a): `sync_durable` on `store/log.db-wal`, opened read-only, after each `commit` and before any receipt, with CER unchanged; blobs and the key file go through the same seam. A counting seam shows the sync last before every receipt of a SQLite vault. Its cost per batch on a Mac's disk is not yet measured: the `macos` job runs the tests, not a timing. The reading is in [contracts/vault.md](contracts/vault.md), section 8.4.

## 2026-12-12

- **Bounded continuity: seven additions from the BCP-2026 draft.** A review of the draft against the design found most of its discipline already here: inference proposes and checked evidence decides, the six statuses, fixed and default rules with overturn conditions, outranking and stages, replay independent of order, captured tool reports only, and tombstones. Seven things were missing; each is now in the design.
  - **Session lineage.** A session the client names as forked, resumed or continued from another counts with its parent as one citing session. Chosen over counting each session id alone, which lets a fork's copied history count a use twice, and over guessing parents from shared text. Where no parent is given, the record says so (design 6).
  - **Recorded gaps.** Capture turning on or off is an event, and turns the client's ids or transcript show the app missed get a `not-captured` event. Chosen over silence, which reads a gap as nothing having happened (design 6).
  - **Erasure survives a restore.** The anchor file lists tombstones, and a vault behind it re-applies each erasure before reading. Chosen over leaving it as a risk, since crypto-shredding re-wraps a key file that a backup still holds (design 6, 11).
  - **Reported facts.** Hook ids and the model's name are a class of their own: they key and link records and never admit evidence alone. A fact not given is recorded as not given (design 9).
  - **Taint flags and clearing.** A model may flag its own session's turns as suspected injection, which only adds taint. Only the person clears taint, and clearing is an overturn condition on it. This answers [foundation](foundation.md) question 17 and design 12, item 7 (design 6, 7).
  - **Tickets cite tests, not just jobs.** CI writes a report of each job's tests and vector hashes, and a captured claim must name a test that passed in it. Every warranted claim says what would establish or defeat it (design 10).
  - **Conformance claims.** The vault rates impact 2, action authority 1, dependency 2 and state sensitivity 3 on the draft's scale, so it owes that third level's controls. A claim of passing names the build, rule versions, vector hashes and CI run, and lists what was not run (design 10).
  - **Tickets aim for the full score.** A ticket's record is graded with the vault's own bands and lowest-level rule, counted by `plan_walk.py` and never written, so the full score is the aim of every ticket: faithful, well linked, checked and used. Chosen over prose alone, which an agent could claim without counting ([E42-T12](../development/epics/epic-42-plan-with-own-logic/tickets/E42-T12-ticket-grades.md)).
  The draft's signed manifests, named principals, lifecycle states, emergency access, multi-party approval and retention schedules by level are not taken: they govern deployed agents, and the vault has one person and no agent identity. "Nothing deleted until erased" stands as the vault's retention schedule. Tickets: [E08-T07](../development/epics/epic-08-erasure-and-recovery/tickets/E08-T07-erasure-survives-restore.md), [E14-T06](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T06-session-lineage.md), [E14-T07](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T07-capture-gaps.md), [E42-T10](../development/epics/epic-42-plan-with-own-logic/tickets/E42-T10-ci-test-reports.md) and [E42-T11](../development/epics/epic-42-plan-with-own-logic/tickets/E42-T11-stated-overturns.md), with revisions to E14-T03, E15-T04, E19-T01, E24-T03 and E29-T05.

- **Outside tools' reports: captured runs only.** The app runs no outside tool. A report from a reasoner, validator, test runner or similar tool is a checked fact only when it reaches the log through a path a model cannot write: a hook or CI capture of a run the person or CI started, carrying the tool's name and version and the hashes of its pinned inputs and its output. Plain code checks those bytes and hashes; the report's conclusions are taken as the pinned tool's and labelled with it. A report a model ran, wrote, quoted or pasted is inferred: it can propose a check and supports nothing. Every admitted report can be overturned when a pinned input changes, its tool version is withdrawn, or a later report from the same tool on the same inputs disagrees. Chosen over the app running a bundled tool, which would break "calls no outside program" and need a runtime, and over treating every report as inferred, which would leave a checked test run supporting nothing. [Epic 41 finding 01](../development/epics/epic-41-external-ontologies/findings/01-federation-review.md), X01 and X02 · [E41-T01](../development/epics/epic-41-external-ontologies/tickets/E41-T01-admit-tool-reports.md)

- **Constraint and adaptation: two roles, one name.** The words keep both of their uses, and each use is stated. Chosen over making every constraint item a fixed conclusion, which would move the evidence set's exceptions out of the rule engine and change its hash and every grade id, and over separate words for the logic, which would drop the proposal's account of how requirements and exceptions relate. This choice matches the shipped rule sets and keeps every hash.
  - **In the logic**, constraint is what a pass requires before anything follows: checked premises, fixed rules and admissibility checks, such as overturn conditions that read only checked evidence. Adaptation is what can give way within those requirements: default rules, their exceptions and outranking, and the person's later acts.
  - **In the grade**, the constraint half is the checked evidence a centre pass requires, and the adaptation half is the person's later acts. The evidence set admits a constraint item through default rules, because admission has exceptions (tainted, model-written, already counted). So a constraint item can be defeated. Only a fixed rule's conclusion over checked premises cannot.
  - Nothing in the code, the rule sets, the vectors or their hashes changes. The proposal, the design's words table and the subject walk contract say this.
  - **Correction to the entry of 2026-12-11.** The rename kept every code and the id of every record but grades. It changed the evidence set's hash under `pneuma-rules-evidence/0`, the schema hash of `pneuma/grade@1`, the id of every grade event, and the names the vectors and refusals carry. No vault existed, so nothing stored changed. [Epic 06 finding 05](../development/epics/epic-06-decide-and-state/findings/05-rename-review.md) lists them.
  [docs/proposed.md](proposed.md), sections 1 and 8 · [E34-T07](../development/epics/epic-34-kinds/tickets/E34-T07-constraint-adaptation-meaning.md) · [Epic 34 finding 03](../development/epics/epic-34-kinds/findings/03-ontology-integration.md)

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault.

- **Secret-screen scope** (question 14, for F4.3): the screen runs on every stream a capture seals, with the six declared classes of `docs/contracts/screen.md`, placeholder exclusions, per-class counts kept, leftovers counted with a `screen-leftovers` token, and no fingerprint of any secret. No class for long hex runs, emails, IP addresses, phone numbers or decentralised ids, so commit hashes, content hashes and `record://sha256` citations are kept. Personal-data classes come later as a new screen version. [docs/contracts/screen.md](contracts/screen.md) · [E07-T04](../development/epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md).

## 2026-12-11

- **Front-load the integrated ontology.** The subject ontology, subject-walk flow rules and defeasible logic from Phase 3 (Epic 34) are integrated into the design now rather than deferred. The existing record-walk centre halves previously called **Truth** and **Care** are renamed **Constraint** and **Adaptation** throughout the design and contracts. In the integrated view:
  - **Constraint** (was Truth) is the centre half that records fixed, checked evidence: the bytes are the model's and the source is verified.
  - **Adaptation** (was Care) is the centre half that records authorised exceptions and the person's later acts: the person kept or used the record.
  - The rule engine's fixed rules, default rules, overturn conditions and priorities express the ontology's defeasible logic.
  - Subject walks reuse the same eight kind positions but interpret them through the ontology's S1/S2 frame and O (constraint) → X (adaptation) passes.
  The design.md words table and the subject-walk contract are updated first; the code, rule sets and vectors follow in a controlled migration so existing record ids, codes and hashes remain valid (corrected on 2026-12-12: grade ids and two hashes changed). [docs/proposed.md](proposed.md) · [docs/contracts/subject-walk.md](contracts/subject-walk.md) · [Epic 34](../development/epics/epic-34-kinds/README.md)

## 2026-12-11

- **Subject walks.** Phase 3 includes a subject walk driven by the goal of the turn. It uses the eight kind positions and O (constraint) → X (adaptation) passes. The harness supplies recorded proposals and the rule engine derives assertion statuses from recorded inputs. The trace is versioned separately from placement codes. Epic 34 closes on a replay and revision demonstration. [Subject walk contract](contracts/subject-walk.md) · [Epic 34](../development/epics/epic-34-kinds/README.md)

## 2026-12-09

- **Mutation policy.** The workspace's cargo-mutants run is started by hand, at the end of each milestone, not every night: one part of [foundation.md](foundation.md) section 12's question 22 changed from its default. Each nightly run took 400 to 1,200 minutes of runner time over its eight shards, and more as crates are added. The rest of the default stands: cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`, `--in-diff` on pull requests, and the hand list for rule text. `.github/workflows/mutants.yml` has no schedule ([contracts/ci.md](contracts/ci.md), section 4 and readings 13, 22 and 23).

## 2026-12-08

### A second list of due events

Found at F3.6; a check of the plan, not an owner's decision. Foundation 5.5 says due events at the same seq, period and rule hash "are empty the second time". A link event regrades its pair's records only once it is logged, since the grades count items only from logged facts, so a first reading listed that recount in a second call, which foundation 5.5 does not allow, and read it inside its own write batch, at a `received_at` the writer cannot know before CER commits the batch. `due_events` now lists the recount itself, after the link events and read at the same seq: it folds the list over a copy of the fold and lists what is due then. A relink and its recount are one list in one write batch, as question 19's default (2026-12-06) asks, and a second `due_events` is empty at every seq of the state vectors ([contracts/state.md](contracts/state.md), section 7.4 and reading 40; T18). Foundation 5.5 holds as written and needs no amendment.

### Properties over generated inputs

Found at F3.6; properties added beyond the plan's matrix, not an owner's decision. Foundation 2.5 names the tool for properties, "`proptest` 1.12, with regression files committed", and 5.1's matrix says how many each crate has: four for `pneuma-state`, those of 5.5, and none for `pneuma-decide`. 5.5 compares `pneuma-state`'s fold with the Python reference's over scripted sessions and seeded random logs, and generated logs would be the fold's natural input; but a log the fold takes is one a writer wrote, ids sealed, `prev` chained and due events written as the fold lists them, and no Rust writer exists before F4. Both crates add properties beyond the matrix, over what a test can generate without a writer. `pneuma-state`'s (T26) generate cuts of the vector logs, a seeded order, a write batch after the cut that links two of the cut's records, a later time for the due events, and one change to the next item, and take whole generated logs from F4's capture writer and F10's idle pass when they land ([contracts/state.md](contracts/state.md), reading 51). `pneuma-decide`'s (D39, D40) generate seeded orders of its cases' batches and batches with one part cut ([contracts/decide.md](contracts/decide.md), reading 87). The vectors' ten seeded random logs, written by the Python reference, stay the generated logs the Rust fold is compared with until then. Foundation 2.5 and 5.1 hold as written.

### One time for two batches

Found at F3.6; an amendment of the plan's F4.2a and F4.4 rows that takes a recommended default, under the approval of recommended defaults on 2026-12-05; not an owner's decision. `pneuma-state` reads a run of log items with one `received_at` as one write batch, and CER gives a batch the last one's time when its clock repeats, steps back or its next reading falls in the same millisecond as the last batch's (CER `crates/evidence-log/src/clock.rs:74-79`), so two batches could fold as one. The plan's steps for the writer did not ask for distinct times. They now do, as [foundation.md](foundation.md) section 12's question 28, "Distinct batch times" (F4.2a), whose default this takes: the vault opens each batch past the last batch's `received_at`, waiting for its clock or refusing the write. Foundation 3.3's "One batch per capture" for `pneuma-vault`, 5.8's batch tests and 7.1's F4.2a row, with its entry in [foundation-steps.json](foundation-steps.json), ask it of the vault under a `ScriptClock` that repeats a reading, one that steps back and one whose next reading falls in the same millisecond as the last batch's; 5.9's batch times and 7.1's F4.4 row, with its entry, ask that two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state` ([contracts/state.md](contracts/state.md), reading 1). The question's alternative, a batch marker in the profile at gate D (F11.1), would remove the criteria F4.2a and F4.4 gained; the owner may still choose it before the profile freezes. The default itself is listed under "Defaults taken", below.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault.

- **Distinct batch times** (question 28, for F4.2a; taken at F3.6, where `pneuma-state` reads write batches from equal `received_at`): the vault opens each batch past the last batch's `received_at`, waiting for its clock or refusing the write; F4.2a's and F4.4's rows test it under a `ScriptClock`. The reading is in [contracts/state.md](contracts/state.md), "Readings", 1.

## 2026-12-07

- **Licence.** Apache-2.0, the recommended default of [foundation.md](foundation.md) section 12, question 1. The repository's `LICENSE` holds the licence's text, every crate declares `license = "Apache-2.0"` through the workspace, and CI checks it: the deny job's licence check now covers the workspace's own crates, so a crate without the field fails it, and `pneuma-scan deps` fails a crate whose licence is anything but exactly Apache-2.0. CER is Apache-2.0 too; any binary pneuma ships carries its `LICENSE` and `NOTICE` and the licence notices of every other dependency (foundation 4.3 and 11).
- **Grade reading 6.** The cap applies before the mark, so a capped Thin record can be marked Disputed: question 5's sixth reading of foundation section 12, which the plan took as its default at F1.5, is now the owner's decision. The standing set's `thin(t)` stays the grade counted and capped, so no rule set, vector or code changes. The two stricter forms design 5's words allow (the mark reads the lowest level before the cap, or the cap wins, as DSS does) are not taken; [contracts/grades.md](contracts/grades.md) section 4.4 keeps the switch and the cases either form would change, as a record.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault. Question 1, the licence, and question 5's sixth reading are the owner's decisions, above.

- **Record kinds and field names** (question 2, for F2.1; frozen at gate D): the 22 kinds of foundation 3.3, one `schema.ref` and lane per kind, `@1` versions, ASCII-only profile data, decimal strings for every number. The kinds' tables are in `schemas/pneuma/`, and the contract's readings in [contracts/profile.md](contracts/profile.md), "Readings".
- **Grade readings, the other six** (question 5, for F2.5; taken at F2.4, where the grades contract and its vectors rely on them, a step before the 2026-12-06 entry said; the first and sixth were taken at F1.5): "Established as that period starts" is the final grade from every event received before the period's first instant, and the tick event records the seq it read; ticks only grow, Durable ignores them, and a Durable record demoted with 3 ticks already is out at once; a day is `received_at` seconds divided by 86,400, in UTC, and "once per record per day" uses it; events use the period of their read seq, live recall the caller's clock and the verifier the period of the seq it checks; the linked count is not capped at 16; intact is 0, 4, 5 or 6. The readings are in [contracts/grades.md](contracts/grades.md), "Readings", 2 to 5, 7 and 8.
- **Default place for several modes** (question 21, for F3.1): the smallest open pair or trio covering every mode of the turn, then the lowest block; else the first mode in block order, with the rest in "also". Since block order puts the modes, then the pairs, then the trios, this is the lowest open block holding every mode. The reading is in [contracts/place.md](contracts/place.md), "Readings", 1.
- **A cited record later erased** (question 4, for gate B; its fold part taken at F3.5a, where `pneuma-state`'s reference counts items): items counted while it verified stay counted, and a recount after erasure adds no new item from it; the fold reads "while it verified" as up to the erasure's seq. The verifier's listing of it as erased, and the tombstone's list of the events about it, are F5's. The reading is in [contracts/state.md](contracts/state.md), "Readings", 30.
- **Clearing taint** (question 17, for F3.3b): not in the foundation. A record is tainted from its session's first taint event to the session's end, and nothing clears it; if clearing is allowed later, the person's act is an overturn condition on the taint, in a new version of the evidence set. The reading is in [contracts/decide.md](contracts/decide.md), "Readings", 17.

## 2026-12-06

- **Name.** Pneuma, for the app and its repository. The profile ids begin `pneuma` and are fixed before the first vault (design section 12).
- **Repository.** A new repository, separate from earlier projects. CER is a dependency at a pinned commit and stays unmodified.
- **Accounts.** The first build has no account (design section 1). Sign-in arrives with the hosted parts: sync, sharing and remote MCP. When it does:
  - A DID is minted in the background as the person's unique identifier, keyed to the sign-in method's stable subject. The person never chooses it.
  - No wallet credentials, and no bindings of a DID that the person controls or delegates.
  - First methods: email and password with a second factor (an authenticator app or a passkey). Later: Google, then a frontier-model sign-in if its terms allow.
- **Codes-and-walks readings.** Items 6, 12 and 13 of the spike's section 7 take their recommended readings as defaults, under the approval of recommended defaults on 2026-12-05: citations cap at 16 and recall refuses "cites at least k" above 16; codes are named `place` and `also-<address>`; a query placed at the core is an unknown place. The owner may change them before the first vault.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them. Question 1, the licence, is not taken: it waits for the owner, so the workspace has no licence field yet.

- **Mutation policy** (question 22, for F0.5; its per-crate part is taken at F0.1, where `.cargo/mutants.toml` lands, and the rest at F0.5, where `.github/workflows/mutants.yml` and `tools/hand_mutants.toml` land): cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`; nightly over the workspace and `--in-diff` on PRs; a hand list for rule text.
- **Python reference depth** (question 12, for F0.2): section 2.2's table, about 2,800-4,200 lines of standard-library Python in `tools/ref/`, with published data instead of Python for AEAD and word breaks.
- **Vector layout** (question 13, for F0.2): one folder per generator under `spikes/vectors/`, the manifest `tools/vectors.toml`, and the spike's `--check` narrowed to its own top-level files and `dictionaries/`.
- **Rule-engine semantics** (question 6, for F1.1a): team outranking; ambiguity blocking with a readable `undecided`; outranking completed transitively by the engine; no negation and no recursion; no arithmetic beyond comparing a count with a parameter. The contract's readings are in [contracts/reason.md](contracts/reason.md), "Readings".
- **Rule-set versions** (question 3, for F1.5): every set starts at `/0`, as `pneuma/0` and `pneuma-reason/0` do, and the decay windows live in a parameters-only `pneuma-rules-decay/0`, whose hash keys every age event. The six draft sets are under `rules/` ([contracts/reason.md](contracts/reason.md), section 9).
- **Abstain order** (question 15, for F3.3d; F1.5's draft of `pneuma-rules-recall/0` already orders the reasons so): design 7's proposed order, out-of-scope, unknown-place, unknown-terms, none-verified, no-match, as outranking data in `pneuma-rules-recall/0`.
- **Relinking in the first slice** (question 19, for F10.2; F1.5's draft of `pneuma-rules-links/0` already relies on it, [contracts/reason.md](contracts/reason.md), reading 51): a move or place correction retires the links its old path supported and adds those its new path supports, with both records recounted in one batch; the shared-kind rule ships dormant until kinds exist. So the draft keeps a moved pair's link while a checked fact still confirms it: confirmation outranks retirement there, the other way round from foundation 3.3's draft table.
- **Quote and witness normalisation** (question 8, for F3.2; taken at F1.5's draft of `pneuma-rules-evidence/0`, since design 5 compares a witness "after the rule version's stated normalisation", [contracts/reason.md](contracts/reason.md), reading 65): for quotes, CRLF and lone CR become LF and runs of U+0020 become one, nothing else, so NFC and NFD forms do not match; for witnesses, the same, then U+0020 and LF trimmed at both ends. The evidence set states both as the parameters `compare_norm` and `witness_norm`, so phase 0's client tests change either by a new version of the set.
- **Grade readings** (question 5, for F2.5; its first and sixth readings are taken at F1.5, where the draft of `pneuma-rules-standing/0` relies on them, [contracts/reason.md](contracts/reason.md), reading 47, and the other six at F2.5): the final grade is the counted grade, then the model-written cap, then one step down if any supersession stands, a contradiction then being ignored, and otherwise a contradiction marks Thin as Disputed; the cap applies before the mark, so a capped Thin record can be marked Disputed. The draft writes that precedence once, as the standing set's `demoted` and `disputed`.

### Gate A

Foundation 7.2's gate A, recorded at the end of F1 (step F1.5): it holds. This is a check of the plan, not an owner's decision.

- Each first-slice decision of design 9's table (which place is in force, which evidence counts, whether a supersession or contradiction stands, recall eligibility and abstention, and link confirmation and relinking) is written as a rule set under `rules/`, with the decay windows as a parameters-only set. Each passes the checker; removing any one of its rules, overturn conditions, conflicts or outranking pairs changes some hand-written case; and no order of any list changes a run (`crates/pneuma-rules/tests/shipped.rs`).
- No decision needs recursion inside a run: no set has a loop, and the longest takes three stages. A chain of supersessions needs none, because a maker's standing reads its own count as of the previous seq, before any demotion.
- No status is set by plain code beside a set. Plain code writes byte and id checks, log order, counts, period arithmetic and the log's own earlier events as facts, and applies what the sets conclude. Two precedences that foundation 3.3's drafts left to plain code are rules in the drafts: a source's later claim replacing its earlier one, and a contradiction ignored while a supersession stands.
- Design 9's table needs no amendment. Two seams follow: F2.5's `Standing` takes the standing set's `demoted` and `disputed` and applies them, so its final grade does not decide that precedence again; and F3.3a to F3.3e finalise the sets against the readings in [contracts/reason.md](contracts/reason.md), section 9.

Rechecked after an independent audit of the gate, which found three sets deciding against the design and the removal test weaker than design 9 asks: it still holds.

- The place set: a refused later claim no longer replaces the earlier one, and a closed category refuses the person's claim too (readings 38, 39 and 57). The evidence set: a second paste by one capture path is no witness, and a quote counts only when its record verifies (readings 58 and 59). The links set: a model-written record's citation confirms no link (reading 60). The standing set: supersessions and contradictions are inferred facts a model can write, so the precedence of a supersession is a conflict, not an overturn condition (reading 61). Each change has its cases, written from the design's text.
- Plain code still sets no status: it writes a refused claim, a repeat paste and a model's citation as facts like any other, and the sets refuse them.
- A removal the checker refuses now runs its cases on a repair of the set, so a rule that decides nothing fails even inside an outranking chain (reading 62); each predicate's origin and flags are pinned to design 9's classes; and fourteen hand mutants cover rule text that removal cannot reach. The checker also counts a predicate a conflict joins to a model's fact as one a model can write (reading 5); no shipped set reaches that channel.
- No recursion is needed: the standing set now takes two stages, and the longest set, recall, three. Design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

Rechecked after a second audit, which found two sets deciding against the design, cases of one record where the decisions join several, and gaps in the removal repair and the checker's tests: it still holds.

- The standing set: a retraction names the one supersession or contradiction it retracts, `retracted(s, t)`, so retracting one of a note's contradictions leaves the others standing (reading 63). The place set: a retracted claim places nothing whatever its source, and stops replacing (reading 64); a model's claim of the record's default place is not placed but still replaces the model's earlier claim, and the person's claim of it places as any other. The evidence set decides as before; its `already_counted` now says plain code counts an earlier reply in the same batch too (reading 45). Each change has its cases, written from the design's text.
- Every set has cases with several records, claims, targets or uses in one batch, so a variable renamed or a key narrowed changes some case; each rule's kind is pinned, and 39 hand mutants of the sets' text are killed. A refused removal's repair now also drops a conflict on a predicate it makes given (reading 62), and a lint fixture grows the model-writable set through a conflict alone (L14-conflict-written-chain).
- Plain code still sets no status, and no set needs recursion. Design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

Rechecked after a third audit, which found a variable of the evidence set that no case pinned, a normalisation that set did not state, and gaps in what the sets and the contract said: it still holds.

- Every set decides as before. V7-second-paste-both-ways, a hook capture and two pastes of it in one batch with every match plain code writes, pins the reply `same-path` refuses, so the second recheck's claim that a variable renamed changes some case holds again, and a hand mutant renaming it is killed. The evidence set now states its compare and witness normalisations as parameters, so a change to either moves its hash (reading 65; question 8's default, taken above).
- Plain code still sets no status. It reads the "also" entries in force from the one claim, or the default, that the place in force names, and `same-as-default` compares the address alone (reading 66), though the fourth audit found that this left the person's act that sets only "also" entries to plain code, which wrote it as a claim of the address in force (the fourth recheck, below); and it writes each pair of the links set with the lower record id first, as two rewritten cases now do (reading 67).
- Each set's limits are pinned, and 42 hand mutants of the sets' text are killed. Reading 54 no longer says the limits bound all of a run's work: the fate step's comparisons grow with the square of the heads under one key, which no shipped set meets with the facts plain code writes, and F6.3's scale job is to keep that case.
- No set needs recursion, and design 9's table still needs no amendment.

Rechecked after a fourth audit, which found the person's act that sets only "also" entries left to plain code, a disjunct of the evidence set's `already_counted` that design 5 does not ask for, and edges of the checker and the removal repair that no test reached: it still holds.

- The place set now decides the "also" entries in force beside the place: `place(r, a, s, c)` names the claim whose address is in force, or the record for the default, and `also(r, c, s)` the act whose entries are. The person's act that sets only "also" entries outranks the entries of the claim the place names, the person's later act replaces it, and it is refused when closed or retracted (reading 66). Plain code no longer writes that act as a claim of the address in force, so the person's target is never filled in from a model's claim, and a model's address is never labelled the person's. Ten cases, written from design 3's text, give it; the place set now takes three stages, as recall does.
- The evidence set: `already_counted` is per citing session alone. The person's acts on a record that count once per day are care that plain code counts, and refuse no session's use (reading 45; V6-other-session).
- Four lint fixtures reach the edges of the checker's two least fixpoints, and a removal test finds an outranking pair that decides nothing (reading 62); each kills a hand mutant of the checker or the repair that every test passed before. 51 hand mutants of the sets' text are killed.
- Plain code still sets no status, and no set needs recursion. Design 9's table still needs no amendment, since design 3 makes setting "also" entries one of the person's placements, so the table's "the person's claims and retractions" and its outcome cover them, each labelled by its own source (reading 66), and no default of foundation section 12 was newly taken.

Rechecked after a fifth audit, which found a variable of the place set's new "also" rule that no case pinned, wording that would let plain code write the place and evidence sets' facts against the design, and two edges of the checker that only the reference's tests reached: it still holds.

- Every set decides as before. P3-also-claim-retracted, a claim that replaces the person's act and a later claim retracted, pins the claim `later-also-replaces` reads, so the earlier rechecks' claim that a variable renamed changes some case holds again for the "also" rules, and a hand mutant renaming it is killed. The place set now says each claim and each act names one record, so entries set on several records are one act per record (P3-also-two-records), and that `closed` names a claim of either source whose address or any "also" entry is not open (readings 57 and 66). The evidence set's `already_counted` names only a use the set admitted, or an earlier reply of the session in the batch, so a session's first use of its own earlier turn counts (reading 45). Each change has its cases, written from the design's text.
- Plain code still sets no status. It labels the address by the place's source and the "also" entries by `also`'s, and the `place` tool answers `in_force` for a model's claim whose address is in force beside the person's entries (reading 66). Reading 5 now names every conflict of the shipped sets, and the fourth recheck's reason for leaving design 9's table as it is now reads as reading 66 does.
- Two lint fixtures, L10-mixed and L14-builtin-written-pair, each kill a hand mutant of the checker that every crate test passed before. 52 hand mutants of the sets' text are killed.
- No set needs recursion, design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

### A property the plan states too broadly

Found at F1.4; a check of the plan, not an owner's decision. Foundation 5.2's property "adding an outranking pair never turns a held atom undecided" is false as written. With `x` and `y` undecided, a pair that holds `x` can give a later stage a new candidate that leaves a held atom undecided; and a pair that removes an undecided key can stop an overturn condition that read it, with the same candidates as before. [contracts/reason.md](contracts/reason.md), reading 17, narrows the property to the stages whose candidates, and the overturn conditions that match them, the pair leaves as they were; `crates/pneuma-rules/tests/props.rs` tests the narrowed property and runs both counterexamples. Foundation 5.2 keeps its wording until the plan is next amended.

## 2026-12-05

Design v3 accepted with every recommended default:

- **D1, rule engine.** A small in-process engine of default rules, fixed rules and overturn conditions, with outranking and a why and why-not trace. Rule sets are versioned data; results never depend on rule or fact order (design section 9).
- **D2, model-written records.** Written no higher than Thin. A model's supersession or contradiction stands only on the person's own acts.
- **D3, decay.** DSS's periods and windows as the first rule version, recalibrated later by replaying the log.
- **D4, pastes and capture cards.** An unmatched paste is kept as "saved, not yet in recall" until another capture path matches it.
- **D5, lattice and codes.** Codes are coordinate/0 decimal strings in every layer; shared depth is tested over all 18,278 valid paths.
- **D6, similarity and the idle pass.** The similarity model is chosen in the phase 0 spike; similarity is never evidence.
- **D7, CER.** CER stays unmodified. This vault holds real conversations, which is the app's own departure from CER's stated use.

### Read what a witnessed reply confirms

On 2026-12-25 the owner asked for a ticket that widens what the reader takes as a stated fact, and for one experiment that uses the latest work. [E59-T09](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T09-stated-facts.md) writes `lasting-facts-predicates/1` in the assistant-eval spike and measures three readers on the scripted histories. This grants a trial only. It changes no stored data, shipped rule, tool result or live recall, and it leaves `lasting-facts-predicates/0` and the facts made under it alone.

Three questions from the trial are the owner's and are not answered here: whether an assistant's witnessed confirmation can support a fact about the person, whether a statement that says it replaces what came before decides between two values, and which predicates last. The [finding](../development/epics/epic-59-order-and-fact-axes/findings/09-stated-facts.md) sets them out.

### Sources, replacement and lasting for checked facts

On 2026-12-25 the owner accepted three recommendations that followed [E59-T09](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T09-stated-facts.md)'s trial. They answer the three questions its [finding](../development/epics/epic-59-order-and-fact-axes/findings/09-stated-facts.md) left open and set what later experiments may build. No prototype moves to the product in this decision. Stored bytes, shipped rules and tool results stay as they are.

- **Sources.** An assistant's confirmation does not support a fact about the person on its own. A fact rests on the person's own witnessed prompt, with the reply that confirms the same subject, relationship and value as its second record. It takes the weaker grade of the two. It ends when either record is withdrawn, erased or tainted. E59-T09 read the reply alone, so its 817 of 1,046 is a ceiling for the paired reading, which is not measured.
- **Replacement.** A statement decides between two values only when its own opening words, from a closed list, say it replaces what was said before. It must be in the person's own words, and it replaces only earlier statements of the same subject and relationship in the same device's log. A named day still outranks it. Withdrawing it restores the earlier value. Two plain statements that differ are never ranked, and across devices they stay undecided unless a day is named. This is a new version of the dated rules with its own version id. It is no rereading of E52-T03's.
- **Doubt.** An unwitnessed record, such as a paste or a card, replaces nothing. When it states a different value for the same subject and relationship, the topic is marked in doubt and the reader says so or stays silent. This mark is not built or measured.
- **Lasting.** A predicate lasts when it says what holds until something says otherwise. It fades when it says what happened on a day. The 14 added predicates of `lasting-facts-lasting/1` pass that test, and it is the test for any later predicate. Each served fact carries the date it was stated. Change is for the replacement rule, not for fading.

One thing is left open. The lasting list keeps a fact only when its source stands at Established or above. Of the 220 answerable probes the best reader left silent, 116 rested on a Thin record alone. How a fact stated once comes to a grade that keeps it is not decided here.

### Class affinities in the synthetic reader

On 2026-12-25 the owner authorised [E60-T06](../development/epics/epic-60-retention-and-abstention/tickets/E60-T06-class-affinity.md). Try both subject frames as roles of classes and compare prescribed links with links derived from prior synthetic history. Build independent examples. Keep external taxonomies out of the repository and the build. A link may suggest where to look. Only checked evidence can support an answer. This grants no change to stored data, product rules or live recall.

### Question wording, selective traversal and long histories

On 2026-12-25 the owner requested a synthetic comparison of identification from the question alone, filtering before the context budget and longitudinal replay including all 200 original rare misses. Keep the [Epic 60](../development/epics/epic-60-retention-and-abstention/README.md) experiments isolated. Preserve the original controls, count losses as well as gains and require an eligible witness before answering. No change to the product, its rules or stored data.

### Five parallel experiments

On 2026-12-26 the owner authorised the ranged working set, question scope and clarification, independently witnessed rare facts, safe fallback and isolated inference adapter including its CI coverage and synthetic browser provider. [Epic 63](../development/epics/epic-63-long-lived-retrieval/README.md) holds the three retrieval trials. E59 and E61 retain their own checkpoints. Compare withholding on later disagreement and withdrawal of either side of a pair in the trials. Product policies, stored bytes and real providers remain outside this decision.

### Checked retrieval across long histories

On 2026-12-27 the owner asked to try safer retention of rare facts, resolution of ambiguous subjects and separation of supported corrections from disagreement. [Epic 64](../development/epics/epic-64-checked-retrieval/README.md) also tests when four axes could earn their extra space and work. These are synthetic comparisons. The E59 decision to keep the plain reference stands unless the new comparison supports reconsideration. Product admission, rule changes and stored formats remain outside the trials.

### Retrieval as evidence changes

On 2026-12-27 the owner requested the four experiments proposed after [Epic 64](../development/epics/epic-64-checked-retrieval/findings/99-finalise.md). [Epic 65](../development/epics/epic-65-retrieval-continuity/README.md) tests incremental lookups across changes, neutral reconfirmation, resistance to revival after erasure and broader natural questions. The trial uses synthetic histories. Production behaviour, validity rules, source grades, stored formats and erasure guarantees remain unchanged.

### Turn by turn chat

On 2026-12-27 the owner requested a chat experiment using a provider API and prior relevant records from Pneuma. [Epic 66](../development/epics/epic-66-turn-recall/README.md) limits the trial to a fixed synthetic script. Provider use is manual, with no key or external call in ordinary CI. It changes no shipped rule, tool, stored format or account policy.

<a id="cited-answers"></a>
## Cited answers and structured interpretation

On 2026-12-28 the owner requested direct delivery of verified facts with citations, scoped assertions for model interpretation, broader relationship checks and repeated inference across providers with individual synthetic responses available for review. [E73](../development/epics/epic-73-cited-answers/README.md) measures these in an isolated chat experiment. No change to the store or to source standing follows.

<a id="scoped-objections"></a>
## Subject boundaries and quantity interpretation

On 2026-12-29 the owner prioritised subject-scoped objections and quantity interpretation. [E74](../development/epics/epic-74-scoped-objections/README.md) keeps cited delivery direct by default and structured interpretation optional in the isolated trial. No production adoption or change to the standing of evidence follows.

<a id="model-continuity"></a>
## Cross-model continuity

On 2026-12-29 the owner requested [E75](../development/epics/epic-75-model-continuity/README.md) using the chat interface, three models, a restart, and recent, ordinary retrieval and full-history controls. Test rare recall alongside it. This is a synthetic experiment only.

<a id="intent-continuity"></a>
## Intent and continuity

On 2026-12-29 the owner asked for [E76](../development/epics/epic-76-intent-continuity/README.md). Keep cited delivery first, test earlier requests and four-axis interpretations, rerun the original rare questions and then use longer independent conversations. Keep all changes experimental.

<a id="conversational-meaning"></a>
## Conversational meaning

On 2026-12-29 the owner requested [E77](../development/epics/epic-77-conversational-meaning/README.md). Test speech acts, scope and independent verification of model proposals. Keep direct cited factual replies in the isolated comparison and use new independent conversations.

## Goal evaluation

On 2026-12-29 the owner requested [E78](../development/epics/epic-78-goal-evaluation/README.md). Use the existing full score of 6 × 7 × 8 for display. Trial per-task selection for complete model proposals. The application owns record integrity and checks. Keep the direct cited route, shipped grades and default provider unchanged.

## Domain performance

On 2026-12-29 the owner requested [E79](../development/epics/epic-79-domain-performance/README.md). Measure verified use and separate histories for capture, interpretation, correction and retrieval. Check the subject and foundation domain independently of the capture mode. Use stronger local providers and an independent task author. Keep the trials isolated.

## Verified maturation

On 2026-12-29 the owner requested [E80](../development/epics/epic-80-verified-maturation/README.md). Persist verified-use maturation in application capture. Test property-level interpretation and model source suggestions checked by the reader. Compare larger local providers using independently randomised source order. Use scripted data only.

## Recount and continuity

On 2026-12-30 the owner requested [E81](../development/epics/epic-81-recount-continuity/README.md). Trial historical recount after taint or clearance, stronger subject-role interpretation and continuity across application restarts. Keep cited answers direct and model proposals advisory. E80 remains opt-in.

<a id="model-agnostic-runtime"></a>
## The model-agnostic runtime and the identity core

On 2026-12-30 the owner set Pneumeral's main value proposition: a standalone, long-lived assistant whose identity and state live in the Pneuma suite, with inference as a pluggable component. After a review of AyvaDashboard's DID and ledger model, the owner decided:

- The identity core is a version chain of signed `identity/0` records (instance UUID, supersedes link, writer, fields, sponsor) with a derived read model, plus `anchor/0` records and withdrawal events ([design section 13](design.md#13-the-identity-core)). [E83](../development/epics/epic-83-identity-core/README.md) implements it.
- Identifiers are DID-shaped aliases with no network dependency. The vault owner's signer sponsors genesis and every identity change; a model may propose an anchor but never sponsor one.
- Model workers are admitted through [E84](../development/epics/epic-84-model-orchestration/README.md)'s registry only after a recorded eval baseline, signed by the sponsor.
- No git forge holds canonical identity or vault state. A signed mirror for backup, audit or [E53](../development/epics/epic-53-durable-across-years/README.md) exchange is optional and subordinate to erasure; it is never the only copy. A local Forgejo adds no value the vault does not already provide.
- The runtime track is [E82](../development/epics/epic-82-onboarding-setup/README.md) onboarding, [E83](../development/epics/epic-83-identity-core/README.md) identity core, [E84](../development/epics/epic-84-model-orchestration/README.md) orchestration and [E85](../development/epics/epic-85-continuity-validation/README.md) continuity validation. The foundation's gates are unchanged.

## Global inference preferences

2026-12-30. The owner chose one automatic inference entry point and preferences shared across connected libraries. Keep manual selection available. Prefer direct cited delivery where the vault can answer. For inference, first enforce the exact deployment's signed admission, current task evidence, capabilities, context, privacy and cost limits. Use a deterministic ordering for eligible candidates. Recheck before dispatch. A higher rank never permits more memory. Keep personal context and selection metadata separate.

The trial starts balanced, prefers local workers and responses within five seconds, and uses illustrative ceilings of USD 1 and USD 4 per million input and output tokens. Paid use starts disabled. Unknown cost is distinct from free. The host controls independent evaluation, permitted providers and the release of each source. No live provider, paid benchmark, production rollout or new store format is approved by this decision.

## Live worker evidence and switching

2026-12-31. The owner requested live task evaluation, private reconstruction of replies and switching when a provider or model is offline. The local trial uses only scripted inputs. A separately trusted evaluator checks held-out responses. The vault sponsor still controls admission. A failure, missing case or expired result gives no authority. This does not open a paid account, start a hosted job or change the evidence store.

Automatic choice may skip unavailable deployments before sending a prompt. Recheck the replacement's own signed evidence, cost, local restrictions and source permissions. A failed availability check carries no conversation data. Never silently redirect a manual selection. When delivery is uncertain, stop the turn and avoid the unavailable deployment on the next request. Pseudonymisation never overrides a local-only decision. An original can only be rebuilt from a token sent on that same call.

## Sovereign continuity and release decisions

2027-01-01. The owner approved an erasable payload design, a versioned replay contract, explicit worker permissions and behavioural criteria. These decisions authorise implementation and synthetic checks. They do not certify a deployment or close a ticket.

- **Custody.** Keep payloads in the vault's sealed, erasable content path wherever canaries and witnessed recovery prove it suitable. Signed immutable metadata binds identifiers, schema, digest, predecessor and provenance. A metadata id cannot substitute for the erasable carrier id. Publish no live version until the binding and its recoverability have been checked. Changes to established evidence, coordinate or store bytes require a separate owner decision. No live migration has been authorised.
- **Replay.** Version the interpretation of events. For the controlled trial, `controlled-session/1` binds the vault head, instance, signed identity version and sponsor, person, project and session to one read position. A changed position requires a fresh read before writing. A changed or unrecognised replay contract invalidates reuse. A withdrawn head leaves no current identity. A deliberate replacement must be signed and cannot inherit a suppressed value. Retain full replay as the reference.
- **Workers.** Direct cited recall stays local. Permit automated chat only on admitted workers with current independent evidence, policy approval and a fitting budget. Remote work requires a current host grant naming the exact task, instance, sponsor, deployment and baseline. Drafting and summarisation over controlled memory also need a separate source grant. Preferences, relationships and commitments stay local. Credentials, nominations and scores cannot grant release. A replacement needs its own authority before disclosure. Never replay a submitted prompt automatically. No remote deployment or paid evaluation is enabled by this decision.
- **Individuation.** Compare commitments, corrections and principled refusals grounded in the relevant history. Score each against the source and permissions at the read position. Measure continuity under a worker change independently of differences between histories. Tone is a separate observation. Defer compatibility branding and pilot funding to their own phases.

## Synthetic project handoff

2027-01-01. The owner approved six parallel streams for project continuity, explicit capture, bounded review, local custody, worker switching and independent comparison. [E92](../development/epics/epic-92-project-handoff/README.md) builds and checks them in Pneuma first. The later monorepo port stays separate. Existing custody, worker and evidence decisions remain in force. No hosted inference or real data is needed.

## Project handoff in a coding assistant

2027-01-01. The owner requested a review of the new gateway and concurrent work on MCP project handoff, practical comparison and live switching between independently admitted local models. The [E92 scope](../development/epics/epic-92-project-handoff/README.md) keeps these trials synthetic. A loopback forwarding gateway does not establish the destination, identity or locality of the model that answers. Remote disclosure and live project use remain outside this trial.

## First coding trial on Pneuma

2027-01-01. The owner asked to improve project latency, test stronger identifiable local workers and compare real coding work against maintained Markdown. Use a real code change in disposable copies of Pneuma with scripted handoff material. [E92 pilot](../development/epics/epic-92-project-handoff/findings/03-coding-pilot.md) keeps project release, worker admission, and the participant trial separate. No established store bytes change.

## Ongoing development pilot

2027-01-01. The owner requested automatic technical observations, recurring cross-session trials, a second qualified local worker and a task-specific comparison sensitive to price and quality. [E92](../development/epics/epic-92-project-handoff/findings/04-development-pilot.md) retains evidence grades separately from pricing. Host observations carry no authority to create decisions or publish project data.

## Repository-aware handoff

2027-01-01. The owner endorsed a read-only view of changes since a project decision. E92-T07 to T11 cover scoped Git observations, explicit artifact links, rule decisions, reviewed snapshots and independent controls. Reachable history alone cannot establish current applicability. Keep observational metadata separate from owner statements and CI evidence. No network, other checkout scans, automatic repository changes or established store changes.

## Project inspection, verification and selection

2027-01-01. The owner requested faster inspection, independent current revision receipts and cost-sensitive trials with more workers. Extend E92-T05 and T07 through T11. Keep Git observations offline, verification authority separate, model evaluation synthetic and local, and pricing experiments separate from evidence grades.

## Foundation first

2027-01-01. The owner prioritised [E93](../development/epics/epic-93-shared-retrieval/README.md) before further MVP work. Compare against the coding pilot at `57bb423`, keep the original rare and scale controls and use the foundation across interfaces. Preserve the existing approval, erasure and custody boundaries.
