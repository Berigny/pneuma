# Independent review of the walk and foundations audit

**Recommendation** Keep the current movement rules and exact evidence boundary. First address the reproducible Windows folder failure, instrument the actual cold read and make the walk controls repeatable. Then test narrower refusal after erasure in shadow replay. Treat geometry as a candidate ordering experiment. None of these findings warrants changing a stored byte, weakening a refusal or replacing the 336 display.

The owner requested a check against the implementation before adopting the [incoming audit at 190844e](https://github.com/Berigny/pneuma/blob/190844e6466901e98d7e59fd1794ca844fc2b561/docs/walk-and-foundations-audit.md). The two technical reports occupy lines 63 and 67. Compare the Rust foundation on that revision with the local E93 application at `0cfb1c4`. The application figures and nine-crate test run below belong to the latter. Its earlier local changes include exact index and verified read APIs. The walk checker, grade functions, path code and similarity adapter examined here agree with main. Follow [design](../../../../docs/design.md), [decisions](../../../../docs/decisions.md) and the full process for trust changes. All new measurements use synthetic data. This review introduces no release gate.

## What changes the plan

| Priority | Evidence | Action and handoff |
| --- | --- | --- |
| First | The Windows folder adapter fails before ranking. Two directory opens explain the observed failures. | [T07](../tickets/E94-T07-folder-durability.md) owns the adapter only. Land a reviewed platform change before using that path. |
| First | The audit's 49.911 ms measures warm generated recall. The local bridge spends much longer opening and serving its first query. | [T02](../tickets/E94-T02-replay-cost.md) owns timing and replay checks, coordinated with E93-T04/T07. Profile before introducing a new cache. |
| First | Three incomplete final states and equal products are real. Two proposed corrections would change correct behaviour or counts. | [T01](../tickets/E94-T01-walk-invariants.md) owns the movement tests and independent vectors. Make no R6 change. |
| After replay controls | A grade delta cannot establish independence from erased evidence. | [T03](../tickets/E94-T03-erasure-scope.md) owns a shadow comparison with E87 custody controls. Production keeps the conservative refusal. |
| After the walk controls | The category geometry captures shared modes. It misses real routes. The sorted score hides labelled weaknesses. | [T04](../tickets/E94-T04-subject-distance.md) tests ordering against E93-T02/T03. [T05](../tickets/E94-T05-grade-explanation.md) compares explanations with E93-T05. |
| Conditional | No evidence yet that exhaustive similarity dominates application latency. | [T06](../tickets/E94-T06-candidate-bounds.md) measures attribution after T01 and T02. A negative result ends the experiment. T07 owns disk behaviour. |
| Review | Local evidence cannot close a ticket. | [T99](../tickets/E94-T99-finalise.md) independently checks the seven records, negative controls and named CI cases. E93-T99 and E09-T03 keep their own authority. |

### What transfers from the Lean work

I inspected four files in the local reference at `9924a353b78b2920c20fdf585ae0e302d6206451`. Their text agreed with that commit after line-ending normalisation. The checkout has staged deletions. The comparison used Git objects as a second source and left its index untouched. Paths below are relative to `AbcConjecture/Foundations`.

| Source and actual object | Transfer to Pneuma | Limit |
| --- | --- | --- |
| `HadamardValuedLattices/HarderNarasimhanFiltration.lean`, degree inequalities and equality at filtration steps | Compare layers of support and identify the weakest labelled factor. | No theorem there selects a score for Pneuma or proves a routing policy. |
| `HarderNarasimhan/IntegerSteps/IntegerFiltrations.lean`, constancy between integer steps | Enumerate finite levels and check every transition, including a change that stays within one grade. | Equal levels can conceal different evidence or authorisation. |
| `HarderNarasimhan/SubbundleGradedFiber/RelativePosition.lean`, relative position of filtered objects | Report before and after counts for the same claim identities, keeping changed source sets visible. | A histogram cannot prove which claims depend on a deleted source. |
| `Tiling/GaussianLevels/Telescoping.lean`, weighted stair functions and integrals | Compare work over multiple replay distances. | This does not prescribe a snapshot schedule, prove space savings or bound restart latency. |

The audit also cites `GaussianModel/AbcAndZeta` material outside the nominated directory. Treat its analogy about bounded perturbations as a prompt for adversarial tests. A formal proof about one mathematical object does not transfer to a different implementation without a defined correspondence. No Lean build, external proof validation or claim about the underlying conjecture is made here. No external code, runtime dependency or new CI tool is required.

## Walk rules and identity

The [Rust checker](../../../../crates/pneuma-walks/src/check.rs) and [Python reference](../../../../tools/make_codes_walks_vectors.py) already test the missing half at the current position. For `b0.p2` with constraint earned and adaptation absent the verdict is lawful. Appending `b0.p0` then stops for adaptation. A derived record has a different endpoint. Applying its stopped predicate to arbitrary prefixes would be a regression.

The [new Rust checks](../../../../crates/pneuma-walks/tests/foundation_audit.rs) use an independent transition table for one category stay with both halves earned. They check all ten candidate next positions at each of 42 reachable states including a prior-return flag. Removing that flag gives 41 states and 47 edges. All reachable exits included node 3. A move from 3 to 0 always had an earlier return from 7 to 0. This finite comparison gives no completeness claim about arbitrary cross-category histories or all future rule versions.

- The three incomplete node-7 masks are `0x99`, `0x9f` and `0xf9`. They have no internal continuation. A prefix can end lawfully there. Under `Open::none()`, core still has six open modes. A mode with no open child or blend cannot leave that way. A regression exercises the short route, a blocked inward hop and an explicitly opened blend. Answer “no lawful continuation under these openings” only after checking actual outward routes. Never conflate this with a missing half.
- Unconditional return from 7 to 0 would change [design §4](../../../../docs/design.md) even if two other invariants survived. T01 should add entry reset and first-refusal precedence controls across all masks before considering a diagnostic. No new verdict is needed.
- Through length 30 the finite enumeration found 371 lawful core prefixes, 17 ending with 3 to 0 and 59 repeated factor multisets. The shortest collision in that domain uses 21 steps. Rust verifies the two different endpoints. Equal products cannot identify an ordered trace. This does not show a collision between different normalised write paths. Records also intentionally saturate at 16 citations and stopped paths can share a code. Never use a place code as a unique record identifier.
- If general trajectories are ever persisted, bind the ordered steps including repeats, dictionary and rule versions, opening set, earned halves and source revision. Compare the canonical sequence on replay. A new persistent representation needs a separate decision. Preserve existing decimal coordinates.

### Counts, identities and geometry

The existing [depth table](../../../../docs/spikes/codes-and-walks.md) is correct. At shared depth two, the 676 direct parent pairs take one step. The 8,450 sibling pairs take two. Their sum is 9,126. Replacing the second cell with that total double counts 676 pairs. The block has 246,753 unordered distinct pairs. The public `times_29_divides` documents a nonzero argument and panics at zero. `shared_depth_by_z` handles equality first. Consider a typed nonzero helper only at a caller boundary that needs it. No observed equality failure requires a change.

In [foundation §3.2](../../../../docs/foundation.md) the compact dependency row is misleading. Use one convention with the dependent on the left. The manifests give walks depending on lattice, codes depending on walks, lattice and coordinate, and depth depending directly on lattice. Retain the existing dependency scanner. Do not introduce a dependency from state, grade or rules to similarity.

The 18,278 valid paths yield 160,617,925 cross-block pairs among 167,033,503 distinct unordered pairs, about 96.2 percent. All those pairs have zero shared prefix. This uses uniform enumeration of the full dictionary, including closed categories. It says nothing about the distribution of real questions or the fraction of tied final rankings. The two kinds of exact path number still serve different purposes. Neither gives semantic distance by direct subtraction.

The native six modes occupy three opposite pairs. Assign one signed axis per pair and sum the participating modes. The [lattice](../../../../crates/pneuma-lattice/src/routes.rs) supplies 27 different points, 54 one-step edges and **74** outward routes before opening checks. The 20 extra routes lead from core straight to pairs and trios. The proposed grid therefore cannot replace the walk graph. It also cannot manufacture a subject relationship or replace the two four-node passes. The coordinate median can name a closed or unasserted category. Keep it advisory.

T04 can compare this distance after exact scope and admissibility checks. Preserve ancestor checks, object roles, contradictions, withholding and ties. Test literal questions, paraphrases, unrelated controls and a badge versus its holder. Report the original 200 questions separately from new independent wording. The [E93 controls](../../epic-93-shared-retrieval/findings/SYNTHESIS.md) located 101 original sources in the first six. A separate fresh-declaration condition returned 77 cited answers by wording and 200 by exact key. These denominators are correlated and the experiments ask different questions. A new ordering cannot restore a missing or withdrawn source.

A dense zero-based ordinal can enumerate every valid path without the 3,528 holes between the smallest and largest current path numbers. The independent check round-trips all paths in range order. A path range already works today. Require posting counts, actual memory and measured benefit before building another index. A direct offset fetch still incurs the cost of checking and returning the matches. The proposed factor distances distinguish some changes in factor counts, yet a shared citation prefix can dominate and unrelated places can tie. Keep these out of support, identity and ranking until a task demonstrates benefit. An “also” coordinate is presently a complete derived code under [record.rs](../../../../crates/pneuma-codes/src/record.rs). Trimming factors changes encoded data. A bit-count example cannot establish a vault-size saving. Test any shortened representation only as a rebuildable derived view.

## Vault, application and durability

**Measure the boundary first.** The [Gate C recheck](../../epic-09-scale-and-gate-c/findings/10-recall-recheck.md) records 85.429 ms at `ee518f72` and 49.911 ms at `fcccde2` for the Linux 50,000-record recall p95. The latter scale job passed by 89 microseconds and its parent workflow failed. Its index snapshot load was 1.197154 s. Keep the two measurements, the original 200-event batches and the 50 ms target. A single successful job cannot establish headroom or close a ticket.

By contrast the Windows [E93 application run](../../epic-93-shared-retrieval/findings/SYNTHESIS.md) wrote 50,001 profile rows from 16,609 turns. Bridge start took 134.850 s, first search 16.422 s, warm selective p95 1.192 ms and warm common p95 56.467 ms. The first two are single observations. At [actor startup](../../../../spikes/local-http-api/src/lib.rs), a successful open is signalled before `Capturer::new` performs its initial fold. The first query can wait in the queue. Do not assign its whole duration to building the projection. The 30 second local read allowance supplies no speedup.

### T02 measurement and stop rules

1. Keep the original E93 fixture and E09 generated workload separate. Start with 8,000 and 50,000 requested rows. Log actual row and assertion counts, configuration, build, OS, storage and cache condition. Use content-free spans for process startup, key and recovery checks, ledger read and verification, snapshot decode or rebuild, sweep, fold, queue wait, projection build, lookup, source check, serialisation and first displayed citation. Mark overlap explicitly. Require a real readiness observation after the initial fold.
2. Run at least five independent process restarts per size as an initial engineering comparison. Alternate baseline and candidate on equivalent synthetic vaults. Report each cold observation and median, plus p95 over 200 warm samples per distribution. Include broad queries, no hits, corrections, withdrawals and actual HTTP handoffs. Measure peak added bytes, durable writes and bytes read. Recheck source pairs, refusal reasons, ordering and grade/use events on every run. Keep E09's existing Linux run separate.
3. [Exact index reload](../../../../crates/pneuma-recall/src/index/snapshot.rs) already reads authenticated pieces and decodes bounded batches, rebuilding a bad snapshot only on an intact log. [Vault open](../../../../crates/pneuma-vault/src/vault.rs), [capture fold](../../../../crates/pneuma-capture/src/capturer.rs) and the [application projection](../../../../spikes/local-http-api/src/foundation.rs) are different operations. Test which work dominates. Verify whether an existing projection can serve the exact same scope before proposing persistence. Preserve the complete log check and invalidation on scope, sequence, authority, rule, identity, generation and erasure changes.
4. A schedule keeping 10 rather than 914 checkpoints, or 13 rather than roughly 4,566, compares counts against a hypothetical full copy every four days. The repository does not establish that storage baseline. Measure retained bytes, key rotation, rebuild cost and worst replay distance against today's scheme and a single latest snapshot plus deltas. Test damaged pieces, wrong generation, missing suffix, stale restore and interruption at every write boundary. Discard an unverifiable projection. A bad ledger must still refuse. Any change to established bytes or retention needs a separate decision.

### T03 erasure

[Session reconstruction](../../../../spikes/local-http-api/src/session_read.rs) deliberately refuses an uncheckable conversation. Removing a correction must never make the superseded value current again. Two claims can have the same grade before and after an erasure even when their sources, identity, scope or governing instruction changed. Counting level changes cannot prove independence.

Start with an independent synthetic oracle that knows the complete history and the expected surviving answers. Trace citations, supersession, negative constraints, authority and identity, shared turn bodies, instruction scope, disputed claims and rule dependencies as of the same read. An intervening withdrawal can affect a claim without a positive citation. If the removed content is required to reconstruct an edge, record unknown and refuse the affected scope. Never retain the removed value to build the oracle in production. Exercise restart, stale backups, invalidated receipts, model switch and replay after re-erasure. Require zero revived assertions, zero leaked values or dependent excerpts and no unauthorised release. Measure the unrelated answers recovered and incorrect abstentions separately. Keep the existing refusal for all live routes during this experiment.

### T07 Windows reproduction

[Similarity disk operations](../../../../crates/pneuma-similar/src/adapter/disk.rs) open directories using ordinary file opens after writing a generation and after swapping the serving pointer. In a new temporary directory a regular file flush succeeded and a plain directory open failed with OS error 5. The [store's directory approach](../../../../crates/pneuma-store/src/files.rs) succeeded with write access and the Windows directory flag. In a disposable workspace copy the unchanged `folders` suite passed 2 of 12. Replacing only those two opens with an adapter-local helper using that pattern passed 12 of 12. No production change has been applied. This result concerns the optional similarity adapter. It does not establish a vault failure.

Reproduce with `cargo test --locked --offline --release -p pneuma-similar --test folders`. For the candidate use read access everywhere, plus write access and `FILE_FLAG_BACKUP_SEMANTICS` on Windows, then retain the fallible flush. Keep dependency rules intact. Independently check whether the new generation's own directory and each erase rename also need a barrier before acknowledgement. Inject permission denial, interruption before and after each rename, an open reader, erase before swap and stale generation replay. Validate Windows, macOS and Linux. No silent skip of a failed barrier.

## Grades and candidate selection

**Retain 336.** The [current labelled display](../../../../crates/pneuma-grade/src/display.rs) gives 112, 96 and 84 at levels (1,3,3), (3,1,3) and (3,3,1). Each exceeds 80 at (2,2,2). The grade follows the weakest factor. This is a real display inversion with no evidence of a grade violation. The proposed sorted weights (9,3,1) distinguish 20 profiles on a scale ending at 39. There are only 20 attained scores. They merge permutations of the 64 labelled inputs, including those three different weaknesses, and can give a positive score to collapsed evidence. Show the grade and the named weakest factor first. Compare the alternative only as an explanation. No score may grant use credit, authority or worker eligibility. Keep task-specific evaluation stratified, count repeated rare targets separately from independent ones and compare cost only among qualified workers.

**Reject the proposed pairwise tie rule.** Give smaller IDs precedence for differences at most four units. For IDs 1, 2, 3 with scores 0, 3, 6 the rule prefers 1 over 2, 2 over 3 and 3 over 1. Even without a cycle, moving the second score from 4 to 5 changes the winner against ID 1 at zero. Excluding strict reversals between two large gaps cannot guarantee identical lists. Keep the existing total order on canonical integer inputs and compare complete ordered results across machines, including ties. Floating inference outside that boundary requires its own reproducibility evidence.

**Do not promise 93–99 percent pruning.** The [current index](../../../../crates/pneuma-similar/src/index.rs) compares every entry, filters by floor and orders by descending integer hundredths then ascending record ID. Its [count-vector score](../../../../crates/pneuma-similar/src/hundredths.rs) already uses integer arithmetic. The float conversion is a separate adapter. The E93 projection and exact recall eligibility path do not use that similarity scan for each lookup. The reported synthetic distributions cannot be projected onto them.

For nonzero, nonnegative count vectors, ceiling of scaled unit-direction distance preserves the triangle inequality. Positive multiples have distance zero. Define zero-entry handling separately and keep the existing score for final ordering. With the current total-count bound of 2²⁴ and scale 150 the maximum comparison term needs 127 bits. This bound does not cover arbitrary signed embeddings. Equal rounded distances can still hide different scores or a better ID. Prune only when a conservative upper bound excludes every possible winner, including ties at the floor and last place. Test zero, collinear, dense, uniform, clustered, adversarial and stale inputs. Compare full search, bounded selection and indexed candidates with identical ordered hits and evidence.

Follow the [existing adoption rule](../../../../docs/decisions.md) in full. First show filtering consumes at least 10 percent of recall time on the relevant path. Then compare at 50,000 to 100,000 or more **assertions**, require equal evidence, at least 10 percent less recall time or 25 percent less space, and no material regression. Recorded profile rows cannot stand in for that assertion count.

## Reproduction and review

From the repository root run the following local checks.

```text
python -I -B development/tools/foundation_audit.py
python -I -B tools/make_codes_walks_vectors.py --check
node tests/js/roundtrip.mjs
node tests/js/profile.mjs
cargo test --locked --offline --release -p pneuma-walks --test foundation_audit
cargo test --no-fail-fast --locked --offline --release -p pneuma-walks -p pneuma-grade -p pneuma-depth -p pneuma-codes -p pneuma-similar -p pneuma-vault -p pneuma-lattice -p pneuma-recall -p pneuma-state
```

On Windows the [independent finite controls](../../../tools/foundation_audit.py), five new Rust tests, targeted Clippy, eleven regenerated vector comparisons and both JavaScript references passed locally. Node was 26.14.0. The nine-crate release run had 428 passes and the ten folder failures above. The isolated candidate result does not replace the failing baseline. No CI run, mutation score, independent review or proof-tool result is claimed.

Keep any formal pilot small. Specify the transition relation independently, check non-vacuity and counterexamples, and compare Rust on all reachable states before investing in translation. Bound integer arithmetic with explicit domains, exercise refusal precedence and kill deliberate changes to visited-mask reset, passage, opening and tie rules. Only consider a new proof tool after a reproducible offline experiment identifies a gap left by exhaustive tests. A translated specification sharing the same bug is weak evidence.

The incoming document on `190844e` produces nine terminology findings with the repository leak scanner. Preserve the original in history, prepare a narrowly edited plain-language copy before publication and run the unchanged scanner on the combined tree. No new exception is proposed. The audit text on main is unchanged by this review.

## Follow-up

The local integration at `6a7b6d0` retains the original audit in history and adds a disposition to the [reviewed copy](../../../../docs/walk-and-foundations-audit.md). The combined tree passed the unchanged terminology check. See the [subsequent measurements and limits](01-integration.md) for the Windows retry, application and independent controls. The earlier results above describe their original revisions.
