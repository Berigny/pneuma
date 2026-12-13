# Categories that earn their place by use

**Status.** Accepted on 2026-12-13. Proposed the same day, following the owner's direction that a genuinely distinct new category or kind should open without waiting for the person, and accepted by the owner into [design.md](design.md): section 8 holds the rule, sections 10 to 12 the comparison, the verbatim measure and the parameters still to calibrate. This note keeps the reasons and sources. Where it and the design disagree, the design wins.

This proposal covers three bottlenecks the design does not yet name. Section 4 lists the others raised in the same review, which the design already acknowledges and plans for.

## 1. Categories open on evidence and stay on probation

**The bottleneck.** Section 8 makes opening a category "the one decision that waits for the person". If the person does not review proposals, the taxonomy stalls under the six modes and generic Text, and the lattice's depth goes unused. That sits uneasily with the rule that no output waits for approval.

**The change.** A candidate whose records pass the distinctness test as mutually exclusive opens by itself, on probation. While on probation it must earn its place by use, or it is retired. The person can still claim, rename, merge or retire any category at any time, and the person's act outranks every rule here.

### 1.1 Where candidates come from

Models and the idle pass propose, as now. The idle pass also builds a record tree under each open category: an ultrametric clustering of the category's eligible records over their term ids, using a deterministic, linear-time method that needs no seed, such as Baire-metric clustering ([Contreras and Murtagh](https://arxiv.org/abs/1106.2229)). Each branch large enough to pass eligibility is a candidate.

- A candidate is defined by the set of records in it, never by its words. No word reaches a prime.
- The tree is replayed from the log, so the same seq, rule version and term key give the same candidates.

