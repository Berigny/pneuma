# Lasting facts

The prototypes of [Epic 52](../../development/epics/epic-52-lasting-facts/README.md), outside the shipped rules. No shipped crate uses anything here. The crate is its own workspace with its own lock file and reads the workspace's crates by path. It writes no record and changes no stored byte. Every word in its tests is made up.

| File | What it is |
|---|---|
| `src/prompt_pairs.rs` | [E52-T08](../../development/epics/epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md): prompts found by their own words and returned with their replies |
| `tests/prompt_pairs.rs` | Its tests, run by CI's `vectors` job |
| `src/derived.rs` | [E52-T02](../../development/epics/epic-52-lasting-facts/tickets/E52-T02-derived-facts.md): facts that name a subject, a predicate and a value and cite the exact bytes they rest on |
| `tests/derived.rs` | Its tests, run by CI's `vectors` job |
| `src/valid_time.rs` | [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md): what held on a day, as known at a log position |
| `rules/valid-time.toml` | Its candidate rule set, outside the shipped ones and loaded only by this spike |
| `tests/valid_time.rs` | Its tests, run by CI's `vectors` job |
| `src/lasting.rs` | [E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md): a candidate policy for which facts take no fade ticks |
| `tests/lasting.rs` | Its tests, run by CI's `vectors` job |
| `src/brief.rs` | [E52-T05](../../development/epics/epic-52-lasting-facts/tickets/E52-T05-working-set.md): a working set filled to a budget in a fixed order |
| `tests/brief.rs` | Its tests, run by CI's `vectors` job |
| `src/bridge.rs` | [E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md): similarity proposing derived facts when exact recall finds nothing |
| `tests/bridge.rs` | Its tests, run by CI's `vectors` job |
| `src/axes.rs` | [E59-T04](../../development/epics/epic-59-order-and-fact-axes/tickets/E59-T04-fact-axes.md) indexes the facts held on a day by place, subject, predicate and start day |
| `tests/axes.rs`, [the seed test](../assistant-eval/tests/fact_axes.rs) | Compare three layouts to the scan, check replay and remove unsupported facts |
| `src/place_question.rs` | [E59-T05](../../development/epics/epic-59-order-and-fact-axes/tickets/E59-T05-question-to-place.md) turns whole questions into ranges for known subjects, predicates and optional dates |
| `tests/place_question.rs`, [the seed test](../assistant-eval/tests/place_question.rs) | Check scope, source eligibility, days, missed placements and preservation of every ordinary result |
| `tests/harness/mod.rs` | What the test files share: a vault in a throwaway folder, its fold and indexes, and scripted chats written through the capturer |

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test prompt_pairs
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test derived
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test valid_time
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test lasting
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test bridge
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test axes
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test fact_axes
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test place_question
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test place_question
```

## Four axes on derived facts

`axes::Snapshot::read` checks the vault's hook replies against the fold. `Snapshot::on(day)` applies E52-T03 for that day. An index built from these rows can answer a different question about when each held claim began. Drop the snapshot and rebuild when the log changes. The rows borrow the fold. Ids returned by the scan and all three layouts are offsets into this read's `Rows::all()` only.

Use `Rows::filter` as the reference for `Axes::find`, `Columns::find` and `Tree::find`. A `Query` intersects its specified axes. `At::Under` includes the place itself. Subject and predicate have no descendants. Equal endpoints select a single position. An omitted day allows an undated statement, which an explicit date interval never selects. A place is never evidence. Any reader using these results still has to keep recall's own candidates and recheck the facts it would use.

[Finding 04](../../development/epics/epic-59-order-and-fact-axes/findings/04-fact-axes.md) explains the numbering and the scope of the comparison.

## Question ranges

`place_question::InScope` pairs the ordinary exact index with the caller's read scope and vault verifier. Call `read` on that same log, fold, texts, key and day. Filtering before resolution keeps another project's statement from replacing a value here. Rebuild on a new head, scope or day.

`read.questions().ask(text)` accepts a whole question in `lasting-facts-questions/0`, paired with `lasting-facts-predicates/0`. Each subject must match the exact keyed spelling in a held fact. The reader guesses no alias, place or date. “Where do Al and Bo live now?” produces two ranges without a start-day condition. “Where did Al live on day 8?” resolves as of day 8, then includes starts up to day 8 and any undated statement that still holds. Period 2 denotes day 8. Two requested dates resolve separately. Unsupported forms and missing subjects leave recall alone.

`Placement::widen` preserves the ordinary list and appends only new checked source ids. This path accepts no bridge proposals. A caller following a proposal must still verify the underlying statement and eligibility. The ranges grant no standing and the returned candidates carry no new grade. [Finding 05](../../development/epics/epic-59-order-and-fact-axes/findings/05-question-to-place.md) gives every measured outcome, including the wrong placements.

## Prompt pairs

Shipped recall indexes replies, notes, decisions and supersessions. It never finds a fact that only the person's prompt holds. In [E47-T03's first run](../../development/epics/epic-47-assistant-eval/findings/01-first-run.md) that was 190 of 695 misses.

`PromptIndex` sits beside the shipped exact index and is built from the same log, one item at a time. It holds each of the person's prompts under the prompt's own id, with the same keyed term ids. It also reads the `prompt` field that each reply already carries, the other way round, so a prompt leads to its replies.

`pair_recall` looks a query up in both indexes and groups what it reaches by prompt. Each group gives one answer:

- **The reply that leads.** The version holding most of the query's words, then recall's own order (tier, then id). The shipped recall set still decides whether it is a hit and why a query abstains.
- **Its prompt**, attached, or the reason it is held back: `erased`, `withdrawn` or `unverified`, and, when prompts are graded, `collapsed`, `rolled-off` or `faded`.
- **Its siblings**: the reply's other versions, where recall would serve them.

A prompt with no reply to serve comes alone, with a label. An ungraded one comes after the replies, a graded one by its own tier:

| Label | When |
|---|---|
| `no-captured-reply` | No reply was captured |
| `reply-not-linked` | A reply of the same turn was captured but names no prompt, as when the prompt was delivered late |
| `reply-removed` | Every reply that names it is erased or withdrawn |
| `reply-not-served` | Graded only: a reply names it, and recall serves none for its grade or age |

The reply keeps its own grade, score and taint label. The prompt takes none of them.

### Graded prompts

`PromptIndex::new` grades no prompt, as the fold grades none. `PromptIndex::graded` grades each as a reply is graded ([decision](../../docs/decisions.md#prompts-are-graded-as-replies-are)), with `pneuma-grade`'s own levels, grades, windows and fade ticks. E52-T07 measures both.

| Count | Items a prompt can have |
|---|---|
| Intact | The six checks; provenance needs all five labels |
| Linked | Its turn id, which no other prompt shares; a reply that names it; the turn before that reply |
| Constraint | The transcript's copy, given to `PromptIndex::transcript`, equal in bytes to the prompt before the screen |
| Adaptation | The project's capture switched on; the person's next prompt |

A prompt with no transcript copy is Collapsed, so it finds nothing and is held back from its reply. In a chat's first, middle and last turn, a prompt with its copy has the same counts as its reply.

### Readings taken here

1. **Whose words.** Only a prompt whose origin is `person` is found by its words. An automated one is attached to its reply and marked, never found. A card or a paste never adds a prompt, even when its text quotes one.
2. **Removed records support nothing.** When the only version holding a word is withdrawn, erased or fails its check, no other version answers for it. A reply reached only through its prompt's words needs the prompt to pass its check too.
3. **A removed reply does not remove the prompt.** The person took back the reply, not their own words, so the prompt stands alone.
4. **Age.** An ungraded prompt goes with its reply: when recall skips every reply for its grade or age, the prompt is skipped as well. With no reply, nothing ages it. A graded prompt ages by its own grade, whether or not its reply is served.
5. **Scope.** A link holds inside one read scope. A turn that names another scope's prompt is returned with no prompt.
6. **Limit.** The limit counts answers, not versions.
7. **The transcript's copy** is compared by the vault's keyed hash of the exact bytes. Capture compares a reply's display copy after a normalisation, which a stored hash cannot do.

### What the product would need

These are for the owner's decision after [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) measures the effect.

- **A way to withdraw a prompt.** Capture refuses the person's withdrawal of a prompt with `record`. The vault accepts one written past capture, but the fold refuses it with `unknown-record` and can then read no later item. No shipped path writes one today. Recall must not serve prompts until the person can take one back. The test `a_withdrawn_prompt_finds_nothing_until_restored_and_the_fold_refuses_the_act` shows both refusals.
- **A rule for prompts that stand alone.** The recall set takes graded records only, so plain code decides these here. The product needs a version of the set that covers them, including how they age.
- **Use facts that name prompts.** `pair_recall` returns no use fact, so a later reply that quotes a served prompt credits nothing.
- **A logged witness for a prompt.** The fold takes no witness event for one, so the prototype is given each transcript copy and logs nothing. A graded index therefore cannot be rebuilt from the log alone. An ungraded one can.
- **Grade events for prompts**, under a new rule version, and acts that may name one. Until then a prompt gains nothing from the person copying, opening or attaching it.

One limit on siblings: only the version carried forward gains the next prompt. The others stay Collapsed until the person uses them, so most answers show no sibling.

The effect on recall is not measured here. That is E52-T07's work.

## Derived facts

A reply can hold a fact in the middle of other words, and recall returns the whole reply or nothing. A derived fact is the fact alone: a subject, a predicate and a value, with the places in stored records that say so. [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md) to [E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md) build on it.

A `Fact` is a proposal until `check` accepts it. It holds:

- **The list** it was made under, by version id, and **a predicate** of that list. `PREDICATES` is `lasting-facts-predicates/0`: `allergic-to`, `born-in`, `leaves`, `lives-in`, `visits` and `works-at`. A list is closed. A change to one is a new version, and a fact made under another version is refused.
- **A subject**, one word, and **a value**, both in the cited bytes.
- **What it rests on**: one `Citation` for each record. A citation names the record by its id, which is the hash of its sealed object, a part of its stored text, and three spans there: the whole statement, the subject and the value. A span is a byte range with the SHA-256 of its bytes.

`check` reads three things and writes none: the fold, for how each record stands at the log position read; the vault's own check of the record; and the record's stored text. It gives the fact back as `Accepted`, or every reason it is refused. Each reason names the citation and the span it is about.

| Code | When |
|---|---|
| `unknown-list`, `unknown-predicate` | The fact names another list, or a predicate the list does not hold |
| `bad-subject`, `bad-value` | The subject is not one word, or the value does not start and end with a letter or a digit |
| `no-source`, `repeated-source` | It rests on no record, or cites one record twice |
| `unknown-record` | The fold holds no graded record of that id at the position read |
| `erased`, `withdrawn`, `tainted` | The record is erased, the person withdrew it, or its session's taint reaches it |
| `unverified` | The vault's check of the record fails, as after a changed byte |
| `no-text` | The record has no such part, or the part is not text |
| `out-of-range`, `off-boundary` | The span is empty or runs past the text, or it cuts a character |
| `hash-differs` | The bytes there do not hash to the span's hash |
| `subject-differs`, `value-differs` | The span's bytes are not the fact's subject or value |
| `not-one-statement` | The statement's span is not exactly one whole statement |
| `outside-statement` | The subject or the value lies outside the statement |
| `not-stated` | The statement is no wording of the predicate with the subject and the value at those places |
| `restated` | Another statement of the same part names the subject with the predicate's words |

One clean citation does not make up for another: a fact with any refused citation is refused.

### How a statement is read

Each predicate lists its wordings, such as `{subject} visits {value}.`. Plain code reads a statement in one way only: as one of those wordings, from the statement's first character to its last, with the cited subject and value in the two slots. A statement ends at a full stop, a question mark or an exclamation mark that a space or the text's end follows, and at a line break.

So matching bytes are not enough. Each of these is refused, and `derive` reads no fact in any of them:

| The record says | Refused as |
|---|---|
| "Robin never visits Élan." | `not-stated`; the value cited alone is `not-one-statement` |
| "Wren said, “Robin visits Élan.”" | `not-stated`; the quoted words cited alone are `not-one-statement` |
| "Wren doubts that Robin visits Élan." | The same |
| "Robin visits Élan?" | `not-stated` |
| "Robin visits Élan. Correction: Robin visits Cove." | `restated` |
| "Robin visits Élan." cited for Wren, for `leaves` or for Cove | `subject-differs`, `not-stated`, `value-differs` |
| "Élan visits Élan." with the first Élan cited as the value | `not-stated` |

`derive` is plain code's own reading: every statement of one record that is a wording of the list, each checked as a proposal is. The same log gives the same facts.

### How a fact stands

A fact has no grade scale of its own. It takes the lowest grade among the records it rests on, so it never stands above its weakest source. A fact on a Collapsed record, such as an unmatched paste, is Collapsed, so it gives recall nothing the record would not. When a model proposes it, it is at most Thin, as a model's note is ([design section 5](../../docs/design.md#5-the-grade)). `Accepted` gives both grades, the log position read, and each source's seq, period and grade.

`Fact::text` writes a fact as text, the same bytes for the same fact, with `derived-fact/0` as its first line and every number as a decimal. `Fact::parse` reads it back, and `Fact::id` is its SHA-256. That text fits the body of a model's note, a kind the profile already has and the fold already caps at Thin. A test seals such a note under the profile as it is. The spike writes none.

### Readings taken for facts

1. **Plain code confirms the reading.** A sentence the list has no wording for supports no fact, whoever proposes it. A model's own reading of a free sentence is not admitted, even at Thin. This keeps every accepted fact checkable from its bytes, and it leaves out most of what people say. The owner may prefer to admit such a reading as inferred and labelled; that is a decision, not a fix.
2. **The subject is the cited word.** "I live in Nar Harbour." gives the subject "I". Who "I" is, and that two names are one person, is not decided here.
3. **Age refuses nothing.** A fact rests on a record that recall no longer serves for its age. Whether the fact fades is [E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md)'s.
4. **One record, one statement.** `restated` looks inside one part of one record. A later record that corrects an earlier one is two facts here, and which holds on a day is [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md)'s.
5. **A day in the sentence is not read.** "From day 2, Robin visits Élan." is no wording of this list, so it is `not-stated`. E52-T03 adds its dated wordings under a list version of its own.
6. **The list is for the spike's scripts.** Its wordings are plain English in the first and third person. [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) should score with wordings held apart from the ones a list was written against ([Epic 58, finding 03](../../development/epics/epic-58-memory-checks/findings/03-facts.md)).

### What the product would need for facts

- **A standing for prompts.** The fold grades replies, notes, decisions and supersessions, so a fact can rest on those. It holds no view of a prompt, and the person states most facts about themselves in prompts. `check` reads standing through the `Standings` trait, so a view that covers prompts can be given to it. That view needs what [prompt pairs](#what-the-product-would-need) needs first: a way to withdraw a prompt and a logged witness for one.
- **A record for a fact.** The spike holds facts in memory. The product would write a model's proposal as a note and plain code's reading as an event under a rule version, so both replay from the log.
- **The person's act on a fact.** Nothing here lifts a model's fact above Thin. In the design the person's later act on a model's record does.

## What held on a day

A derived fact says what holds. It does not say when, and two facts of one subject and predicate do not say which holds now. In [E47-T03's first run](../../development/epics/epic-47-assistant-eval/findings/01-first-run.md) the vault returned a superseded value in 5 of the 33 probes that had one in one seed's year, since nothing there says that one value replaced another. [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md) answers one question: what a subject and a predicate held on a day, as known at a log position.

Both are integers. **The day** is what a statement says of itself, in its own words. **The log position** says which records count: a claim counts when every record it rests on has a seq no higher.

### How a statement gets a day

`DATED` is `lasting-facts-dated/0`: E52-T02's predicates and their wordings, with two leads a statement may start with.

| The record says | Read as |
|---|---|
| "Robin visits Élan." | Robin visits Élan, with no day: E52-T02's fact, as it is |
| "From day 2, Robin visits Élan." | The same, from day 2 |
| "Retracted: From day 2, Robin visits Élan." | Takes back each claim that Robin visits Élan from day 2 |
| "Retracted: Robin visits Élan." | Takes back each claim that says so with no day |

A lead is read only at the start of a statement, with the rest straight after it. The day is a decimal with no leading zero that fits 64 bits. E52-T02's `derive` reads the rest, unchanged: it is given the same bytes at the same places with the lead's bytes as spaces. So every rule of that reading holds after a lead. A denial, a quotation, a question or a correction in the same reply gives no claim, and each of these is refused too:

| The record says | Why it gives no claim |
|---|---|
| "From day 02, Robin visits Élan.", "From day two, …", "From day 2,  Robin …" | The lead is not written as the list writes it |
| "Maybe From day 2, Robin visits Élan." | The lead does not start the statement |
| "From day 2, Robin visits Élan. Correction: Robin visits Cove." | Another statement of the reply names Robin with the predicate's words |
| "From day 2, Robin visits Élan. From day 7, Robin visits Cove." | The same: one reply says where Robin visits once, or supports nothing about it |

A `Claim` holds what it does, its day, where the day's digits are, and the fact with its spans. The statement's span runs from the lead's first byte. `Claim::text` writes it as text with `dated-fact/0` as its first line, and `Claim::id` is its SHA-256.

`Known::read` reads the records it is given against the log as it stands. A record that is erased, withdrawn or tainted, or fails the vault's check, gives no claim, and its stored text is not read. It is listed as left out, with the reason and none of its words.

### The rules that answer

`rules/valid-time.toml` is `pneuma-rules-valid-time-candidate/0`. It is a candidate: it is not under the repository's `rules/`, `pneuma-decide` does not compile it in, and no shipped decision runs it. It runs on `pneuma-reason/0` as shipped, with default rules, overturn conditions, one conflict and one outranking pair. It has no fixed rule.

| Part | What it says |
|---|---|
| `by-dated`, `by-undated` | A claim gives its value |
| `later-replaces` | A dated claim replaces each claim of its subject and predicate that starts on an earlier day |
| `not-yet` | A claim that starts after the day asked gives no value and replaces nothing, so the older value is kept for the past |
| `taken-back` | A claim that a retraction names gives no value and replaces nothing, on any day |
| `replaced` | A replaced claim gives no value |
| `one-value` | A subject and predicate have one value. Two values that nothing ranks are left undecided |
| `by-dated` outranks `by-undated` | A claim that names its day outranks one that names none |

`resolve` gives the set the claims known at the position asked and runs it once. Plain code writes only what the engine cannot work out, since it compares no two values: which claims start after the day asked, which of two dated claims starts later, and which claims a retraction names. It reads back, for each subject and predicate, the value held, the values left undecided, or nothing. For each claim it reads back its fate in the run and the ids that decided it. `Resolution::text` writes the answer as text with `valid-time/0` as its first line, the same bytes for the same log.

What the other prototypes ask of an answer:

| Question | Call |
|---|---|
| What is the value now? | `current(subject, predicate)`, asked for `LAST_DAY` |
| Is this fact the one that holds? | `is_current(fact)` |
| Has a later value replaced this fact? | `superseded(fact)`; `taken_back(fact)` when a retraction names it |
| Which values stand undecided? | `open_conflicts()` |

A fact here is E52-T02's `Fact`, so a fact with no day is asked about as E52-T02 derived it. `Known::add` takes a fact E52-T02's check accepted, such as a model's proposal, as a claim with no day.

### Readings taken for days

1. **A log position says what is known and never picks a value.** No fact the rules read says which claim was captured first. Two values from the same day are undecided, and so are two values with no day, even when one was said a year after the other. To change a value, a statement names its day or the old statement is taken back. This is why every order of the same events gives the same answer. The owner may prefer that the later of two statements with no day wins; that would make the answer depend on the order of capture.
2. **What is removed now is removed from the past too.** Whether a record is erased, withdrawn or tainted is read from the fold the caller gives, which must be the newest. The position asked only says which records count, by their seq. So after the person withdraws a record, an answer read as of a position before the withdrawal holds nothing of it, as [Epic 58's finding 03](../../development/epics/epic-58-memory-checks/findings/03-facts.md) expects. An answer as of a position is therefore not always what the app would have answered then. A fold stopped at the earlier position would still give the withdrawn value; the test `standing_is_read_from_the_fold_given_so_it_must_be_the_newest` shows both.
3. **A retraction names what it takes back.** It names a subject, a predicate, a value and a day, and takes back each claim that says exactly that, byte for byte, in any record. It does so whichever was captured first. Saying the same thing again does not bring the value back; the person withdrawing the retraction's record does. A tainted record's retraction takes nothing back.
4. **No day is not day 0.** A statement with no day holds on any day, until a dated claim of its subject and predicate is in force. Then the dated claim outranks it.
5. **The same value said again replaces the old claim.** After "From day 2, Robin visits Élan." and "From day 9, Robin visits Élan.", the first claim is superseded from day 9 though the value is the same. `superseded` says a later claim took over, not that the value changed.
6. **Values are compared byte for byte.** "Élan" and "élan" are two values, undecided against each other. Nothing is normalised and nothing similar is merged.
7. **A reply says a thing once.** E52-T02 refuses a statement when another statement of the reply names its subject with the predicate's words. That holds here for dated statements too, so a change or a retraction comes in a later record.
8. **Grade and age play no part.** A claim counts whatever the grade of its record, as E52-T02 accepts it. A Collapsed paste can replace a value or take one back. Each claim carries its grade, so a caller can drop claims before it asks. Whether a low grade should count is the owner's decision.
9. **Only plain code reads a lead.** A model cannot propose a dated fact or a retraction here: nothing checks one.
10. **A day is only a number.** It is the integer a statement states. Nothing ties it to a calendar, to the record's own time or to a period.
11. **The cost is not linear.** The engine has no recursion and compares no two values, so plain code writes one `later` fact for each two dated claims of one subject and predicate that start on different days. Eight such claims give 28 of these facts and 28 candidates. Everything else grows in a straight line. Past a limit of the set (100,000 facts or candidates) a run concludes nothing and there is no answer.

### What the product would need for days

- **A shipped rule set.** The candidate would move under `rules/` with a row in `pneuma-decide`, a builder that writes its facts from the log, vectors, and a run of the reference engine. The hand list in `tools/hand_mutants.toml` cannot reach it today: its runner selects a test by a workspace package, and the spike is outside the workspace. The tests here change the rule text themselves and check that each change shows in an answer.
- **A record for each claim and each answer.** The spike holds claims in memory and reads every record each time. The product would write each reading as an event under a rule version, so an answer replays from the log without reading every record again.
- **The person's own retraction.** A retraction here is a sentence in a reply. The product would take the person's act on a fact, as it takes their act on a record.
- **Real days.** A statement's day would come from a date in its words, and a statement with no day might take its record's day. Both need a decision on how a date is read.
- **A fold that cannot be stale.** The caller must give the newest fold. The product would bind an answer to the log's head.
- **A cost that stays linear**, if a subject and predicate can have many dated claims: an engine that compares two values, or plain code that names only the newest claim in force, which would move the decision out of the rules.

The effect on the Epic 47 measures is not measured here. That is [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s work.

## Facts that last

The shipped decay gives an Established record a fade tick at each age that is a multiple of seven periods and takes it out of recall at the third, 84 days after its write ([design section 5](../../docs/design.md#5-the-grade)). In [E47-T03's first run](../../development/epics/epic-47-assistant-eval/findings/01-first-run.md) 141 of 695 misses were on a faded record.

[E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md) is a candidate policy beside that decay, in `src/lasting.rs`, with its tests in `tests/lasting.rs`. `fade` takes a fact that passed `check`, a period and the fold. For each record the fact rests on it reads the same grade history, counts with `pneuma-grade`'s own `ticks` and the shipped windows, and gives two answers: the states recall skips the record for under the shipped decay, and under the policy. The fact is in while no record it rests on is skipped.

The policy changes one thing. A fact that is marked as lasting, and stands at Established or above, takes no fade tick until it is superseded, withdrawn or erased. It lifts no grade and writes nothing.

A fact is marked in two ways, and `Fade` gives each mark:

- **By the list.** `LASTING` is `lasting-facts-lasting/0`, written against `lasting-facts-predicates/0`: `allergic-to`, `born-in`, `lives-in` and `works-at`. It is closed. A change to it, or to the predicates it is written against, is a new version.
- **By the person's act.** The person copied or attached a record the fact rests on. The log already holds these acts and the fold already counts them, as its `copy` and `attach` items. The mark names the record and the seq of the logged act. No new event is stored.

| What ends it | Read from | Then |
|---|---|---|
| Superseded | `Superseding`, which the caller gives: the period a newer value arrived in, as known at the log position read. That is [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md)'s answer; the tests use a stand-in | It keeps the ticks it was spared and takes each tick that falls in a later period, so it fades at the third |
| Withdrawn, erased | The fold, read again at the position asked | The fact is out at once, as `withdrawn` or `erased` |
| Tainted | The fold | Out at once, as `tainted`: a tainted record supports nothing |

`fade` answers nothing, and says why, when it cannot read the fact:

| Code | When |
|---|---|
| `bad-list` | The lasting list has no version, is written against another version of the predicates given, or names a predicate twice or one they do not hold |
| `unknown-list` | The fact was made under a predicate list other than the one the lasting list is written against |
| `unknown-predicate` | The predicates hold none of the fact's name |
| `checked-later` | The fact was checked at a log position after the one read |
| `no-source`, `unknown-record` | The fact rests on no record, or the fold holds no graded record of that id |
| `no-age` | The period asked is before the record's write, or too far from it to count. It is never read as age 0 |

Every count is a whole number of periods or of ticks. A period is four days, as in the grade crate. The policy has no month: `PROBES` gives three, twelve and sixty months as 23, 92 and 456 periods, the ages the assistant eval's rare-fact probes use. `Fade::text` writes a result as text, the same bytes for the same log, with `lasting-fade/0` as its first line.

### A fact stated once, at 3, 12 and 60 months

Each row is one fact, said once, under the shipped windows. The tests hold each row but the last, which is E52-T02's.

| Where it was said, and who read it | Grade | Shipped decay | The policy |
|---|---|---|---|
| A chat's middle turn, read by plain code, marked by the list or the person's act | Established | Faded at each probe, with 3, 13 and 65 ticks | In at each probe, with no tick |
| The same, with no mark | Established | Faded at each | Faded at each |
| A chat's middle turn, proposed by a model | Thin | Rolled off from one period old | The same |
| A session's first or last turn | Thin | Rolled off from one period old | The same |
| A reply never displayed, or a paste nothing matches | Collapsed | Never in | The same |
| Only in the person's prompt | No fact | The fold holds no view of a prompt | The same |

### What the claim's floor leaves out

The claim spares a lasting fact "at Established or above". [E52-T02](#how-a-fact-stands) caps a model's fact at Thin, and a fact said once in a session's first or last turn rests on a Thin record. The policy does what the claim says and no more. A roll-off is not a fade tick, so a Thin fact rolls off one period after its write, marked or not. The person's act marks a fact and lifts no grade.

So the policy keeps what plain code reads in an Established record. Its target in the first run is the 141 misses on faded records. It does nothing for the 52 on records that rolled off, which the [proposal](../../development/epics/epic-52-lasting-facts/findings/01-proposal.md) also sent here, or for a fact held only in a prompt or a paste. Three things would reach them, each a decision and none made here:

- spare a lasting fact that plain code read in a Thin record from the roll-off, which is a second rule beside this one;
- let the person's act on a record lift a model's fact above Thin;
- count a first turn's links otherwise, which the proposal sends to [E44-T05](../../development/epics/epic-44-replay-and-admission/tickets/E44-T05-counting-replay.md)'s counting replay.

### Readings taken for lasting facts

1. **Which predicates last.** Four of the six: what holds of a person until something says otherwise. `leaves` and `visits` say what someone does and are left out. The list is the owner's to set.
2. **The act names a record, not a fact.** Nothing in the log names a fact. So the person's copy or attach of one record marks every fact that rests on it, and a fact on several records is marked by an act on any one. Opening a record is no mark: these are the two acts the design counts as the person's own when a model's record is to stand. A paste or import that matches the record is a copy, as the fold counts it.
3. **Marked at the position read.** A fact lasting at the log position read has no fade tick, whenever its mark came. So the person's act on a faded record brings its facts back. Counting the ticks from before the act would leave them faded.
4. **Superseded, it fades from then on.** It takes the ticks that fall after the period it was superseded in, and a tick in that very period is spared, as the shipped decay reads a grade as each period starts. An old value therefore stays for 15 to 21 periods after a newer one arrives, about as long as an Established record stays after its write. The other reading counts every shipped tick at once, so a value more than 84 days old leaves the moment it is superseded. Which value to serve meanwhile is E52-T03's.
5. **A restore puts it back.** The fold keeps only whether the latest withdrawal is in force. A restored fact lasts as if it had never been withdrawn.
6. **Taint ends it too.** The claim names three ends. The epic's limit adds the fourth: a tainted record supports nothing.
7. **Each record ages by itself.** A fact on several records has the lowest of their grades and is in only while each of them is. A model's fact has no record of its own here, so the cap is applied to each record it rests on and its age is that record's.
8. **A demoted record is not spared.** A standing supersession record drops its target to Disputed, which is below Established. This is tested with a history stated by hand, not through the capturer.
9. **Checked first.** `fade` reads how each record stands again, at the position it is asked at. It does not read the bytes again. A fact is served only after `check` accepts it at the position served.

### What the product would need for lasting facts

- **A place where facts are served.** The policy ages a fact, not a record: the record still fades from recall as shipped. A lasting fact reaches the person only through [E52-T05](../../development/epics/epic-52-lasting-facts/tickets/E52-T05-working-set.md)'s working set, [E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md)'s bridge, or a recall that serves facts.
- **E52-T03's answer.** `Superseding` is the seam. It needs the period a newer value arrived in, as known at a log position.
- **A new version of the decay set**, with the lasting list versioned beside it, and the age events the idle pass writes for a record a lasting fact rests on. A verifier recomputes every decay as of any seq, so the list and the policy must be named by each event.
- **An act that names a fact.** A way for the person to say "keep this" of one fact needs a record for the fact (which E52-T02 also needs) and an act on it. No such act exists, and none is stored here.
- **A standing for prompts**, as for derived facts: most of what a person says of themselves is in prompts.

The effect on the Epic 47 measures is not measured here. That is [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s work.

## A working set

[E52-T05](../../development/epics/epic-52-lasting-facts/tickets/E52-T05-working-set.md). Recall answers a query. Nothing decides what stays in front of the model, or how much of it. `brief::assemble` is a candidate for that: given a budget, it fills a working set from four lists in a fixed order and never goes over. Design section 7 names `brief://`, and no shipped crate builds it yet, so there is no shipped brief to compare this with.

