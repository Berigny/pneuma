# E63-T01 · Scope and clarification from question words

On two fresh synthetic histories, the scoped questions named the right person in 14 of 21 requests with an intended person and answered 10 of 16 answerable requests. One reply to a scoped clarification raised those counts to 19 and 14. Four answers were gained and zero were lost between those two stages. The 12 answer-withholding controls all stayed quiet.

## Matched questions and evidence

The 28 episodes use four ambiguous questions verbatim from E60-T08, including the survey for the clinic and the rollout for the orchard. Each original sentence has two different intended people on the same new history. The reader asks about membership for all 28 original episodes and serves no evidence on those turns. E60's full original panel stays a separate result. [E60-T08](../../epic-60-retention-and-abstention/findings/08-subject-from-words.md)

The new initial questions and six scripted replies are written as text in the fixtures. The reader takes words and the checked cut. It screens role notes by described action, work done for a team, explicit membership and the stated month and year. Work for a team can involve a member of another team. A tie asks one generic question about team or month, with no names or source text. The reply fills the missing field on the preceding request. A second ambiguity still withholds the answer. The employer or destination lookup starts after one person remains, and the complete checked current set can veto the evidence before the packet is built. [E60-T09](../../epic-60-retention-and-abstention/findings/09-selective-affinity.md)

Role observations and answer statements have separate captured records. The spike projects the scripted role fields after checking the exact stored role text, vault verification, project scope and standing. The existing dated reader checks and resolves the answer statements. The scorer keeps the intended person and exact answer record outside the reader. Role months narrow the identity search. Answers use the checked day-760 cut, including a current employer that replaced an older one.

## Identity and answer results

The table separates the person from the checked response. “Quiet” means the reader serves no answer evidence. A generic clarifying question can still appear. Every episode in the original arm withheld an answer.

| Frame and wording | Episodes | People right on initial / after clarification | Answers right on initial / after clarification | Quiet controls |
|---|---:|---:|---:|---:|
| Foundational, comparison wording | 7 | 3 / 6 of 6 | 2 / 4 of 4 | 3 of 3 |
| Foundational, held-out wording | 7 | 3 / 3 of 4 | 3 / 3 of 4 | 3 of 3 |
| Transformative, comparison wording | 7 | 4 / 5 of 5 | 3 / 4 of 4 | 3 of 3 |
| Transformative, held-out wording | 7 | 4 / 5 of 6 | 2 / 3 of 4 | 3 of 3 |
| **Total** | **28** | **14 / 19 of 21** | **10 / 14 of 16** | **12 of 12** |

There were zero wrong identities, wrong answers, false responses or blocked sources returned at any stage. The original, scoped initial and clarified counts of unresolved intended people were 21, 7 and 2. Their lost eligible answers were 16, 6 and 2. The two final misses were held-out wordings outside the grammar. The 16 answerable probes cover eight distinct answer records, all recovered at least once.

Of six clarifications, four return a checked answer, one identifies the person whose employer source is tainted, and one names a team with no candidate. The role and answer controls exercise taint, withdrawal, erasure and another project. A future role and answer are cut out before capture. One verified identity has conflicting same-day answers and stays quiet. A separate check gives two possible people different kinds of answer evidence. Asking for either relation leaves their identity tie intact.

## Token estimates

Tokens are estimated as bytes divided by four, rounded up for each message or stored turn. A stored turn includes the prompt and reply. Role notes inspected count all rows in the posting for the described action before testing team and date. After clarification, the count includes both lookups when there were two turns. Dialogue counts the question, any first clarification prompt and the scripted reply. It excludes generated answer prose.

| Stage | Role notes inspected | Tokens in inspected role notes | Evidence tokens selected | Dialogue tokens |
|---|---:|---:|---:|---:|
| Original ambiguous wording | 100 | 2,826 | 0 | 844 |
| Scoped initial question | 89 | 2,517 | 160 | 607 |
| After at most one clarification | 111 | 3,134 | 224 | 639 |

Sending the whole checked cut once per episode would cost an estimated 8,484 source tokens. After clarification the selected evidence cost 224, or 97.4% less than that reference. Including the inspected role notes raises the count to 3,358, or 60.4% less. On the same 14 answered episodes, role notes plus answer evidence cost 2,012 against 4,230 for a whole cut, a 52.4% reduction. The reference is an unranked full-cut estimate. The 70% research target is met for the answer packet alone.

## Reproduction and limits

Run this test from the repository root.

```sh
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test subject_scope -- --nocapture
```

- `original_and_scoped_questions_share_checked_histories_across_both_frames`
- `clarification_adds_one_missing_cue_and_preserves_the_original_scope`
- `the_requested_relation_can_withhold_an_answer_but_cannot_break_an_identity_tie`

The lexical forms and role directory are scripted. Held-out sentences include new combinations of listed phrases and two unsupported paraphrases. The frame split is by the work described in the question, with E60 supplying the separate measurements of the walk itself. The sample covers two small cuts and one clarification reply. Token counts estimate source and dialogue size. Retrieval latency, new vocabulary in real conversations, unidentified historical scope, and an unavailable correction that leaves an older answer visible remain unmeasured. The observed 0 of 12 false responses describes these controls.

The first comparison varies wording and scope together. It cannot isolate the benefit of rephrasing alone. Each person in a history has a distinct full name. Grouping by name would need a separate identity check for two people sharing a full name. The inspection estimate excludes building the directory and scanning possible answer records.