Learned tree models over prime-based number systems were considered for this step and set aside:
- [v-PuNNs](https://arxiv.org/abs/2508.01010v2) fit a tree that is already given; their paper says its experiments "fix the hierarchy".
- [padic-ml](https://github.com/google-deepmind/padic-ml) fits hand-designed codes ([paper](https://arxiv.org/abs/2609.25501)).

Neither discovers categories, and both train with seeded float optimisers that pneuma's replay cannot reproduce. Either could later encode a tree that has stabilised. Neither may decide.

### 1.2 When a candidate opens without the person

A candidate opens on probation when all of these hold:

1. It passes step 1's eligibility, unchanged.
2. Its records pass step 2's test as mutually exclusive under stricter automatic bands, in whole counts:
   - at most 1/9 of the smaller count is shared with every sibling (9 × shared ≤ the smaller);
   - it covers at most 3/5 of its parent (5 × |C| ≤ 3 × |parent|);
   - it holds at least twice step 1's record count.
3. No standing overturn condition names an earlier candidate over the same records.
4. The period's budget for automatic openings is not spent.

The other outcomes still need the person: same as, refinement and partial overlap. So do pairs and trios that involve Motion or Measurements, since defaults never reach those modes.

A model drafts the definition, scope note and aliases. They are sealed and shreddable, as every definition is, but they are a label, not evidence: nothing counts from them. The person may edit them at any time.

### 1.3 Probation

A probationary category takes its position or slot at once, so its records gain its codes and recall can use its depth. It is recorded as a default rule, "this category stands", with the overturn conditions in section 1.4.

- Positions are never renumbered or reused. A category retired from probation leaves its slot dormant, and the budget question (design 12, item 10) decides whether a dormant slot counts.
- Its records keep their place in the parent as well. Retiring it moves them back by an event, and replay shows both states.
- Probation lasts 7 periods (28 days). If there is too little use to judge at the end, it is extended once. If there is still too little, the category is retired.

### 1.4 Leaving probation by use

A kind exists to bring the right records nearer, so that they are used more and move toward the full score. Probation asks whether it does that better than the categories already open. All counts come from logged facts, so anyone can recount them.

**Paired use.** For each recall where a probationary record and a record that shares only the parent both appear, plain code counts which of the two the captured reply verifiably used. A use is a quote or an id, from a captured, untainted reply, once per citing session. Because both records answer the same query, the comparison controls for how hard the query was. The kind passes when the probationary records' share of verified uses beats the parent-only records' share by at least 6 to 5 in whole counts (5 × used_k × returned_p ≥ 6 × used_p × returned_k), over at least 20 such recalls, and the sessions must agree.

**Agreement across sessions.** Pooled counts let one busy session carry the result, so each session also votes once. A session with at least one paired recall votes for the kind when its own counts meet the same 6:5 margin, and against it otherwise. Of n voting sessions, with k for the kind:
- at least two-thirds for it (3 × k ≥ 2 × n): the sessions agree to keep it;
- at most a third (3 × k ≤ n): they agree against it;
- in between: they do not agree, and the window counts as too little to judge.

These are the only thresholds: none, a third, two-thirds and all, compared in whole counts. A session forked, resumed or continued from another votes with it as one, as it cites as one (design 5). At least 4 sessions must vote. Each kind's agreement is counted directly over its own sessions, never composed from its parent's, because composed thresholds shrink with depth: two levels of 3/5 give 9/25.

**Movement toward the full score.** Over the window, the share of the kind's records whose lowest level rose must be no lower than that share among the parent's records outside it. The score itself stays display-only and never sets a grade or an order, so the test reads the counted items the score is made of.

**The person's acts.** Placements into the category count for it. Moves out of it count against it. A rename or merge by the person ends probation either way.

**The semantic assessment.** A pinned evaluation reads the definition, the scope note and a seeded sample of member and sibling records, and answers two questions:
- Does the definition restate a sibling's?
- Given the definition, can it pick the held-out members from among sibling records?

The app runs no model of its own for this. A client's model answers through a tool the MCP server offers, in a turn whose hook captures it. Its answers are counted in whole numbers, and its model version, prompt hash, input hashes and output are captured as a report, as any outside tool's report is (design 9). The model version is a reported fact, which is enough here because the report can only defeat. The assessment can only defeat retention: a restated sibling, or picks no better than chance, overturns "this category stands". It can never open a category or keep one. A model's judgement may propose or veto a meaning, never establish one.

**The outcome.**
- The category is kept when pooled paired use passes, the sessions agree to keep it, movement passes and no overturn condition holds.
- It is retired when pooled paired use or movement fails, when the sessions agree against it, or when the semantic assessment defeats it.
- When the sessions do not agree, the window counts as too little to judge: it is extended once, then retired.
- Either outcome is an event naming the counts, the rule version and the model version.

A kept category's rule keeps its overturn conditions. If paired use later falls below parity over a later window, the idle pass raises it again, as step 4 already does.

### 1.5 Saturation

A category is saturated when the records it gains stop adding anything. The mark is counted for each category and period from logged facts, like every count here. It sets no grade, order or score. It steers the idle pass and probation, and each change of mark is an event naming the counts and the rule version.

**Where the rules come from.** They carry over the growth rules of the earlier prime kernel (`dss27_scaling_rules.go`, rules S3, S5, S7 and S8). They include the fixes found when its review made those rules checkable:
- thresholds are whole-count comparisons, not floats;
- a quorum is counted on each level's own members, never composed from the level below (RULE-99-07 of that review);
- only independent voters count, as in CER's approval view (`docs/approvals.md`), where one key under two names counts for neither.

The design's slots already have the kernel's shape: 26 per parent, the 27-position unit less its centre, and paths at most three deep.

**What adds something.** A record gained in the window adds something when, by the window's end:
- a captured reply verifiably used it; or
- its lowest level rose; or
- it began a branch of the category's record tree (section 1.1) that no earlier record held.

**The mark.** Of g records gained over the last window, a of them add nothing, where g must reach a floor:
- saturated when at least two-thirds add nothing (3 × a ≥ 2 × g);
- open when at most a third add nothing (3 × a ≤ g);
- in between, the mark stays as it was, so it does not flap at a boundary.

**Full parents.** A parent is full when all six kind slots are open or dormant. The design's caps already refuse a seventh kind and a fourth level. The mark records it, so the idle pass raises no candidates there.

**What saturation changes.**
- **Growth adds a whole kind below, not a larger category (S3).** Under a saturated category, the idle pass raises the record tree's branches as candidate kinds first, within its budgets. If no branch passes eligibility, the category is exhausted rather than too broad. The pass then raises nothing there until the mark clears.
- **Growth never makes a path longer (S8).** At the third level, or under a full parent, growth goes to sibling categories elsewhere, never deeper.
- **Volume never compensates (S5).** A saturated category's record count counts toward nothing: not toward keeping it, not toward its parent's paired use, and not toward a budget. A probationary category saturated at the end of its window is never "too little to judge". It is judged on paired use and agreement as they stand.
- **Opening changes no level, and the full score keeps its meaning (the kernel's checksum, invariant under growth).** Opening or retiring a category moves no record's level or score by itself, since no level item counts a placement (design 5). Only the uses and links that follow do. So placement alone cannot pass the movement test, and a record at the full score means the same however far the taxonomy has grown.

### 1.6 Open parameters

These are starting values, calibrated on real overlaps with E30-T04's band calibration. The two-thirds and one-third thresholds are fixed, not calibrated:
- the 1/9, 3/5 and twice-count bands;
- the 6:5 use margin;
- the 20-recall and 4-session floor;
- the 7-period window;
- the saturation window and its floor on records gained;
- the period's budget for automatic openings.

## 2. Measure how much reuse is verbatim

**The bottleneck.** Verified use counts only exact spans of 12 or more words, or an explicit id. Design 12, item 8 calibrates the 12 words against false uses. Nothing yet measures the opposite risk: if replies mostly reuse ideas in new words, the exact half stays sparse while useful recall sits uncounted in `inferred[]`.

**The change.** The first real chats arrive with E33-T02's replay, collected under the longest candidate setting. From those chats, the person labels at least 200 pairs of a reply and a record it was returned, each as:
- reused verbatim;
- cited by id;
- paraphrased;
- not used.

Only the counts are committed. E21-T02's labelled pairs cannot answer this, because its harness writes spans near the limits rather than real reuse.

If paraphrase is more than half of the reuse, a plain-code reuse check becomes a design question before phase 2 closes. One candidate is an ordered run of rare term ids shared with the returned record. Similarity stays out of it, because similarity never counts.

## 3. Show the strict guarantees are worth their weight

**The bottleneck.** Clients already ship simple memory: project instruction files, automatic memory, and Markdown or SQLite MCP servers. The design argues pneuma's guarantees but sets no test of their daily value against those defaults, and no point at which the plan would change.

**The change.** First-slice acceptance adds a comparison on scripted synthetic chats in throwaway projects. Each task runs three ways: with pneuma, with the client's built-in memory and project instructions, and with a plain Markdown memory server. The comparison records:
- whether the right earlier decision was recalled;
- whether a stale or superseded one was avoided;
- whether an erased item stayed gone;
- what each costs in tokens and steps.

The decision record states the result against a criterion written before the run. If pneuma does not beat the plain server on recall of superseded and erased items, the owner revisits the first slice's scope before phase 2.

## 4. Already acknowledged, left where they are

| Raised | Where the design already has it |
|---|---|
| Capture beyond local hooks; pastes and capture cards | Risks (cards, cloud chats); phase 2 imports (Epic 31); phase 4 relay (Epic 37) |
| A thin record rolling off seconds after a period boundary | Risks (decay windows); item 2, decay calibration (E33-T02) |
| Single writer, full flushes, checkpoint cost and the model's size | Risks (checkpoint cost, model size); question 25; gate C (Epic 09); Mac timings (Epic 20); item 3 (Epic 21) |
| The secret screen's fixed classes, backups, device control, automated prompts and uncalibrated limits | Risks; items 2, 4 and 8; Epic 39 for the off-machine anchor |

## 5. Tickets

- [E30-T05](../development/epics/epic-30-categories/tickets/E30-T05-probation.md): opening on evidence, probation, and leaving it by use and agreement across sessions (sections 1.2 to 1.4).
- [E30-T06](../development/epics/epic-30-categories/tickets/E30-T06-record-tree.md): candidates from the record tree in the idle pass, and the saturation mark that steers it (sections 1.1 and 1.5).
- [E30-T04](../development/epics/epic-30-categories/tickets/E30-T04-distinctness-calibration.md): also calibrates the automatic bands, the use margin and the saturation window (section 1.6).
- [E34-T01](../development/epics/epic-34-kinds/tickets/E34-T01-kinds-dictionaries.md): kinds open and leave probation under the same rule.
- [E33-T02](../development/epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md): also labels the verbatim share on real chats (section 2).
- [E29-T06](../development/epics/epic-29-first-slice-acceptance/tickets/E29-T06-memory-comparison.md): the comparison with built-in memory (section 3).