The four classes, in the order they are filled:

| Class | The list the caller gives | Its order |
|---|---|---|
| `open-conflicts` | Two values or more for one subject and predicate that [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md)'s rules left undecided, each a `Conflict` of accepted facts | Subject, predicate, then the conflict's id |
| `lasting-facts` | The accepted facts [E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md)'s policy keeps from fading | Recall's tier, highest first; then the newest record the fact rests on, newest first; then the fact's id |
| `project-facts` | Accepted facts on records of the caller's read scope. `project_facts` reads them from every record the index holds under that scope | The same as lasting facts |
| `query-hits` | The shipped recall's hits for the query | Recall's own |

The assembler trusts no list. It checks each fact again with `derived::check` at the log position it reads, and each hit against the fold and the vault's own check. So a tainted, withdrawn or erased record supports nothing here, even when a list made earlier still names it. The tests make the first two lists from E52-T02's facts; [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) gives it E52-T03's and E52-T04's.

### The budget

- **The estimate.** An item costs the bytes of its entry over four, rounded up (`bytes-over-four/0`). It is an estimate and no tokenizer's count: a real count can be higher or lower. Because it rounds up, entries shown together never estimate above the sum of their costs.
- **What is counted.** The whole entry: what the item says and what it rests on. In the tests a fact on one record costs about 91, a conflict of two such facts 178, and a reply of 37 bytes as a hit 34.
- **Shares.** `working-set-shares/0` gives the four classes 2, 3, 2 and 3 tenths of the budget, each rounded down. A budget of 100 gives 20, 30, 20 and 30. A budget of 7 gives 1, 2, 1 and 2.
- **Filling.** Each class first takes, in its order, each item that fits what is left of its own share. What the budget then has unspent, with what the rounding left, goes round the classes again in the same order, to each item not yet placed that fits. So a class with nothing to show gives its share up, to open conflicts first.
- **Whole items.** An item is placed whole or left out, never cut. One that does not fit is passed over, and a smaller one after it may be placed. A budget smaller than every item gives an empty set that names each item, its cost and `over-budget`.

