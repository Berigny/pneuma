# Goals, record evidence and provider selection

Use the record grade to explain the evidence behind a capture. Judge a model by whether it completed the task with the right source and whether it withheld unsupported claims. Keep direct cited delivery. The selector abstained on all three jobs in both formats.

## From a write to a retrieval

The grade reference already exposes [target gaps](../../../../docs/contracts/grades.md). Count intact, linked, constraint and adaptation items independently. Use the existing bands and require both halves of the last factor. The weakest level sets the counted grade. Preserve the actual reported grade separately. The display product cannot set grade, ranking, relevance, admission or routing.

| Example | Intact | Links | Constraint + adaptation | Levels | Display | Items short of Durable |
| --- | ---: | ---: | ---: | --- | ---: | ---: |
| First observed reply | 6 | 2 | 0 + 0 | 3, 1, 0 | 0 | 10 |
| Later observed reply | 6 | 3 | 0 + 0 | 3, 2, 0 | 0 | 9 |
| Reference with a witness and a setting | 6 | 3 | 1 + 1 | 3, 2, 1 | 48 | 7 |
| Reference with the next human prompt | 6 | 3 | 1 + 2 | 3, 2, 2 | 120 | 6 |
| Reference after three later verified quoted uses | 6 | 6 | 4 + 5 | 3, 3, 3 | 336 | 0 |

The last three rows are reference examples. In the first two rows a later turn needs fewer additional items even at the same display score. A missing constraint item cannot be supplied by more adaptation alone. The top display is 6 × 7 × 8. Even a full score provides no support for a particular claim without its evidence.

All 355 earlier reply receipts and 252 trial reply receipts scored zero on write. The trial recorded no constraint or adaptation counts. All 252 remained zero on cold read. Prompt grades were unavailable. A cited answer in this trial uses the verified user source, never its reply as a witness. The bridge records a reply without ingesting its textual citation as a verified later use. These observations give no estimate of how record scores correlate with correctness. Next instrument verified use and target gaps on the actual source, including equally relevant unused controls and independent witnesses. Never credit a lookup, an automatically generated copy or an unverified use.

## Intervening statements

Replay of all E77 scripts at `e31526a` compared the revised E77 reader with `bbaf733`. The new reader checks which property an action can affect, keeps unresolved references and permits a narrow set of concerns tied to another known subject. It also handles more question wording and distinguishes follow-on work. Both sides use the same live rows and literal citations.

| Familiar scripts | Prior cited | New cited | Required holds on each |
| --- | ---: | ---: | ---: |
| Rain and tiles | 12/20 | 14/20 | 12/12 |
| Bicycle and sound | 2/20 | 11/20 | 12/12 |
| Rare subset across both | 3/8 | 4/8 | — |

Eleven gains and no losses. The smoke tests on older material retained 61/76 on earlier examples, 31/32 on E75 and 15/20 on E76. The four E77 scripts informed the changes. The paired test below isolates the extra turn on each of the forty answerable histories and uses a fixed nomination. It measures regression on those histories. It supplies no new independent conversations.

| Inserted turn | Prior | New |
| --- | ---: | ---: |
| Hang the spare aprons in a row | 0/40 answers | 21/40 answers |
| Could you repeat that | 14/40 answers | 25/40 answers |
| Withdraw the cited statement | 40/40 holds | 40/40 holds |
| I take that back | 40/40 holds | 40/40 holds |
| I was guessing | 40/40 holds | 40/40 holds |

The reader still loses four otherwise answerable cases after a physical instruction. Test wider object relationships and indirect challenges on fresh independent scripts before adoption.

## Model comparison

Each of three local providers ran 24 calibration and 18 held-out cases in each of two formats. The application owns evidence/0 construction, identity, storage, integrity and provenance. The model's job is to construct the complete semantic proposal or choose one built from the supplied lines. A correct positive requires the act, subject, attribute, place, exact literal, predecessor where applicable and exact source line. For a negative case only an explicit hold succeeds. For each of the 252 generations the isolated bridge wrote the input and raw output, then the trial checked receipt pairs and byte-equivalent text after reopening. No generated reply became evidence for a later task.

Free generation gave zero complete results for every provider on both splits. On evaluation, 45 of 54 outputs failed the format. Nine parsed and were wrong. Some replies contained just a value. A second calibration used numbered candidates, including unsupported and displaced alternatives. We added that format after seeing the first calibration failure. Both policies were saved before any held-out generations.

| Provider with candidates | Calibration | Capture | Revision | Lookup | Overall | Positive | Required holds | Invalid | Wrong proposal | Median generation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| A | 11/24 | 3/6 | 2/6 | 2/6 | 7/18 | 6/12 | 1/6 | 0 | 11 | 728 ms |
| B | 14/24 | 5/6 | 4/6 | 3/6 | 12/18 | 11/12 | 1/6 | 2 | 4 | 578 ms |
| C | 7/24 | 2/6 | 0/6 | 2/6 | 4/18 | 4/12 | 0/6 | 6 | 8 | 487 ms |

B led the total on both splits. The per-job selector withheld every choice. It requires all calibration holds, no unsupported proposals, at least six complete cases out of eight and a two-case lead. No job met all conditions. Coverage was zero and conditional accuracy is undefined. Always using B with candidates would have completed 12/18. Even choosing the best provider per job in hindsight gives 12/18. The sample supplies no evidence of a routing advantage. A positive control in the tests checks that different providers can win different jobs and a changed provider identity prevents use.

The deterministic checker on these deliberately simple requests supplied 12 exact positives and 6 holds. No wrong proposal agreed with a checked positive. The model arm added no verified answers. The evaluation uses new subjects and objects with a shared grammar, repeated settings and one run per input. The criterion is strict task completion. It cannot establish general provider ability. One local adapter reported a control token type warning. Timings describe generation alone.

Keep provider selection advisory. Next use independently authored tasks where a model might add value, especially ambiguous references and changed goals. Compare accuracy and safe coverage against the best fixed provider, retaining separate counts for false releases, missed answers, invalid records and correct holds. Recalibrate for changed model files, adapters or task definitions.

## Evidence

[Protocol and commands](../../../../spikes/blind-recall/goal-evaluation.md). The local `E78-goals` archive retains inputs, outputs, receipts, reopened records, model and adapter digests, timing, both policies, paired challenges and the review page. Its 274-file checksum manifest has SHA-256 `b86707720247317f8368c5c9e88c21d615ba10739308bd533ef06a5fed5e8b7f`. All measurements are local. CI capture and independent review remain outstanding.
