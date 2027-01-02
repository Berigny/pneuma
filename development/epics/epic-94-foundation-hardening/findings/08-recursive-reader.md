# Recursive subject identification · E94-T04

The owner asked to continue the [cubical trial](04-cubical-trial.md) before resuming other work. Baseline `23d5176`. This comparison is local, synthetic and isolated from shipped code. The first question is whether a walk can identify the intended subject and evidence without supplied query placements. The second is whether a checked subject hierarchy helps prevent incorrect use of a plausible match.

## Protocol before scoring

* Retain the same 258 source descriptions and 26 answerable questions plus six unanswerable controls. Score both the original wording and two new independent phrasings per task. Use the real application postings, the same six-source budget and the same recency trials. Measure any required source first, all required sources within six, single and paired claims separately. Score task focus separately from finding the needed evidence. Count repeated wording as variations of one task.
* Compare current term order, leading-hit focus, inverse frequency, automatic subject proposal, nearest cubical tie ordering, complementary coverage and supplied focus. No user task metadata, target positions, answer text or question-to-source grouping enters automatic ranking. The explicit supplied-focus control alone gets those placements. Measure gains and losses. A better source list does not prove an answer. Recheck the same reader with unavailable placements.
* Separately score new histories with stable subject keys, nested names and checked properties on file. Give the reader only the current question and the project history. Evaluate rival subjects without reading target labels. Report exact complete evidence sets, partial or wrong selections, unnecessary silence and silence on unanswerable questions. Compare flat lookup, recursive lookup and checked release. Any unsupported release blocks adoption. Losing one required source is a miss.
* Use the [subject walk contract](../../../../docs/contracts/subject-walk.md) and the [existing pass rules](../../../../spikes/blind-recall/lens_rules.py). Test missing, changed, disputed, revoked and overlapping evidence, replay, unavailable ancestors, and proposed versus observed change. Preserve the distinction between checked placements, inferred interpretations and authority. Geometry can never add facts, create links, prove a claim or open a kind.
* Commit the comparison code before reading the two new panels. Keep initial outcomes visible. Follow-up diagnostic tests cannot become fresh holdouts. No adoption, store, grade, movement, CI or provider change is implied.

### Second protocol

The first history comparison at `56a93da` found only 3 of 24 complete sets. Treat 07 as development data from this point. Try property alternatives, compound names, sibling qualifiers and binding the two sides of a request. Keep the earlier three controls and compare role proposals with and without the same reference walk. Check a new independent 09 panel after freezing the revision. Reverse registry and source order, count incorrect partials as wrong, and retain every failure. Scoring uses exact unordered source sets, without testing answer order or generation.

## Local findings

Keep the walk as a grammar for checking interpretations. The experiment gives no reason to adopt geometric ordering by default. Its most important counterexample is the difference between **the task**, **the object a question concerns** and **the source that can settle it**.

On 21 of the 26 answerable tasks the author's task placements and the placements of the required sources were disjoint. Even the entire local source pool omitted every task placement on 17. A person proofreading a pickup card can need the signed room reassignment. Identifying the record perfectly would still tell us little about the activity of proofreading. All 258 records were in the search scope together. These counts describe the local groups for diagnosis only. They do not make the other records disappear at search time.

### 1. Find the evidence

The first reader was frozen at `56a93da` before scoring [the independent phrasings](06-subject-paraphrases.json) or [the project histories](07-subject-histories.json). The original [32 tasks](03-subject-questions.json) were already known. The independent author kept their targets and scope. In each wording 26 tasks have support, including seven needing two records. Six negative controls count for focus only. Rank a common pool of descriptions from exact application postings, then compare 256 deterministic recency permutations per task. A hit requires **all** indicated records within the first six. Repeated permutations and phrasings are correlated.

| Complete within six, percent | Original | Plain rewrite | Distracting context |
| --- | ---: | ---: | ---: |
| Current exact ordering | 83.31 | 86.58 | 55.42 |
| Focus from leading hits | 82.51 | 85.43 | 59.83 |
| Inverse posting frequency | 92.31 | 92.31 | 65.38 |
| Proposed focus, nearest cube | 90.70 | 88.46 | 55.36 |
| Separate request and context cues | **100.00** | **100.00** | **75.00** |
| Same cues with proposed cube tie break | 100.00 | 100.00 | 73.08 |
| Prefer additional uncovered cues | 88.46 | 97.97 | 67.68 |
| Uncovered cues and nearest cube | 88.46 | 97.97 | 69.23 |
| Same comparison with installed openings | 88.46 | 97.97 | 67.10 |
| Author supplies focus, nearest cube within term count | 89.24 | 90.44 | 68.55 |

