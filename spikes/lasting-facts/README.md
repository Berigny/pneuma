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

[E52-T05](../../development/epics/epic-52-lasting-facts/tickets/E52-T05-working-set.md). Not written yet.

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
