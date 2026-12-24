# Lasting facts

The prototypes of [Epic 52](../../development/epics/epic-52-lasting-facts/README.md), outside the shipped rules. No shipped crate uses anything here. The crate is its own workspace with its own lock file and reads the workspace's crates by path. It writes no record and changes no stored byte. Every word in its tests is made up.

| File | What it is |
|---|---|
| `src/prompt_pairs.rs` | [E52-T08](../../development/epics/epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md): prompts found by their own words and returned with their replies |
| `tests/prompt_pairs.rs` | Its tests, run by CI's `vectors` job |
| `src/derived.rs` | [E52-T02](../../development/epics/epic-52-lasting-facts/tickets/E52-T02-derived-facts.md): facts that name a subject, a predicate and a value and cite the exact bytes they rest on |
| `tests/derived.rs` | Its tests, run by CI's `vectors` job |
| `tests/harness/mod.rs` | What both test files share: a vault in a throwaway folder, its fold and indexes, and scripted chats written through the capturer |

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test prompt_pairs
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test derived
```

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

[E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md). Not written yet.

## A working set

[E52-T05](../../development/epics/epic-52-lasting-facts/tickets/E52-T05-working-set.md). Not written yet.

## The paraphrase bridge

[E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md). Not written yet.
