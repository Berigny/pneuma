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

[E52-T03](../../development/epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md). Not written yet.

## Facts that last

[E52-T04](../../development/epics/epic-52-lasting-facts/tickets/E52-T04-lasting-class.md). Not written yet.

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

## The paraphrase bridge

[E52-T06](../../development/epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md). Not written yet.
