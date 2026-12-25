# E60-T09 · When does screening before the budget help?

**Keep the role screen as a comparison.** On two new synthetic histories it saved 54,815 estimated tokens in total at the normal budget and recovered five additional answers per history. At six places it saved space but recovered no additional answers. The larger improvement from screening source assignments depends heavily on how often an assignment repeats. Neither result establishes that a reader can identify the right task from a question.

## What the reader can see

The [test](../../../../spikes/assistant-eval/tests/affinity/selective.rs) uses [E60-T06](06-class-affinity.md)'s captured synthetic statements, scoped verification, dated resolution, learned links, subject walk, budget and answer check. All three readers have the requested class, role, predicate and optional named person. Neither screen sees question wording, the requested assignment, a target, a probe family or an answer value. Clearing the words and requested assignment preserves both rankings and leaves the answer check silent.

- **G** walks the local class and direct learned partners, then appends the remaining results of the broad fact lookup. Both frames use the same rule engine as in T06.
- **Role** builds one directory over current sources by role and predicate, with separate entries for named and unnamed inquiries. It runs the walk on that posting and keeps all remaining alternatives in date order, including unlinked classes. This step requires no assignment labels.
- **Unique** also counts each source assignment across that entire posting before routing. A source without an assignment cannot answer. When several current rows share an assignment, each would veto the others on every request matching the posting. The screen skips all such rows. A named person can split a group. The counts must be rebuilt with the cut. This assumes the exact single-answer policy and reliable, scoped assignments on sources.

A separate exhaustive scan orders every eligible source directly, then checks every candidate against the other alternatives. All three ordered lists had to match their respective scan before either budget. Every displayed answer still requires a supplied request assignment and a unique matching statement in the **complete** current set. A link only changes order. Roles 0–3 take both foundational passes. Roles 4–7 add the variation and coupling passes. Each retains the constraint and adaptation checks. No route establishes that a change occurred.

## Results on fresh histories

Seeds 9341 and 9413 were unused in T06. They use the same generator and question forms. Each has 243 statements, 236 current rows, 24 targets including eight single mentions at least a year old, and 22 controls. Totals below cover 92 requests across both histories. Both budgets allow 1,024 estimated tokens per request, including the stored prompt and reply. Tight adds a six-statement limit. A displayed statement other than the keyed target counts as irrelevant, including all statements displayed on controls.

| Budget | Reader | Hits / 48 | Change from G, gains / losses | Rare / 16 | Irrelevant / shown | Estimated tokens | Saved vs G |
|---|---|---:|---:|---:|---:|---:|---:|
| Tight | G | 15 | 0 / 0 | 1 | 415 / 430 | 4,948 | 0 |
| Tight | Role | 15 | 0 / 0 | 1 | 313 / 328 | 3,774 | 1,174 |
| Tight | Unique | 48 | 33 / 0 | 16 | 138 / 186 | 2,118 | 2,830 |
| Normal | G | 38 | 0 / 0 | 16 | 6,194 / 6,232 | 71,600 | 0 |
| Normal | Role | 48 | 10 / 0 | 16 | 1,411 / 1,459 | 16,785 | 54,815 |
| Normal | Unique | 48 | 10 / 0 | 16 | 138 / 186 | 2,118 | 69,482 |

Before packing, all readers retained all 48 targets. Foundational requests produced 4,254, 695 and 92 candidate occurrences for G, Role and Unique respectively. Requests using both frames produced 4,017, 764 and 94. At six places G and Role each found 10 of 26 foundational and 5 of 22 transformative targets. At the normal budget G found 22 and 16, respectively. Both screens found all 26 and 22 at the normal budget.

All three readers gave zero false responses on 44 controls and zero wrong answers on positive requests at either budget. No blocked or noncurrent statement reached a candidate list, display or answer. The scripts include tainted, withdrawn, erased and out-of-scope records, a replacement and an unresolved same-day conflict. In separate replays of roles 0 and 7 an unlinked competing assignment below a two-place limit still vetoed the first statement. Naming a person isolated the matching alternative. A later replacement made the older source ineligible at the new cut. An unassigned source never supplied an answer. A separate test for roles 0 and 7 ends a scripted assignment at day 30. Both rebuilt screens exclude it even over a cross-domain link, and the final check rejects its day-29 shortlist. This uses an explicit interval supplied to the screen. It does not measure vault decay.

### Which unwanted material came from links?

A promotion counts a cross-domain display absent with the same screen and links disabled. At six places, all six promotions for G and all six for Role were irrelevant. Unique promoted none. At the normal budget G promoted 74, including 68 irrelevant. Neither screen promoted anything by link alone since every surviving candidate already fit.

Screening can expose other unrelated material. Against T06's **unscreened** local walk plus axes, irrelevant / total new cross-domain displays at six places were 6 / 6 for G, 8 / 8 for Role and 94 / 110 for Unique. At the normal budget those counts were 68 / 74, 238 / 254 and 88 / 104. The reduction in total irrelevant text does not guarantee fewer newly surfaced wrong associations.

### Dependence on source assignments

The script gives the 192 added distractors one shared task. Giving each a distinct task while keeping every statement, date, question, link and key fixed dropped Unique to **17 / 48** at six places, including just **1 / 16** rare targets. It spent 3,774 tokens. At normal budget it still hit 48 / 48 and spent 15,813 tokens. The larger tight-budget result depends on repeated assignments. Missing, wrong or stale source labels and multiple legitimate answers require separate evaluation.

The previously used seed 7103 stays separate. With 51 statements, tight hits for G, Role and Unique were 17, 20 and 24 of 24. All hit 24 at normal budget. With 243 statements those counts were 8, 8 and 24 tight, and 19, 24 and 24 normal.

## Cost and reproduction

Local Windows test profile, one sample per history. Build and lookup times in milliseconds cover the directory build and the total for 46 queries respectively. G lookup includes union with precomputed axis results. The axis queries cost another 11.93 and 13.00 ms on the two seeds. The screens build separate named and unnamed postings once, then rebuild the class router on surviving offsets, order the fallback and combine results on every lookup. Scan generates all three independent reference lists together.

| Seed | G build / lookup | Role build / lookup | Unique build / lookup | Scan |
|---|---:|---:|---:|---:|
| 9341 | 0.262 / 4.300 | 0.802 / 3.429 | 1.249 / 1.328 | 11.492 |
| 9413 | 0.182 / 3.202 | 0.559 / 2.288 | 0.960 / 0.832 | 8.109 |

The shared capture took 15.12 and 17.67 seconds and the verified snapshot including axis construction took 1.39 and 1.68 seconds. The lookup samples exclude those stages, rule compilation, learning links, interpreting questions, packing, rendering and the full answer check. The test ran alongside other work. These timings support no service latency or scale claim.

```sh
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity selective:: -- --nocapture
```

Reopen for a scan disagreement, source or assignment change without rebuilding, any paired loss, a blocked source, a false response or a changed answer policy. Before considering product use, repeat with independently identified tasks, varied distractor assignments and the longer histories. This experiment changes no product retrieval or stored data.
