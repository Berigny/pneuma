# Parts, quantities and exact lookup · E94-T04

This owner-prioritised synthetic follow-up starts at `8150616`. Keep [the previous findings](12-task-subject-evidence.md) intact. It is limited to the existing T04 comparison, with T01 still required for ticket progress. No production change, new opening, authority, format or automatic use is proposed here.

## Protocol before scoring

* Reuse the nine earlier synthetic projects for development. Ask two independent authors for three fresh projects each, with distinct components, similar properties, ambiguous requests and incompatible measures. Each should have seven answerable questions (three pairs) and five controls. Freeze the reader before opening those files. Score exact unordered source sets, wrong selections, misses, appropriate silence and unsafe selections. Evaluate the earlier guarded control, the new binding logic and the additional compatibility checks separately. Require order invariance. Retain failures and distinguish later diagnostics.
* Use explicit parent chains and named components. Never choose a rival based solely on which property has support. Question wording can propose an interpretation. Keep the source, scope and recursive checks. Check requested properties independently from compatible units. Test exact equivalent quantities and incompatible dimensions with separate numeric fixtures. No conversion changes source text or creates evidence.
* Compare the existing posting lookup to an opt-in development-only visitor on the same read index. Profile hit collection and preparation through the top six, including exact ties, absent placements, repeated terms and different scopes. Complete hit counts, focus and ordered identities must match at every tested cut. Include sparse and common queries, preparation costs and memory limits. Keep the existing bound and ordering fixed. No persistent cache or use of a local offset as a record identity.

### Second freeze

The first reader at `cd318fc` found 25 of 42 complete sets on the two author panels and made one unsafe selection. A size adjective in a part name supported an unrelated property request. Treat both panels as development data for the next revision. Separate name cues from field cues, follow references back to a named parent and distinguish capacity from an observed count. Reassess all readers on a third independent panel after freezing the revision. Retain the full results.

## What transferred

Exact lookup showed a repeatable performance gain in a warm synthetic index. Language interpretation remains experimental. The first variant recovered four additional complete sets on two unseen panels. Its revision lost two complete sets against the previous reader in the next unseen domain and made one wrong selection. The more useful direction is to test how the object and property are bound before seeking support.

[Component histories](20-components.json) and [measurement histories](21-measurements.json) were independently authored from a common schema. The first reader was frozen before reading them. We opened [three more projects](22-independent-parts.json) from one of the authors after the second freeze at `548bcc2`. The authoring and scoring stages were separate. The same authors supplied questions and labels. These are synthetic tasks in closed registries with the activity generally named in prose.

### Object and property binding

[Source proposals](../../../../spikes/blind-recall/part_requests.py) follow registered parent and part names in separate clauses. A named ancestor can distinguish repeated parts. A pronoun can point back to a part or its parent. An absent property cannot resolve a rival. The [existing recursive checks](../../../../spikes/blind-recall/task_paths.py) still require current task scope, the right object, one unopposed property and the particular evidence link. Two requested properties require both checked sources. Reverse-order replay, blocking the source, detaching its link and erasing the selected row are separate checks.

| Source-set comparison | Exact sets | Of which pairs | Missed | Wrong set | Correct silence | Unsafe |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| First six projects, previous guarded reader | 21/42 | 8/18 | 21 | 0 | 29/30 | 1 |
| First six, parts with compatibility, blind | 25/42 | 9/18 | 17 | 0 | 29/30 | 1 |
| First six, separate name cues after inspection | 38/42 | 16/18 | 4 | 0 | 30/30 | 0 |
| Transfer, previous guarded reader | 11/21 | 5/9 | 10 | 0 | 15/15 | 0 |
| Transfer, original parts with compatibility | 8/21 | 4/9 | 12 | 1 | 15/15 | 0 |
| Transfer, separate name cues, blind | 9/21 | 4/9 | 11 | 1 | 15/15 | 0 |
| Transfer, paired parts after inspection | 10/21 | 5/9 | 11 | 0 | 15/15 | 0 |

The first error was a request for thread pitch on a wide eyecup. The adjective in the name pulled in the opening width. Separating name cues from property cues stopped this selection. The next failure involved widths of dividers in two baskets. The reader selected a divider on one side and the rim of the other basket. The later diagnostic resolves the shared plural component under both parents, withholding on missing or ambiguous links and requiring the same property. It corrected this case and one paired tray request.

On all nine new projects, the final diagnostic found 49/63 sets including 22/27 pairs and withheld 45/45 unsupported requests. All nine projects had informed the revisions. On the nine older development projects it found 51/54 and withheld 36/36. These replays are not independent validation. In particular, transfer still missed descriptions of travel, spacing and capacity expressed indirectly. Keep the current defaults. [All 990 outcomes](23-part-results.csv) include all 18 projects and five readers. Indexes for claims start at zero. Each set is unordered. There is no generated answer or test of response order.