`WorkingSet::spent` is never above the budget. Nor is the estimate of `WorkingSet::shown`, which is the placed entries and nothing else.

### What is left out, and why

Every candidate that is not placed is in `left_out`, with its class, what names it and each reason:

| Code | When |
|---|---|
| `tainted`, `withdrawn`, `erased`, `unverified`, `unknown-record` and the other codes of `check` | The fact does not pass E52-T02's check at the position read, or the hit's record stands so. A fact with any refused citation is left out |
| `collapsed` | The fact's grade is Collapsed, so recall would not serve what it rests on |
| `out-of-scope` | A record it rests on is not held under the caller's read scope |
| `rolled-off`, `expired`, `faded`, `unmatched-paste` | Project facts only: recall would skip a record the fact rests on in the period asked |
| `written-later` | Project facts only: a record the fact rests on was written in a period after the one asked |
| `not-a-conflict` | The sides are not two values or more for one subject and predicate |
| `in-conflict` | An open conflict in the list is about the fact's subject and predicate |
| `repeated` | The same fact, conflict or record is listed already, in this class or an earlier one |
| `said-already` | A fact placed before it says the same subject, predicate and value from another record |
| `no-text` | The hit's record has no stored text |
| `over-budget`, `no-room` | The item costs more than the whole budget, or fits the budget but not what was left. Its cost is given |

