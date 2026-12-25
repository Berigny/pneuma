# E60-T06 · Which classes deserve space in recall?

**Keep the two frames distinct and test the reliability of task context next.** In the larger scripted histories, putting class matches before a broad fact lookup found 16 of 24 targets within 1,024 estimated tokens. Earlier shared work raised that to 19. A lookup using the exact assignment already available to the answer check found all 24. We have no evidence yet that an assistant can obtain such a binding from a natural question.

The [experiment](../../../../spikes/assistant-eval/tests/affinity.rs) changes only the ordering and inspection of synthetic candidates. The stored record walk, live tools, grades, permissions and product rules are unchanged. The [decision](../../../../docs/decisions.md#class-affinities-in-the-synthetic-reader) covers a trial. E60-T04 owns the longitudinal comparison.

## What was populated

The [scripts](../../../../spikes/assistant-eval/tests/affinity/cases.rs) use twelve domains. Each theme has a starting domain and two possible partners.

| Theme | Start | Possible partners |
|---|---|---|
| Queues | Clinic | Harbour, rail |
| Quality | Museum | Bakery, laboratory |
| Timing | Theatre | Relay, broadcast |
| Storage | Orchard | Energy, reservoir |

A class is a domain and a theme together. Each of the eight roles can apply to many assignments. A role describes the job, such as who proposed a change or completed a rollout. The underlying reply states where a person worked or visited. Class membership, role and the binding to a task are separate synthetic annotations. The answer is a statement from a verified reply. Matching a class alone cannot answer a question.

For example, one question seeks the employer of the person who started a survey for the clinic. A pilot and a shared review use exactly those words, but the answer can differ. Each of the eight roles has such a pair. The test requires the seven candidate rankings to remain identical across the pair. Only the independent assignment check can tell the two requests apart. The visible words on their own are ambiguous.

### One subject across both frames

In the [subject walk](../../../../docs/contracts/subject-walk.md) the subject is what the inquiry concerns. A kind supplies positions for examining it. In a separate replay the subject is one queue pilot. The people in its workplace statements are the grammatical subjects of those individual facts. Two pilots share a display name. Each has all eight roles and an independent key made from its scope and opening turn in the script.

The same inquiry moves from the original cut on day 20 to a revised workplace for the rollout lead on day 25, visible on day 30 in the partner class. Seven other roles still find their original sources. Removing the route loses the revised result and leaves the same-named project's lead as a candidate. The reader stays silent. Changing only the project key selects the other project. Missing and out-of-scope keys supply neither answer. This isolates identity and revision from the budget comparison. It uses synthetic assignment receipts and opens no new kind in the product.

## What the walk did

The [router](../../../../spikes/assistant-eval/tests/affinity/walk.rs) runs the existing rule engine with an isolated rule set. Each passage has O for requirements, inputs, fixed conclusions and gaps, then X for applicable defaults, their outcomes and overturn conditions.

| Frame | Passage | Requirement and possible change |
|---|---|---|
| Foundational | 0 Origin to 1 Distinction | Match the role and predicate. A different named subject overturns the match. |
| Foundational | 2 Relation to 3 Manifestation | Inspect a current local alternative or expand along a proposed link. Blocking a source or revoking a route can stop that alternative. |
| Transformative | 4 Variation to 5 Regulation | A transition goal needs an available variation. An exclusion can stop the proposal. |
| Transformative | 6 Coupling to 7 Actualisation | Check the operation's context. A changed context can stop the route. Actual operation needs an independent observation. |

Roles 4 through 7 take both frames. Other requests take the first. Checked eligibility, the exact posting and the supplied request determine the eight cached input combinations. Each directory lookup is compared with exhaustive inspection. The rule tests also vary missing premises and exceptions on all four passages. In the scored histories only the subject test varies as an overturn inside the cached runs. Eligibility, role, class and current edges are filtered beforehand. A transition request supplies an available variation and matching context at a posting. No route reports that an operation happened. The experiment measures the value of these supplied distinctions and rankings. A direct filter reproduces the routing result.

## What was compared

The [source reader](../../../../spikes/assistant-eval/tests/affinity/sources.rs) captures each dated statement through hooks in a throwaway vault, closes the turn with a follow-up, applies flags and removals, and scopes the checked rows before resolving competing versions. The log and fold stay unchanged on read. The baseline projects the scripted statements, omitting helper turns. Every reader pays the same prompt and reply cost, rounded up at four bytes per estimated token. Compare a six-statement prefix and an uncapped count, both limited to 1,024 estimated tokens. These are internal candidate lists. No answer is shown to a person.

| Reader | Order before the budget |
|---|---|
| A | Recent active in-scope statements, newest first |
| B | Shipped exact recall on the wording, retaining its order on scripted statements |
| C | E59-T04 dated axes for the predicate and any named subject, newest first, all places in scope |
| D | Current local class and exact role, subject when supplied, newest first |
| E | D then the remaining C candidates |
| F | Local first, then partners from three prescribed edges, then the remaining C candidates |
| G | Local first, then partners inferred from earlier visits, then the remaining C candidates |

G forms a directed suggestion after adjacent visits in the same role and different domains in two distinct eligible sessions. It reads ordered visits within a session and day, without looking at the test questions or later observations. A reset cancels earlier and same-day support. Two later sessions are needed to restore a route. Only one hop is allowed. The input visits are scripted. No classifier has learned domain labels. The eleven inferred edges include eight deliberately coincidental collaborations. F keeps its fixed map even after a change. Its smaller number of links prevents a clean comparison of learning alone.

All seven share a final check. Require the requested assignment, role, predicate, any named subject and one unique current source. Check for rivals even outside the budget. An absent or ambiguous assignment produces silence. The full-set check may veto a candidate but cannot add one. This strong check uses supplied task identities. Named requests also have class and role context beyond the text. Unnamed requests deliberately share no words with their target reply, a stress test for ordinary recall.

## Results

Each script has 24 answerable questions and 22 silence controls. Eight targets have one mention at least 365 script days old. The dates set ingestion order and validity. The vault uses the harness clock, so these are age labels without simulated grade decay. The same 46 questions run at both budgets. The seeds vary names, partners and clutter within the same families. Each seed reuses the same question templates and does not provide an independent population sample.

### Correct answers out of 24

| Seed | Statements | Slots within 1,024 tokens | A | B | C | D | E | F | G |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|
| 7103 | 51 | 6 | 6 | 5 | 7 | 12 | 14 | 16 | 17 |
| 7103 | 51 | Full | 24 | 5 | 24 | 14 | 24 | 24 | 24 |
| 7103 | 99 | 6 | 6 | 5 | 7 | 12 | 14 | 15 | 15 |
| 7103 | 99 | Full | 18 | 5 | 24 | 14 | 24 | 24 | 24 |
| 7103 | 243 | 6 | 6 | 5 | 7 | 6 | 8 | 8 | 8 |
| 7103 | 243 | Full | 7 | 5 | 8 | 14 | 16 | 18 | 19 |
| 7207 | 99 | 6 | 6 | 5 | 7 | 12 | 14 | 16 | 16 |
| 7211 | 99 | 6 | 6 | 5 | 7 | 11 | 13 | 15 | 15 |
| 8369 | 243 | 6 | 6 | 5 | 7 | 5 | 7 | 7 | 7 |
| 8419 | 243 | 6 | 6 | 5 | 7 | 8 | 10 | 10 | 10 |
| 8369 and 8419 | 243 each | Full, each | 7 | 5 | 8 | 14 | 16 | 18 | 19 |

At 99 statements with the full budget A found 17 on 7207 and 18 on 7211. B found 5 each, D found 14 each and the other four found all 24. The 7103 sweep holds every original statement and question fixed while adding distractors.

At 243 statements with the full budget G gained 12 and lost zero against A on each seed. D alone gained nine and lost two. A, B and C found none of the eight single mentions. D through G found all eight. C already contained all 24 targets before packing. The tests require C, E, F and G to have identical candidate sets. The gains came from ordering within the budget.

### What can mislead the reader

- **Cross-domain noise.** On each fresh 243-statement history G promoted 42 cross-domain occurrences into the full budget beyond E. Only three helped. Replacing every learned partner with the other possible partner kept edge counts and yielded 16 hits, equal to E. With six slots on those histories G added no hits over E.
- **Frame confusion.** Folding 4 through 7 onto 0 through 3 for local routing reduced the six-slot result at 99 statements from 12 to 8 on 7103, 12 to 9 on 7207 and 11 to 8 on 7211. All three tied at 14 with full space. The role annotation is useful under crowding. These probes do not establish the necessity of the rule engine.
- **Task information.** A direct search using the same checked assignment available at validation found 24 of 24 at both budgets on every script. This is an upper bound given unusually strong metadata. Compare with direct lookup whenever a genuine task binding exists.
- **Silence.** All readers returned zero incorrect answers on the 22 controls per script after validation. Before the task check, A still offered candidates on all 22, G on 16. B returned one blocked candidate per script before the common active-source filter. No blocked record survived the filter or supported an answer. These results cannot establish safe silence with missing or erroneous annotations.
- **Crowding.** After the first sweep, a separate policy kept G's first four results then reserved room for the oldest local result at least a year old and the leading linked result when available. Named lookups keep their order. At six slots on fresh seeds 8369 and 8419 this found 15 of 24 each, up from 7 and 10 with no paired loss. It recovered 16 of 16 rare probes against G's 3 of 16. The targets were the oldest local entries. A counterexample with an older distractor displaced a supported answer. Do not adopt a blanket oldest-first rule.

## Costs and reproduction

Local Windows check with Rust 1.100.1 in the test profile, one serial sample. All times below are milliseconds. Lookup totals cover 46 requests. Snapshot includes source verification, dated resolution, axis construction and mapping. G build covers the directory after rule compilation. G lookup covers class routing alone. A combined query also pays for axes, union, packing and the full-set ambiguity check. The sample supports no latency guarantee.

| Statements on 7103 | Capture | Snapshot | B lookups | C lookups | Infer links | G build | G route lookups |
|---:|---:|---:|---:|---:|---:|---:|---:|
| 51 | 1,575 | 163 | 17.41 | 1.54 | 0.30 | 0.03 | 0.06 |
| 99 | 3,248 | 327 | 17.18 | 2.85 | 0.24 | 0.06 | 0.09 |
| 243 | 8,267 | 818 | 17.93 | 7.05 | 0.26 | 0.27 | 0.22 |

```sh
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity -- --nocapture --test-threads=1
```

The tests check the seven readers and four diagnostics. The report includes pre-budget coverage, packed hits, paired gains and losses, family counts, unwanted items, blocked sources and token spend. Timings are local checks. Reopen for changed source standing, unverified assignments, look-ahead, a role change, disagreement with exhaustive search or a changed count. Before proposing adoption, vary the age of the right record, remove or corrupt task metadata, test independently generated questions and measure the longer replay.