### Quantities

The [compatibility experiment](../../../../spikes/blind-recall/request_units.py) keeps the object, property and unit family distinct. Only an admitted pair of quantities for the same subject and field can be compared. A separate arithmetic control checks a closed set of whole-number metric literals with integer factors and retains the original text. It checks, for example, that two metres and 200 cm agree on the same width. That identity cannot turn a length statement into width evidence. Unknown expressions, approximate amounts and unsupported value forms cannot establish numeric equivalence. The question recogniser is deliberately limited and cannot detect every unfamiliar unit.

The panels have no numeric payloads. Their scores measure source selection only. The parts reader and its compatibility variant produced the same outcomes on the new questions. Separate [controlled tests](../../../../spikes/blind-recall/test_part_requests.py) retained 36 compatible property and unit combinations and withheld 108 incompatible combinations plus 36 switches between properties with compatible units. These are generated checks, not independent language cases. No shipped quantity logic or quoted value changed.

### Initial lookup

The original projection counts each posting in a map keyed by the full record identity, then finds the row by that identity. The development-only [visitor](../../../../crates/pneuma-recall/src/index.rs) counts local posting handles and returns the original identities. The [comparison](../../../../spikes/local-http-api/src/foundation/subject_distance/comparison/automatic/blocks/lookup.rs) evaluates two consumers. The first uses the existing row map. The second checks each identity against the ordered row table of this immutable read. No handle crosses a read boundary. The check is an assertion in a test. A production caller would need a checked mismatch path and fresh eligibility checks.

The first visitor allocated counters even for a single hit. At 50,000 rows a single-hit median rose from 18.0 to 27.7 µs. The revised traversal streams one posting directly. For several postings with at most one total member per 64 indexed rows it groups equal handles in a small sorted vector. Otherwise it accumulates one count per projected row. The cutoff is a trial memory budget. At 50,000 rows on this 64-bit host the dense count vector needs 400,000 bytes, and the ordinal table another 400,000 bytes of references. These are element sizes, not measured process memory.

| Warm lookup through ranking, median | Original | Visitor with row map | Visitor with checked row |
| --- | ---: | ---: | ---: |
| 258 records | 108.1 µs | 55.3 µs | 29.0 µs |
| 8,256 records | 4.548 ms | 1.584 ms | 0.255 ms |
| 50,000 records | 34.915 ms | 11.853 ms | 2.463 ms |
| 50,000, repeat | 35.298 ms | 11.879 ms | 2.502 ms |

In the first revised 50,000 run the p95 through ranking fell from 43.074 to 3.086 ms. On repeat it fell from 44.553 to 3.446 ms. Empty, single and two-hit controls did not show that broad-query gain. On single hits the two median comparisons were 15.1 to 16.5 µs and 11.6 to 11.1 µs. The corpus took about 0.81–0.83 s to construct including placements and token preparation, plus 0.11–0.12 s to build the experimental blocks and 1.2–1.5 ms for the checked row table. All three rankings use the same score bound. The speed difference is in collecting hits.

The 96 query variants exercise repeated templates under distinct identities. At 50,000 each row also has a unique term. The broad questions matched 4,580,193 records across one pass, about 95% of the corpus per query. Each route sees the same recency and execution order rotates. Every compared per-record count, focus, ordered top six and ranking workload agreed. Separate controls cover the sparse threshold, absent words, Unicode, duplicate terms, refused insertion, reordered identities and different clients and scopes. [Measurements](24-lookup.csv) include the initial and two revised runs. Times in the raw file are nanoseconds unless marked otherwise. `hits_once` counts one pass over each panel before repetition. Corpus, block and binding setup costs are separate and are repeated on the comparison rows.

This is a read-index experiment. It excludes disk open, application admission, verification, generation and network calls. It neither replaces the original 50,000-record job nor establishes user-facing latency. The feature is requested only by the spike's development dependencies. The existing default reader is unchanged.

### Decision and reproduction

Keep component reasoning and unit checks experimental. Next use independently registered relationships between a part, its role and its property. Test unfamiliar wording with two similar objects, stale names and missing task references. Prefer a bounded clarification when there is no distinguishing witness. For performance, test the checked visitor through the actual application read with realistic hit densities, cold opening and changing cuts before considering adoption.

The [ticket commands](../tickets/E94-T04-subject-distance.md) cover the independent scoring driver, quantity and component tests, normal reader tests, and the opt-in Rust timing comparison. The latter prints `SETUP` and `LOOKUP` lines. The driver prints per-question outcomes. No local check provides CI evidence.