### The set as text

`WorkingSet::text` writes the set, with `working-set/0` as its first line: the log position read, the period and the scope asked, the predicate list's version, the ids of the estimate and the shares, the budget and what was spent; then each class with its share, what it spent and its entries; then each candidate left out, by class and then by what names it. Every number is a decimal. An entry starts with its class's word:

```text
lasting Wren born-in Nar Harbour
grade thin by code
source sha256:… 0 0 29 sha256:… 0 4 sha256:… 17 28 sha256:…
```

A fact's `source` line is the record's id, the part, and the statement's, the subject's and the value's spans with their hashes. A conflict's entry gives each side's value, grade and sources. A hit's gives the record's id and grade, then each stored part: its form and its length in bytes on one line and its bytes on the next.

The same log, lists, shares, scope, period and budget give the same bytes. So do the same conflicts and facts listed in another order, and so does the fold rebuilt from the log.

### Readings taken for the working set

1. **What a fact rests on counts against the budget.** More than four fifths of a fact's cost is its citation: the record's id and three spans with their hashes, 312 of 364 bytes for the fact above. The product could show the model the fact with its record ids and keep the spans beside the set, which would fit several times as many facts. That changes what the budget covers, so it is the owner's choice.
2. **The shares are a first guess.** Nothing measured chose 2, 3, 2 and 3. `assemble` takes any `Shares`, so E52-T07 can try others under their own version ids.
3. **Unspent share goes to the earliest class first.** A set asked with no query has no hits, and their three tenths go to conflicts, then lasting facts, then the project's.
4. **Every class is held to the caller's read scope**, lasting facts and conflicts too. A lasting fact about the person that was said in one project is not shown in another. The owner may want lasting facts to cross projects. That is a decision, not a fix.
5. **"Current" means recall would still serve the record.** A project fact on a Thin record goes when the record rolls off, one period on, and one on an Established record when it fades. A lasting fact and an open conflict are not aged here: which facts last is E52-T04's to say, and the assembler takes its list.
6. **A contested fact is shown only as a conflict.** When an open conflict is listed, no class shows a plain fact about its subject and predicate, even when the conflict does not fit or a side no longer stands. A conflict with a refused side is left out whole. The assembler does not conclude that the other side holds; the caller's rules do, when they next run.
7. **The assembler finds no conflict itself.** Two listed facts that give one subject and predicate two values are both shown unless the caller lists them as a conflict.
8. **A fact and a hit may rest on one record.** The fact is one statement and the hit is the whole reply, and neither is dropped for the other.
9. **A tainted hit is left out.** The shipped recall returns a tainted record as a hit. Design section 7 keeps tainted turns out of `brief://`, so the working set leaves it out and says so.
10. **A model's proposal may be placed**, marked `by model` and at most Thin. When plain code read the same fact, its copy is the one placed.
11. **A hit's age is recall's.** The assembler checks again that a hit is known, not erased, withdrawn or tainted, verified, in scope and has text. It does not ask again whether the record has rolled off or faded.

