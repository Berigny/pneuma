# Finding 05 · Scoped visits in the record walk

**Keep this as a diagnostic experiment.** On 20 synthetic hits, the index and a direct scan returned identical records for each of 324 visit queries. The index reduced repeated inspection and added a directory and postings. It found no additional evidence. No shipped read, grade, placement code or stored byte changes.

## Where each visit belongs

The [record movement rules](../../../../docs/design.md#4-movement-rules) decide how an existing record may move. The [subject walk](../../../../docs/contracts/subject-walk.md) gives the foundational names below. Its assertions, goals and conclusions are separate. A visit to Manifestation in the core gives no support to a claim about the world.

| Mark | Role in this experiment | Scope of this occurrence |
|---|---|---|
| 0 Origin | Entry to a category | Starts the first pass in that category |
| 1 Distinction | Step to a citation loop | Ends the preceding pass, starting at 0 or at the previous 2 |
| 2 Relation | Return to the centre for a verified citation | Starts a pass numbered from one in the same category |
| 3 Manifestation | Exit from the core or an ancestor | Ends the last pass in this category, before a hop to 0 in the next |
| O Constraint | First centre half | Belongs to the pass starting at this occurrence of 0 or 2 |
| X Adaptation | Second centre half | Follows O on that same pass |

A directory belongs to one read scope (client and project) at one fold head and one query time. Each visit key includes the full category, the pass and the mark. The posting points to a specific record. The same category and mark in another project, or the same mark on a different pass, cannot satisfy that key. The terminal place ends at X. No node 3 is invented there. Node numbers and O/X are never combined into a record code.

The [grade bands](../../../../docs/contracts/grades.md#13-bands) are distinct. The fold supplies the levels for intact, linked and combined constraint-and-adaptation. Each is 0 for none, 1 for one or two, 2 for three to five and 3 for six or more. The combined count is zero when either half is missing. The reader copies the record kind, the three levels and the final grade including any cap or demotion. It does not turn levels into node numbers or derive a grade from visits.

## What can enter the index

[WalkAxis](../../../../spikes/lasting-facts/src/walk_axis.rs) first runs ordinary scoped exact recall for each scripted query and retains each complete reply, including its order, abstentions and use fact. It writes no use event. It considers only verified hits, once per record. It skips any taint, withdrawal, erasure, collapsed grade, missing place or scope mismatch. A fresh fold or clock requires a new read.

The inputs to `derive_walk` come from the fold's place in force, its admitted citation count and its two evidence counts. The walk bounds citation loops at 16. `check_walk` must accept the resulting steps under the ordinary open set. A stopped prefix earns no posting. The separate movement vectors exercise stopped walks, repeated passes and a hop to a kind opened for that test alone. Their synthetic counts cannot enter the index.

## Cost of looking up a visit

Local check on Windows with Rust 1.100.1, starting at `13c31c1`. Run the [eight cases](../../../../spikes/lasting-facts/tests/walk_axis.rs) from the repository root.

```sh
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test walk_axis -- --nocapture
```

Twenty scripted hook sessions supplied 20 checked hits for one word. They had the same seven visits. Each query asked for one of 27 categories (core and 26 blocks), two passes (from 0 or the first 2) and six marks. Direct inspection stops at the first matching visit in each record. Indexed lookup searches an ordered directory and reads the matched offsets.

| Visit queries | Queries | Visit comparisons by scan | Directory comparisons | Offsets read |
|---|---:|---:|---:|---:|
| Occupied keys | 7 | 560 | 28 | 140 |
| Empty controls | 317 | 44,380 | 1,268 | 0 |
| Total | 324 | 44,940 | 1,296 | 140 |

The shared walks had 140 visits. Building the directory additionally read those 140 visits and retained seven keys and 140 offsets. This table counts operations of different kinds. It excludes the cost of recall, verification, constructing the directory, allocating results and retaining the extra memory. Many queries here asked for impossible visits. A single query at core Origin, for instance, requires 20 direct comparisons or four directory comparisons and 20 offset reads. The index has no demonstrated overall latency advantage.

## What still needs measuring

This reader can only inspect records already found. No measured improvement over the recent window, in rare retention or in silence on missing subjects follows. A longitudinal comparison should keep the same ordinary candidates and replay cuts, compare the same additional regions with and without walk information, and report paired gains and losses against the window at each age. Count unsupported disclosures, closed facts and incorrect answers on absent subjects separately. Reject a candidate if it crosses a scope, changes source standing, turns a transition into support or drops an ordinary result.

## Skipping work when every alternative is overturned

**Only after proving coverage for this query.** The second experiment unions selected visits at the same head, keeping each source once even if reached through both the core and its place. It groups the selected values by terminal category and predicate kind. A separate group retains records with no applicable value claim. No new kind is opened and no subject is assigned to a lattice category.

Before considering a skip, the reader loads the checked hook replies of the entire client and project at this head. It applies the existing [valid-time rules](../../../../spikes/lasting-facts/rules/valid-time.toml) for the day asked. This includes non-hits. A replacement or a conflict outside the original search words can change what holds. The walk keeps every ordinary result separately. It cannot change what the rules already concluded.

The group qualifies only if nonempty and **every** alternative is a default instance that the completed run explicitly overturned, with a reason that targets that rule. A missing instance, unrecognised reason, undecided conflict or possible survivor keeps the whole group for individual checks. The dated value rules are defaults. A separate test runs the [subject walk fixture](../../../../spikes/subject-walk.toml) on the rule engine. A checked stall overturns the proposed override but leaves the fixed finding of a completed rerun intact. The mixed group must be inspected.

### Work at one unchanged head

A second synthetic vault held nine scripted chats, each with its follow-up turn. Eight ordinary hits for one word served as the candidate pool. The test asked about day 2. Four predicate kinds and the unattributed group gave five groups.

| Phase | Groups visited | Groups skipped | Individual checks after resolution | Verifier calls |
|---|---:|---:|---:|---:|
| Shared preparation after ordinary recall | — | — | — | 58 |
| Exhaustive inspection | 5 | 0 | 8 | 30 |
| Selective inspection | 5 | 2 | 5 | 17 |

Preparation reads all 18 in-scope hook replies, submits 11 rule facts, resolves seven rule candidates and checks eight alternatives for coverage. Calls count each request to the verifier, including repeated requests for the same record. Each inspection after preparation re-reads checked claims or checks the source for a record with no applicable claim. The first selective inspection thus required 75 verifier calls including preparation, against 88 for the exhaustive comparison, excluding ordinary recall in both cases. Repeating the selective inspection on the prepared snapshot required 17. The reference and selective read share all resolution work. No comparison here shows that adding the walk to ordinary recall makes it faster.

Both future visits and a retracted workplace claim could be skipped. A future residence could not exclude another resident whose statement already held. Two incompatible statements about leaving on the same day stayed undecided even though only one matched the query word. Two records had no applicable value and supplied no support. The exhaustive and selective results agreed exactly.

An exclusion cannot travel to another client, project, head or question day. Prepare again for different sources, availability, time, day or visits. A separate case withdraws or erases a later replacement. Rebuilding restores the earlier value despite a conflicting statement from another project. No persistent cache is used. Reopen the comparison for any disagreement, lost alternative, promotion of uncertain evidence or stale exclusion.
