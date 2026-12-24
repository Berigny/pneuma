# Finding 02 · Promotion and decay on synthetic histories

The test supplies synthetic counted items to the shipped grade functions. It compares the current count with a candidate that caps Linked and Constraint-and-adaptation at level 2 when outward quotations would contribute before any later verified quotation or personal copy or attachment. The candidate keeps every item and releases the cap when that qualifying evidence arrives. The project setting, next prompt and a later id-only citation do not release it. The existing cap for model-written records applies in each comparison. [Replay test](../../../../crates/pneuma-grade/tests/counting_replay.rs)

## Promotion

| Written record | Current grade, exact product, display score | Candidate grade, exact product, display score |
|---|---|---|
| First turn with next prompt and no quotes | Thin, 2/9, 60 | Thin, 2/9, 60 |
| First turn with three quotes and next prompt | Established, 2/3, 192 | Established, 4/9, 120 |
| Middle turn with three quotes and next prompt | Durable, 1/1, 336 | Established, 4/9, 120 |
| Same middle turn without a witness | Established, 2/3, 210 | Established, 4/9, 120 |
| Last turn with three quotes and no next prompt | Established, 2/3, 210 | Established, 4/9, 120 |
| Model-written note tied to its turn, before a later counted item | Thin, 1/1, 336 | Thin, 4/9, 120 |

The quoted middle turn has six intact checks, six links, four constraint items and two adaptation items. A first later verified quotation in a joined family adds one item to each of Linked, Constraint and Adaptation. A repeated quotation from that family adds none, an id-only citation from another family adds one link, and neither a tainted quotation nor a model-written citation adds an item. A middle turn without outgoing quotations reaches Durable (1/1, 336) after three qualifying later families under both readings. The fraction and score are from the levels before the model-written standing cap.

| Observation on eleven records | Reading | Thin | Established | Durable | In recall |
|---|---|---:|---:|---:|---:|
| At write | Current | 2 | 4 | 5 | 11 |
| At write | Candidate | 2 | 9 | 0 | 11 |
| After one period and after 30 days | Current | 1 | 3 | 7 | 10 |
| After one period and after 30 days | Candidate | 1 | 5 | 5 | 10 |

No record in this set is Collapsed or Disputed. Later acts are applied on day 2. The two records still Established under the candidate where the current counts give Durable are the quoted middle turn with no later act and the one with only a later id citation. The remaining Thin record rolls off while retaining its grade. The model-written note's later copy lifts its existing cap.

## Decay

The comparison keeps the 28-day tick interval. Thin and Disputed limits round the 4- and 8-day horizons up to whole buckets. Tests take writes at the first and last second of a bucket and read one second before and at each transition.

| UTC bucket | Thin retention | Disputed retention | Time from bucket start to fade at 2, 3 or 4 ticks |
|---|---|---|---|
| 1 day | 3 days + 1 s to 4 days | 7 days + 1 s to 8 days | 56, 84, 112 days |
| 4 days | 1 s to 4 days | 4 days + 1 s to 8 days | 56, 84, 112 days |
| 7 days | 1 s to 7 days | 7 days + 1 s to 14 days | 56, 84, 112 days |

Retain the shipped rules for this version. The cap removes early Durable in these examples and preserves Durable where later uptake supplies it. A one-day period narrows the spread in retention without moving the 28-day fade tick. These examples establish the mechanics. The frequency of affected records and the retention trade-off still need calibration in E33-T02 before an owner decision and a new rule version. [E33-T02](../../epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md)