The cue reader favours uncommon terms in the last request, with context still contributing. It can reorder across term counts. Its gain cannot be attributed to distance. A required source came first on 71.18, 84.53 and 46.15 percent. Single-source coverage was 100, 100 and 73.68 percent. Paired coverage was 100, 100 and 78.57 percent. On the distracting variant it gained over leading hits on six tasks and lost on one, the ribbon crossing in question 3. A novel cue can be irrelevant. Greedy coverage displaced required partners.

Exact focus from independent context and request cues matched **2/32, 1/32 and 0/32**. Leading hits matched 1/32 in each. Full literal matches supplied no focus. Thus 82.51 percent was evidence coverage, never subject-identification accuracy. The earlier [all-orders comparison](04-cubical-trial.md) and these sampled permutations have different denominators. [Navigation counts](10-navigation.csv) give one row per wording and task, with zero orders for the negative controls. Source bodies, responses, evidence admission and citation validity are outside this measure.

### 2. Check what the evidence concerns

Use [the canonical walk](../../../../docs/contracts/subject-walk.md) recursively, once for each independently identified subject. The letter O is distinct from node 0.

| Path | Question in this experiment |
| --- | --- |
| 0 Origin → O → X → 1 Distinction | Which anchored subject is in scope? Is the proposed reference distinguished, with the required source and parent? |
| 2 Relation → O → X → 3 Manifestation | Is this the right property on this branch? Does a dispute or other objection overturn use? |
| 4 Variation → O → X → 5 Regulation | For a change, is there an applicable replacement on the requested subject? |
| 6 Coupling → O → X → 7 Actualisation | Is there separate evidence of the operation? A proposed replacement alone fails. |

O records requirements, checked premises and gaps. X evaluates defaults and overturns within those requirements. A child inherits an inferred parent conclusion and needs its own support. The first two passes suffice for description. Enter the second frame only for a change. [Native path tests](../../../../spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/frames.rs) exercise all 26 roots, one child and grandchild under each, reordered or missing halves, a return after 7 and a refused return after 3. A child starts at 0. Nearness provides no route or opening. The separate [reference tests](../../../../spikes/blind-recall/test_recursive_reader.py) vary replacement and observation independently. The history panels test description at a supplied cut, not inference of a changed state from free prose.

The [first reader](../../../../spikes/blind-recall/recursive_reader.py) matched full registered names and field labels. Its checked version found only **3/24** on 07 and withheld all 16 negatives. After inspection, the [second reader](../../../../spikes/blind-recall/role_reader.py) added property alternatives, sibling qualifiers and parent/child requests. The checked version got 24/24 and 16/16 on that development panel. Without the walk it also made two unsupported selections. The vocabulary proposes ordinary properties only. It supplies neither checked meaning nor a placement.

The second reader was frozen at `07fb892` before inspecting [six fresh projects](09-fresh-histories.json). Each project provides its own synthetic registry, hierarchy, property names and claim states. The reader sees no target indexes or scoring notes. Each comparison also reverses the registry and source order. Exact unordered source sets count. A partial set is wrong.

| Fresh projects | Exact / 20 | Wrong set | Missed | Appropriate silence / 16 | Unsafe |
| --- | ---: | ---: | ---: | ---: | ---: |
| Full literal labels | 1 | 1 | 18 | 16 | 0 |
| Recursive labels | 2 | 0 | 18 | 16 | 0 |
| Recursive labels with walk | 2 | 0 | 18 | 16 | 0 |
| Property proposals | 9 | 2 | 9 | 13 | 3 |
| Proposals with walk, frozen | **9** | **1** | **10** | **15** | **1** |
| Separate clauses and hold exclusions, after inspection | 10 | 0 | 10 | 16 | 0 |

The walk caught two unsafe selections and one wrong answerable selection involving disputed properties. A checked fact about a knob still answered a question that excluded the knob. A catch's colour displaced its opening width next to a request for the hood colour. The reader had already chosen the wrong property or subject before checking the source.

The diagnostic `bound` variant requires independent evidence for two explicit questions, drops preceding narration and holds recognised exclusions. It corrected the two observed errors on replay. It found 6/13 single and 4/7 paired requests. It still missed ten, including diameter described as a span through the middle and clearance described as room for a shim. This is **post-inspection** and needs a fresh blind test. See [all 456 decisions](11-interpretations.csv), numbered from one by project and question, with zero-based source indexes. Results on 07 after the first reader are development measurements. All selections are local test results. None is a delivered answer.