### What the product would need for a working set

- **A count that fits the model.** Bytes over four suits the scripts' English. Other scripts and other tokenizers give other ratios, so the product needs each model's own count or a bound measured for it.
- **A rule on use.** Each recall call writes a use fact naming the records it returned (design section 7). The working set shows records and writes nothing. The product has to say whether being shown in a brief is a use, and what it does to a record's unused count.
- **The lists in the log.** Project facts and hits are read from the log each time. The conflicts and the lasting facts are given, so a set replays only when E52-T03 and E52-T04 give the same lists from the same log. In the product each would be an event under a rule version.
- **Versions.** The shares, the estimate and the text form have ids here. In the product they would be versioned with the rules, and `brief://` would name them.
- **The notice on quoted text.** Design section 7 has returned text carry "verified means unaltered since recording, not correct". A hit's entry here carries the record's bytes and no notice.

The effect on the Epic 47 measures is not measured here. That is E52-T07's work.

### Working set from ranges

[E59-T06](../../development/epics/epic-59-order-and-fact-axes/tickets/E59-T06-ranges-working-set.md) adds `brief::ProjectRanges` and `brief::assemble_ranges`. Build the ranges at the caller's fold and scope with the vault's term key. Give it one `RangeFact` per original project-list occurrence, with `project: true`. Additional rows can be selected by a question range once the caller has resolved them under its ordinary policy. A row already in the project list also appears in a question range through the same offset.

