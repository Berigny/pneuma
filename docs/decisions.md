# Decisions

The owner's decisions, newest first. [design.md](design.md) is the source of truth; this log records when each decision was made.

## 2026-12-07

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them before the first vault. Question 1, the licence, still waits for the owner.

- **Record kinds and field names** (question 2, for F2.1; frozen at gate D): the 22 kinds of foundation 3.3, one `schema.ref` and lane per kind, `@1` versions, ASCII-only profile data, decimal strings for every number. The kinds' tables are in `schemas/pneuma/`, and the contract's readings in [contracts/profile.md](contracts/profile.md), "Readings".
- **Grade readings, the other six** (question 5, for F2.5; taken at F2.4, where the grades contract and its vectors rely on them, a step before the 2026-12-06 entry said; the first and sixth were taken at F1.5): "Established as that period starts" is the final grade from every event received before the period's first instant, and the tick event records the seq it read; ticks only grow, Durable ignores them, and a Durable record demoted with 3 ticks already is out at once; a day is `received_at` seconds divided by 86,400, in UTC, and "once per record per day" uses it; events use the period of their read seq, live recall the caller's clock and the verifier the period of the seq it checks; the linked count is not capped at 16; intact is 0, 4, 5 or 6. The readings are in [contracts/grades.md](contracts/grades.md), "Readings", 2 to 5, 7 and 8.
- **Default place for several modes** (question 21, for F3.1): the smallest open pair or trio covering every mode of the turn, then the lowest block; else the first mode in block order, with the rest in "also". Since block order puts the modes, then the pairs, then the trios, this is the lowest open block holding every mode. The reading is in [contracts/place.md](contracts/place.md), "Readings", 1.
- **Clearing taint** (question 17, for F3.3b): not in the foundation. A record is tainted from its session's first taint event to the session's end, and nothing clears it; if clearing is allowed later, the person's act is an overturn condition on the taint, in a new version of the evidence set. The reading is in [contracts/decide.md](contracts/decide.md), "Readings", 17.

## 2026-12-06

- **Name.** Pneuma, for the app and its repository. The profile ids begin `pneuma` and are fixed before the first vault (design section 12).
- **Repository.** A new repository, separate from earlier projects. CER is a dependency at a pinned commit and stays unmodified.
- **Accounts.** The first build has no account (design section 1). Sign-in arrives with the hosted parts: sync, sharing and remote MCP. When it does:
  - A DID is minted in the background as the person's unique identifier, keyed to the sign-in method's stable subject. The person never chooses it.
  - No wallet credentials, and no bindings of a DID that the person controls or delegates.
  - First methods: email and password with a second factor (an authenticator app or a passkey). Later: Google, then a frontier-model sign-in if its terms allow.
- **Codes-and-walks readings.** Items 6, 12 and 13 of the spike's section 7 take their recommended readings as defaults, under the approval of recommended defaults on 2026-12-05: citations cap at 16 and recall refuses "cites at least k" above 16; codes are named `place` and `also-<address>`; a query placed at the core is an unknown place. The owner may change them before the first vault.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them. Question 1, the licence, is not taken: it waits for the owner, so the workspace has no licence field yet.