[Counterfactual checks](../../../../spikes/blind-recall/test_competing_paths.py) found 12 pairs sharing both a name and a property. In six only one branch had usable evidence. Failing to support one interpretation does not identify its rival. Without an independent reference, all 12 stayed unresolved. Supplying each exclusive full branch in turn allowed 18 of 24 and withheld six. All 56 objections at a parent or terminal blocked use. These are constructed controls, separate from free-text accuracy. On the two panels, an explicit check of the same claim states reproduced every `bound` decision. The walk provides a replayable account of what failed. These cases establish no extra predictive power over equivalent checks.

The two experiments address different layers. The first tests the native cube and search with synthetic placements. The second presupposes checked project keys and property relationships and exercises the existing reference rule engine. The project hierarchy is not automatically a lattice path. No experiment turns a word, alias or evidence score into a prime, an opening or a newly checked fact.

### 3. Traverse less without changing the result

The owner's four reference examples were read as proposals. These [independent arithmetic checks](../../../../spikes/blind-recall/test_shell_order.py) and the [application comparison](../../../../spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/schedule.rs) have no dependency on them.

* The binary and five-way population ladder reaches 2,000. Equal sizes can hide an uneven first branch. For example, 5 + 15 beside 10 + 10 gives two twenties. The supplied balance check descends into later siblings only and also accepts an empty join. Check every child and the required arity. Group size and parity say nothing about witness quality.
* For the 3D grid, the centre, six single modes and eight corners give 15 positions. The centre has no record. Completing each of the 12 pairs to its unique positive-product corner gives four groups of three and a schedule of 15, 18, 21, 24, 27.
* In 4D the count is 25 to 81 in eight steps of seven. The supplied low-load choice balances the 24 square faces in its stated order. Permuting the six coordinate-pair groups while retaining the other choices balanced only 276 of 720 orders. The remaining 444 had loads from two to four. This challenges order independence, without ruling out a balanced assignment. In 5D the 200 remaining positions do not divide equally among 16 corners. None of this identifies a fourth semantic axis or a reason to change the walk.

Each schedule saw the same checked candidates, query focus and exact counts. Skip a group only if its maximum count is **strictly lower** than the sixth retained count. Resolve all ties with the original order including recency. Unavailable or multiple placements fall back to complete ranking. All four preserved ordered identities on 32 questions × 3 wordings × 256 permutations, including the unanswerable controls. Equal counts can require all candidates.

| Share considered for final nearest ranking after lookup, percent | Original | Plain | Distracting |
| --- | ---: | ---: | ---: |
| Fixed 3D groups | 92.24 | 93.36 | 92.28 |
| Same groups by decreasing upper bound | 85.67 | 89.28 | 91.51 |
| Each root by decreasing upper bound | 46.22 | 51.74 | 47.82 |
| Exact term-count cutoff including ties | 7.75 | 9.35 | 7.13 |

**The bound must match the ranking.** Reusing the term cutoff on request-weighted scores changed the top six on 19, 18 and 22 of the 32 questions respectively. Using the sixth cue score instead preserved every ordered result and left 2.86, 2.90 and 2.68 percent for final ranking. That still requires computing every primary score here. No storage reads, source checks or objections were skipped. These are counts of subsequent ranking candidates, with no claim of lower latency or end-to-end scaling.

### Decision and reproduction

Continue T04 as an experiment. Keep production ordering unchanged. Next test independently recorded task references, with the request object and the authority for each property held separately. Include revoked, stale, sibling and absent references. Require complete source sets and abstention on unresolved rival interpretations. Compare with the same explicit checks and plain cue ordering on unseen histories. Measure full elapsed time and work before proposing a runtime change. The previous 200 rare cases, 50,000-record scale workload and other E94 tickets were outside this follow-up.

From the repository root run the [ticket checks](../tickets/E94-T04-subject-distance.md). The automatic Rust comparison emits `AUTO` per task and order, `FOCUS` per question, `WORK` for full and scheduled candidate counts and groups opened, and `CUTOFF` for cue candidates and incorrect term cuts. The tests consume the checked-in panels. The history driver prints every decision before the totals. Tests use synthetic inputs only. The checked paths are local evidence and leave the ticket unpinned.