The reader takes one descendant range for each of the 26 top-level blocks. An ordinary fact without a placed source remains in the list. The question ranges then widen the result. `QuestionRange::Axes` takes an E59-T05 query over `lasting-facts-predicates/0`, with an option to include undated claims on a dated leg. `QuestionRange::Predicate` selects one exact name in the active predicate revision, as E59-T09's closed question list supplies. A question with no placement supplies an empty slice. Resolve each question day before applying its ranges. A start-day bound alone cannot establish that an old value still holds.

`RangedGiven` keeps conflicts, lasting facts and ordinary hits. Both entry points then run the same E52-T05 assembly. It checks evidence and scope again, leaves undecided conflicts intact, and uses the same order, shares, token estimate and output bytes for the same candidates. Rebuild the postings after the fold changes. `RangeReads` counts interval lookups, boundary comparisons, posting entries and distinct candidate rows. The [local comparison](../../development/epics/epic-59-order-and-fact-axes/findings/06-ranges-working-set.md) also counts the checks and text reads in the assembler. A separate revision-zero fixture measures question-only placements from intersecting place, subject and predicate bounds.

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test brief --test brief_ranges
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test brief_ranges_measure -- --ignored --nocapture
```

## The paraphrase bridge

[E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md). Exact recall finds a record by its words, so a question asked in other words finds nothing. In [E47-T03's first run](../../development/epics/epic-47-assistant-eval/findings/01-first-run.md) that was 27 of 695 misses. The bridge lets similarity propose derived facts for such a question. It returns a fact only after the checks below confirm it.

`bridge_recall` runs the shipped recall first and keeps its answer as it is. When that answer has a hit, the bridge does nothing: the model is not asked and no fact is read. When it has none:

1. **`propose`** reads, by the list's wordings, every statement of the records the query searches. It asks the similarity model how near the question's words lie to each statement, and lists the facts at or above a floor, nearest first, at most 20.
2. **`confirm`** puts those proposals to the check in that order, until 5 have passed or 20 have been put.

Each proposal is checked in this order. The first check stops it. The next three each give every reason that holds:

| Check | Refused as |
|---|---|
| No cited record lies outside the caller's read scope. Nothing of such a record is read, so this reason comes alone | `out-of-scope` |
| `check` of [derived facts](#derived-facts) accepts it as a model's proposal: its spans, its wording, and each source's standing | That check's codes, such as `tainted`, `withdrawn`, `erased`, `unverified`, `hash-differs` and `not-stated` |
| Each cited record was written by the caller's period, and the query's place, includes and cites filters match it | `written-later`, `filtered` |
| Recall would serve each cited record at its grade and age | Recall's own names: `collapsed`, `rolled-off`, `expired`, `faded`, `unmatched-paste` |
| The caller's `Current` says the value is the one that holds now. It is asked last, and only of a fact that passed the rest | `not-current`, with the caller's code |

`confirm` takes proposals from anywhere, so a proposal a model wrote, or one made before a record was erased, goes through the same checks.

### What a score does

A score is a whole number of hundredths from the similarity model. It does two things:

- A proposal under the floor is not put to the check. A score of 0 is never a proposal, whatever the floor.
- Proposals are put to the check in order of score, highest first, then by the fact's id. So when more than 5 would pass, the score decides which 5 are checked.

It does nothing else. No check reads it. It does not change a grade: every returned fact is at most Thin, whatever its score. It does not order the facts returned, which come in order of their ids. It does not rescue a refused fact: a proposal at 100 over a tainted record is refused while a clean one at 50 beside it is returned, and proposals at 100 that their records do not state are refused while a true one at 1 is returned. It adds no hit and clears no abstain reason.

What is confirmed is the fact: its record says it, the record stands, and its value is current. That the fact answers the question is similarity's word alone and is not evidence. Each returned fact carries that label.

### The answer

`Bridged` holds two things apart:

- **`recalled`**: the shipped recall's own answer, unchanged, with its hits, its abstain reason and its `why_not`.
- **`bridge`**: none when the shipped recall has a hit. Otherwise the facts confirmed, the proposals refused with every reason, how many facts were read and put, the model's version, the floor and limit in use, and the model's notice when it could not run.

The answer still abstains when the bridge returns facts, as [design section 7](../../docs/design.md#7-recall) has it for similar records: no record matched, and the facts are not hits. When every proposal is refused, the answer is the shipped abstention with no fact, and the refusals are there as reasons. A refusal holds the records the proposal cited, its score and its codes, and no word of the fact.

### The test model

The bridge uses the integer test model of [E09-T01](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md) as it is, through the `SimilarityModel` trait. No model is chosen here.

The test model knows nothing of meaning. It counts a text's words in 64 buckets by SHA-256, so two texts with no word in common are alike to it only where their words happen to fall in the same buckets. The test's question, "where has she settled", and its statement, "Larch lives in Weir.", share no word and score 100 because the names were picked so that the buckets agree.

So the tests show the mechanism: a question exact recall has no term for reaches a fact through similarity, and every gate holds whatever the score. They show nothing about how often a real model would find a true paraphrase, or how many wrong facts it would propose. That is [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s to measure once a model is chosen ([Epic 21](../../development/epics/epic-21-model-and-quote-limits/README.md)).

### Readings taken for the bridge

1. **"Finds nothing" means no hit.** The bridge runs whenever the shipped answer has no hit, whatever its abstain reason.
2. **The answer still abstains.** A returned fact is not a hit, so the shipped abstain reason stays beside it. A caller that treats an abstention as "nothing to show" must read the bridge's list as well.
3. **The paraphrase is in the question, not in the record.** Similarity chooses among facts that plain code already reads by the list's wordings. A record that states a fact in words the list has no wording for is not reached. The owner may want similarity to read free sentences too; that would make the fact itself inferred, which [reading 1 of derived facts](#readings-taken-for-facts) refuses.
4. **Similarity reads the cited statement only**, not the rest of the reply and not the prompt.
5. **Tainted and withdrawn records are read for proposals and refused at the check.** The similarity index is built before anything is judged, as a real one would be, so a proposal over such a record is made and then refused with its reason. An erased record has no text, so nothing is proposed from it.
6. **A refused proposal takes no place among the 5.** The check goes on down the list until 5 pass, as recall's own check of hits does, and stops at 20 put. Otherwise tainted text near the question could crowd out a clean fact.
7. **A fact goes with its source in recall.** A fact whose record recall would skip for its grade or age is refused, so the bridge serves nothing recall would not. The source's own grade and age are read, not the fact's Thin.
8. **Plain code reads those states.** The shipped recall set is not run over a proposal's sources. Its `matches` fact says the query's terms match the record, which is not so here, and writing it would put similarity's choice into a rule. The bridge reads the same states the set's builder reads, with `pneuma-decide`'s `skip_states` under the shipped windows.
9. **Whether a value is current is given by the caller.** The bridge has no answer of its own and no default: [E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md) decides it, and E52-T07 wires it in as `Current`. The tests use a stand-in.
10. **The floor has no default.** The design leaves it open, so the caller gives one.
11. **One record, one fact.** The same fact said in two records is two proposals, each resting on its own record.

### What the product would need for the bridge

- **A model and a floor.** Both are open ([Epic 21](../../development/epics/epic-21-model-and-quote-limits/README.md), [Epic 28](../../development/epics/epic-28-similarity-runtime/README.md)). A real model's scores can differ between machines, so its proposals would be logged and a replay would read them from the log, as [design section 7](../../docs/design.md#7-recall) says. `confirm` already takes proposals from anywhere.
- **An index kept in step with the log.** The bridge reads every record the query searches on each call, with the vault's check and its stored text, and builds its index in memory. The shipped similarity index holds one entry for each record; this one needs one for each statement, and erasure must reach it.
- **A rule set for a proposal's standing.** Plain code decides here which sources recall would serve. The product needs a version of the recall set that covers a proposed fact, so no decision is made beside the set.
- **A use fact and an event.** The bridge returns no use fact, so a later reply that quotes a returned fact credits nothing. An event for a returned fact would name the similarity model's version, as [design section 9](../../docs/design.md#9-how-decisions-are-made-the-rule-engine) asks of any run that read an inferred fact.
- **What [derived facts](#what-the-product-would-need-for-facts) need**: a standing for prompts, where the person states most facts, and a record for a fact.