- **Mutation policy** (question 22, for F0.5; its per-crate part is taken at F0.1, where `.cargo/mutants.toml` lands, and the rest at F0.5, where `.github/workflows/mutants.yml` and `tools/hand_mutants.toml` land): cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`; nightly over the workspace and `--in-diff` on PRs; a hand list for rule text.
- **Python reference depth** (question 12, for F0.2): section 2.2's table, about 2,800-4,200 lines of standard-library Python in `tools/ref/`, with published data instead of Python for AEAD and word breaks.
- **Vector layout** (question 13, for F0.2): one folder per generator under `spikes/vectors/`, the manifest `tools/vectors.toml`, and the spike's `--check` narrowed to its own top-level files and `dictionaries/`.
- **Rule-engine semantics** (question 6, for F1.1a): team outranking; ambiguity blocking with a readable `undecided`; outranking completed transitively by the engine; no negation and no recursion; no arithmetic beyond comparing a count with a parameter. The contract's readings are in [contracts/reason.md](contracts/reason.md), "Readings".
- **Rule-set versions** (question 3, for F1.5): every set starts at `/0`, as `pneuma/0` and `pneuma-reason/0` do, and the decay windows live in a parameters-only `pneuma-rules-decay/0`, whose hash keys every age event. The six draft sets are under `rules/` ([contracts/reason.md](contracts/reason.md), section 9).
- **Abstain order** (question 15, for F3.3d; F1.5's draft of `pneuma-rules-recall/0` already orders the reasons so): design 7's proposed order, out-of-scope, unknown-place, unknown-terms, none-verified, no-match, as outranking data in `pneuma-rules-recall/0`.
- **Relinking in the first slice** (question 19, for F10.2; F1.5's draft of `pneuma-rules-links/0` already relies on it, [contracts/reason.md](contracts/reason.md), reading 51): a move or place correction retires the links its old path supported and adds those its new path supports, with both records recounted in one batch; the shared-kind rule ships dormant until kinds exist. So the draft keeps a moved pair's link while a checked fact still confirms it: confirmation outranks retirement there, the other way round from foundation 3.3's draft table.
- **Quote and witness normalisation** (question 8, for F3.2; taken at F1.5's draft of `pneuma-rules-evidence/0`, since design 5 compares a witness "after the rule version's stated normalisation", [contracts/reason.md](contracts/reason.md), reading 65): for quotes, CRLF and lone CR become LF and runs of U+0020 become one, nothing else, so NFC and NFD forms do not match; for witnesses, the same, then U+0020 and LF trimmed at both ends. The evidence set states both as the parameters `compare_norm` and `witness_norm`, so phase 0's client tests change either by a new version of the set.
- **Grade readings** (question 5, for F2.5; its first and sixth readings are taken at F1.5, where the draft of `pneuma-rules-standing/0` relies on them, [contracts/reason.md](contracts/reason.md), reading 47, and the other six at F2.5): the final grade is the counted grade, then the model-written cap, then one step down if any supersession stands, a contradiction then being ignored, and otherwise a contradiction marks Thin as Disputed; the cap applies before the mark, so a capped Thin record can be marked Disputed. The draft writes that precedence once, as the standing set's `demoted` and `disputed`.

### Gate A

Foundation 7.2's gate A, recorded at the end of F1 (step F1.5): it holds. This is a check of the plan, not an owner's decision.

- Each first-slice decision of design 9's table (which place is in force, which evidence counts, whether a supersession or contradiction stands, recall eligibility and abstention, and link confirmation and relinking) is written as a rule set under `rules/`, with the decay windows as a parameters-only set. Each passes the checker; removing any one of its rules, overturn conditions, conflicts or outranking pairs changes some hand-written case; and no order of any list changes a run (`crates/pneuma-rules/tests/shipped.rs`).
- No decision needs recursion inside a run: no set has a loop, and the longest takes three stages. A chain of supersessions needs none, because a maker's standing reads its own count as of the previous seq, before any demotion.
- No status is set by plain code beside a set. Plain code writes byte and id checks, log order, counts, period arithmetic and the log's own earlier events as facts, and applies what the sets conclude. Two precedences that foundation 3.3's drafts left to plain code are rules in the drafts: a source's later claim replacing its earlier one, and a contradiction ignored while a supersession stands.
- Design 9's table needs no amendment. Two seams follow: F2.5's `Standing` takes the standing set's `demoted` and `disputed` and applies them, so its final grade does not decide that precedence again; and F3.3a to F3.3e finalise the sets against the readings in [contracts/reason.md](contracts/reason.md), section 9.

Rechecked after an independent audit of the gate, which found three sets deciding against the design and the removal test weaker than design 9 asks: it still holds.

- The place set: a refused later claim no longer replaces the earlier one, and a closed category refuses the person's claim too (readings 38, 39 and 57). The evidence set: a second paste by one capture path is no witness, and a quote counts only when its record verifies (readings 58 and 59). The links set: a model-written record's citation confirms no link (reading 60). The standing set: supersessions and contradictions are inferred facts a model can write, so the precedence of a supersession is a conflict, not an overturn condition (reading 61). Each change has its cases, written from the design's text.
- Plain code still sets no status: it writes a refused claim, a repeat paste and a model's citation as facts like any other, and the sets refuse them.
- A removal the checker refuses now runs its cases on a repair of the set, so a rule that decides nothing fails even inside an outranking chain (reading 62); each predicate's origin and flags are pinned to design 9's classes; and fourteen hand mutants cover rule text that removal cannot reach. The checker also counts a predicate a conflict joins to a model's fact as one a model can write (reading 5); no shipped set reaches that channel.
- No recursion is needed: the standing set now takes two stages, and the longest set, recall, three. Design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

Rechecked after a second audit, which found two sets deciding against the design, cases of one record where the decisions join several, and gaps in the removal repair and the checker's tests: it still holds.

- The standing set: a retraction names the one supersession or contradiction it retracts, `retracted(s, t)`, so retracting one of a note's contradictions leaves the others standing (reading 63). The place set: a retracted claim places nothing whatever its source, and stops replacing (reading 64); a model's claim of the record's default place is not placed but still replaces the model's earlier claim, and the person's claim of it places as any other. The evidence set decides as before; its `already_counted` now says plain code counts an earlier reply in the same batch too (reading 45). Each change has its cases, written from the design's text.
- Every set has cases with several records, claims, targets or uses in one batch, so a variable renamed or a key narrowed changes some case; each rule's kind is pinned, and 39 hand mutants of the sets' text are killed. A refused removal's repair now also drops a conflict on a predicate it makes given (reading 62), and a lint fixture grows the model-writable set through a conflict alone (L14-conflict-written-chain).
- Plain code still sets no status, and no set needs recursion. Design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

Rechecked after a third audit, which found a variable of the evidence set that no case pinned, a normalisation that set did not state, and gaps in what the sets and the contract said: it still holds.

- Every set decides as before. V7-second-paste-both-ways, a hook capture and two pastes of it in one batch with every match plain code writes, pins the reply `same-path` refuses, so the second recheck's claim that a variable renamed changes some case holds again, and a hand mutant renaming it is killed. The evidence set now states its compare and witness normalisations as parameters, so a change to either moves its hash (reading 65; question 8's default, taken above).
- Plain code still sets no status. It reads the "also" entries in force from the one claim, or the default, that the place in force names, and `same-as-default` compares the address alone (reading 66), though the fourth audit found that this left the person's act that sets only "also" entries to plain code, which wrote it as a claim of the address in force (the fourth recheck, below); and it writes each pair of the links set with the lower record id first, as two rewritten cases now do (reading 67).
- Each set's limits are pinned, and 42 hand mutants of the sets' text are killed. Reading 54 no longer says the limits bound all of a run's work: the fate step's comparisons grow with the square of the heads under one key, which no shipped set meets with the facts plain code writes, and F6.3's scale job is to keep that case.
- No set needs recursion, and design 9's table still needs no amendment.

Rechecked after a fourth audit, which found the person's act that sets only "also" entries left to plain code, a disjunct of the evidence set's `already_counted` that design 5 does not ask for, and edges of the checker and the removal repair that no test reached: it still holds.

- The place set now decides the "also" entries in force beside the place: `place(r, a, s, c)` names the claim whose address is in force, or the record for the default, and `also(r, c, s)` the act whose entries are. The person's act that sets only "also" entries outranks the entries of the claim the place names, the person's later act replaces it, and it is refused when closed or retracted (reading 66). Plain code no longer writes that act as a claim of the address in force, so the person's target is never filled in from a model's claim, and a model's address is never labelled the person's. Ten cases, written from design 3's text, give it; the place set now takes three stages, as recall does.
- The evidence set: `already_counted` is per citing session alone. The person's acts on a record that count once per day are care that plain code counts, and refuse no session's use (reading 45; V6-other-session).
- Four lint fixtures reach the edges of the checker's two least fixpoints, and a removal test finds an outranking pair that decides nothing (reading 62); each kills a hand mutant of the checker or the repair that every test passed before. 51 hand mutants of the sets' text are killed.
- Plain code still sets no status, and no set needs recursion. Design 9's table still needs no amendment, since design 3 makes setting "also" entries one of the person's placements, so the table's "the person's claims and retractions" and its outcome cover them, each labelled by its own source (reading 66), and no default of foundation section 12 was newly taken.

Rechecked after a fifth audit, which found a variable of the place set's new "also" rule that no case pinned, wording that would let plain code write the place and evidence sets' facts against the design, and two edges of the checker that only the reference's tests reached: it still holds.

- Every set decides as before. P3-also-claim-retracted, a claim that replaces the person's act and a later claim retracted, pins the claim `later-also-replaces` reads, so the earlier rechecks' claim that a variable renamed changes some case holds again for the "also" rules, and a hand mutant renaming it is killed. The place set now says each claim and each act names one record, so entries set on several records are one act per record (P3-also-two-records), and that `closed` names a claim of either source whose address or any "also" entry is not open (readings 57 and 66). The evidence set's `already_counted` names only a use the set admitted, or an earlier reply of the session in the batch, so a session's first use of its own earlier turn counts (reading 45). Each change has its cases, written from the design's text.
- Plain code still sets no status. It labels the address by the place's source and the "also" entries by `also`'s, and the `place` tool answers `in_force` for a model's claim whose address is in force beside the person's entries (reading 66). Reading 5 now names every conflict of the shipped sets, and the fourth recheck's reason for leaving design 9's table as it is now reads as reading 66 does.
- Two lint fixtures, L10-mixed and L14-builtin-written-pair, each kill a hand mutant of the checker that every crate test passed before. 52 hand mutants of the sets' text are killed.
- No set needs recursion, design 9's table still needs no amendment, and no default of foundation section 12 was newly taken.

### A property the plan states too broadly

Found at F1.4; a check of the plan, not an owner's decision. Foundation 5.2's property "adding an outranking pair never turns a held atom undecided" is false as written. With `x` and `y` undecided, a pair that holds `x` can give a later stage a new candidate that leaves a held atom undecided; and a pair that removes an undecided key can stop an overturn condition that read it, with the same candidates as before. [contracts/reason.md](contracts/reason.md), reading 17, narrows the property to the stages whose candidates, and the overturn conditions that match them, the pair leaves as they were; `crates/pneuma-rules/tests/props.rs` tests the narrowed property and runs both counterexamples. Foundation 5.2 keeps its wording until the plan is next amended.

## 2026-12-05

Design v3 accepted with every recommended default:

- **D1, rule engine.** A small in-process engine of default rules, fixed rules and overturn conditions, with outranking and a why and why-not trace. Rule sets are versioned data; results never depend on rule or fact order (design section 9).
- **D2, model-written records.** Written no higher than Thin. A model's supersession or contradiction stands only on the person's own acts.
- **D3, decay.** DSS's periods and windows as the first rule version, recalibrated later by replaying the log.
- **D4, pastes and capture cards.** An unmatched paste is kept as "saved, not yet in recall" until another capture path matches it.
- **D5, lattice and codes.** Codes are coordinate/0 decimal strings in every layer; shared depth is tested over all 18,278 valid paths.
- **D6, similarity and the idle pass.** The similarity model is chosen in the phase 0 spike; similarity is never evidence.
- **D7, CER.** CER stays unmodified. This vault holds real conversations, which is the app's own departure from CER's stated use.
