# Reason: contract

This contract fixes the rule engine `pneuma-reason/0` of design section 9: the TOML format of a rule set, the checker and its twelve lints, stages, one stage's candidates, fixed rules, overturn conditions and outranking, the `undecided` outcome, limits and errors, why and why not as views of a run's trace, the hash, and the removal of one part. Foundation section 3.3 plans the crate, `pneuma-rules`, and section 5.2 its cases; this contract makes both exact enough for a second implementation to give every result the Python reference gives. Foundation step F1.1a writes it, with the reference engine and two vector files; F1.1b adds `random.json` and `hash.json` from the same engine, and F1.2 to F1.4 build the crate against them. F1.2 lands the loader, the checker, the hash, the removal of one part and the fact check (reading 28); F1.3 adds stages, the run, its trace, why, why not and limits; F1.4 compares the crate with `random.json`, tests the three properties of section 4.8 and adds the hand mutants on the vector sets; F1.5 drafts the six rule sets of design 9's first slice under `rules/` and takes each through the crate with hand-written cases (section 9). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 (category addresses), 5 (counted conclusions), 6 (the place sources) and 9 ("What it is", "How a decision is recorded and replayed", "Inference proposes, determinism confirms", "Lesson from DSS"); foundation sections 1.1, 1.2 (integers), 2.2 (vectors), 2.5 (removal, shuffle, mutants), 3.3 (`pneuma-rules`: format, semantics, lints, API), 5.2 (cases X1-X22, vectors, properties, hand mutants), 3.3 again for `pneuma-decide`'s draft table of the six sets, 5.4 (the P, V, W, L and N cases), 7.1 (F1.1a to F1.5), 7.2 (gate A) and 12 (questions 3, 5, 6, 15 and 19); design sections 3, 5, 7 and 9 ("What it decides", "What stays plain code") for what each set decides; `docs/decisions.md`, 2026-12-05 (D1 to D4), "Defaults taken" (questions 3, 5, 6, 15 and 19) and gate A; `docs/spikes/codes-and-walks.md` section 1 (the spelling of an address). DSS sources of ideas only, as foundation 3.3 lists them under "Borrows": outranking only when declared and every pair compared (DSS `packages/lang-cube/dss_lang_cube/checksum.py:380-384`, `:460-468`), an unresolved conflict resolving to nothing with a reason (DSS `packages/code-state/dss_code_state/resolver.py:88-150`), and lints for unknown predicates and loops (DSS `apps/backend/backend/fieldx_kernel/revision.py:115-148`). No DSS code is copied. CER is not used: the engine depends on nothing in CER, and `pneuma-decide` tests later that the hash equals CER's `canon::digest` of the same value.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_reason_vectors.py` | The generator: the cases of this contract as rule sets in TOML, with their facts and queries. It asserts every case's claims (held atoms, undecided records, errors, lints, why and why not), the same outcome under 64 seeded shuffles and a reversal of every list, that removing any one part of each accepted set changes some case of it, that each hand mutant fails its case, that each lint fixture gives its lint and nothing else, and each L14 set its findings, before it writes anything. It draws the 2,000 random sets of R1 and asserts their bounds, that a reversal and two shuffles leave each outcome as it was, and their tally; and it writes the texts of H1-H14, asserting which share H1's hash and that every other hash is its own. `--check` fails if the committed vectors differ from a fresh run, a case id below has no vector case, the tables of 1.5, 2.2, 4.1 and 5.2 list their codes in another order or set than the reference's tuples, or a lint of 2.2 has no L fixture. |
| `crates/pneuma-rules` | The crate. F1.2: `parse_toml`, `RuleSet` and `Param`, `Lint::ALL` with `check` and `check_without`, `compile` with the fact check, `normalise` and `hash`, and `RuleSet::parts` and `without`. F1.3: each predicate's stage, `run`, `Run` with its trace, held atoms and undecided records, `why` and `why_not`, and `RunError`. Its tests read `lints.json`, `conformance.json` and `hash.json`, and `tests/runs.rs` runs every case of `conformance.json`. F1.4: `tests/random.rs` runs every case of `random.json`, `tests/props.rs` holds the properties of 4.8, and the `*_decides_as_written` tests of `tests/runs.rs` are the hand list's cases. F1.5: `tests/shipped.rs` takes the sets under `rules/` through the checker, their cases, removal and shuffle (section 9), with the order helpers it shares with `tests/runs.rs` in `tests/common/`. Pure: no I/O, clock, threads, hashed collections or floats. |
| `rules/<name>.toml` | F1.5's six draft sets, `pneuma-rules-<name>/0`: `place`, `evidence`, `standing`, `recall`, `links` and the parameters-only `decay` (section 9). |
| `crates/pneuma-rules/tests/cases/<name>.toml` | The hand-written fact cases of the five sets with rules: foundation 5.4's P1-P9, V1-V9, W1-W8, L1-L8 and N1-N7, and the variants section 9 names. |
| `tools/hand_mutants.toml` | The hand list's four entries on the vector sets ("Mutants"), beside the other steps' entries. |
| `tools/ref/reason.py` | The reference engine: `parse_toml` (with `tomllib`), `check`, `normalise` and `digest`, `parts` and `without`, `compile_set`, `fact_error`, `run`, `why` and `why_not`. Standard library only. |
| `spikes/vectors/reason/conformance.json` | The X cases: a rule set, facts and queries; its id, hash and lints, and for an accepted set the run with its trace, why and why not. X12's cases hold each part's removal. |
| `spikes/vectors/reason/lints.json` | The L cases, one or more fixtures per lint; the P cases, every load error and every fact refusal. |
| `spikes/vectors/reason/random.json` | R1: 2,000 seeded small rule sets, each with its facts and, when its run concludes, one why and one why-not query; its id, hash, and run with held atoms, undecided records and trace, or its error. |
| `spikes/vectors/reason/hash.json` | H1-H14: one set in many TOML texts, and the set with each parameter, and other parts, changed; each text's id and hash, and the normalised value of every set whose hash is not H1's. |

Every code, seq, period, count and record id in these files is a JSON string; so is every argument of every atom.

## 1. Loading

### 1.1 The document

A rule set is a TOML 1.0 document that every TOML 1.0 reader reads alike (reading 27). Its data, not its text, is the set: `[[rule]]` tables and an array of inline tables `rule = [{ ... }]` read the same, and so do any order of tables and keys, comments and spacing (section 6). The top level has exactly these keys:

| Key | Type | Required | What it holds |
|---|---|---|---|
| `id` | string | yes | `pneuma-rules-<name>/<n>`: `<name>` is lowercase letters and digits in hyphen-joined words, `<n>` a decimal without leading zeros (foundation 12, question 3) |
| `engine` | string | yes | exactly `pneuma-reason/0` |
| `enums` | table | no | name → a non-empty array of distinct tokens |
| `params` | table | no | name → a parameter (1.3) |
| `predicate` | array of tables | no | `name`, `args`, `origin`; optional `model_writable`, `counted` |
| `rule` | array of tables | no | `id`, `kind` (`fixed` or `default`), `head`, `body` |
| `overturn` | array of tables | no | `id`, `targets` (a non-empty array of distinct rule ids), `body` |
| `conflict` | array of tables | no | `id`, then `predicate` and `key`, or `a`, `b`, `key_a` and `key_b`; optional `may_be_undecided` |
| `outranks` | array of tables | no | `higher`, `lower` (rule ids) |
| `limits` | table | yes | exactly `max_facts`, `max_candidates`, `max_held`, each an integer from 0 to 2^53 - 1 |

Each table has exactly the keys its row names. A conflict is functional when it has `predicate`, and a pair otherwise. `model_writable` and `counted` are booleans, false when absent; `may_be_undecided` too.

A text is `not-toml` when TOML 1.0 readers would part over it (reading 27): when it starts with a byte-order mark; uses a form TOML 1.1 adds (a newline, comment or trailing comma inside an inline table, the escapes `\e` and `\xHH`, a time without seconds); holds a leap second or the year 0; holds an integer outside signed 64 bits, or a float written finite that overflows, such as `1e999`; or nests tables and arrays more than 32 deep, the document counted as 1. A rule set needs 5.

### 1.2 Names, kinds and values

- **Names** of enums, parameters, predicates, rules, overturn conditions and conflicts match `[a-z][a-z0-9]*([_-][a-z0-9]+)*` and are at most 64 characters. A predicate may not be named `at-least` or `below`.
- **Kinds** of a predicate's arguments: `record` (`sha256:` and 64 lowercase hex digits), `seq`, `period` and `count` (each `0|[1-9][0-9]*`, up to the 128 characters of any constant), `address` (a category address as `docs/spikes/codes-and-walks.md` section 1 spells it: `b0` to `b26`, then zero, one or two of `-s1` to `-s26`, nothing under `b0`), `mode` (`Text`, `Images`, `Sound`, `Motion`, `Measurements`, `Actions`), `source` (`default`, `model`, `person`: design 9's place sources) and `enum:<name>` (a value of a declared enum).
- **Tokens**, an enum's values and an enum-list parameter's, are printable ASCII without space, `"` or `\`, starting with a letter or digit, at most 64 characters.
- **Origins.** `checked` and `inferred` predicates are given: the caller supplies them as facts (design 9, "Inference proposes"). `derived` predicates are concluded by rules. `model_writable` may be set only on a given predicate, `counted` only on a derived one.

### 1.3 Parameters

A parameter is one of three forms, and nothing else (foundation 3.3):

- an **integer**, from -(2^53 - 1) to 2^53 - 1;
- a **decimal string**, `0|[1-9][0-9]*` of any length;
- an **enum list**, an inline table `{ enum = "<name>", values = [...] }` naming a declared enum and holding distinct values of it. Its order carries no meaning (section 6).

A TOML float, boolean, date or array is `wrong-type`. Rules read integer and decimal parameters only, in comparisons (1.4). An enum list is data for the plain code that uses the set, such as the evidence set's taint sources, which `pneuma-capture` reads (foundation 3.3); it is part of the hash, and no rule reads it.

### 1.4 Atoms

An atom is a TOML array of strings: a predicate name, then its arguments. An argument starting with `?` is a variable, `?` and then `[a-z][a-z0-9_]*`, at most 64 characters; anything else is a constant, printable ASCII without space, `"` or `\`, at most 128 characters, which must be a value of its position's kind.

- A **head** is a predicate atom.
- A **body** is an array of distinct atoms, each one of:
  - a predicate atom;
  - a **comparison** `["at-least", "?v", "<param>"]` or `["below", "?v", "<param>"]`: `at-least` holds when the variable's value is at least the parameter's, `below` when it is less. Both compare exact integers of any size. The variable must be bound by a predicate atom of the same body and be of kind `count`; the parameter must be an integer or decimal parameter of the set;
  - a **built-in** `["undecided:<conflict id>", key...]`, which matches a key that an earlier stage left undecided under that conflict (4.4). Its arguments are the conflict's key, of the key's kinds.
- An empty body is allowed: the rule's head then holds once, if it has no variables.

There is no negation, no other arithmetic and no other built-in (foundation 12, question 6).

### 1.5 Load errors

Loading runs in two phases. Phase 1 reads the document: its keys, types, names, kinds, tokens and atom syntax, the range of integers and key positions, and duplicates within one array. Phase 2 runs only when phase 1 found nothing, and checks what one entry says about another: enum references, arities, constants against kinds, variable kinds, comparisons, built-ins and conflict keys. A refused set is a `LoadError` holding every code found, in `ALL` order:

| Code | Refuses |
|---|---|
| `not-toml` | text that does not parse as TOML 1.0, or over which TOML 1.0 readers part (1.1) |
| `unknown-member` | a key a table does not have |
| `missing-member` | a required key missing |
| `wrong-type` | a value of the wrong TOML type, a float parameter included |
| `bad-id` | an `id` not of the form `pneuma-rules-<name>/<n>` |
| `wrong-engine` | an `engine` other than `pneuma-reason/0` |
| `bad-name` | a name that breaks 1.2 |
| `bad-kind` | an unknown kind, or an `enum:<name>` or enum list naming no declared enum |
| `bad-value` | a constant not of its position's kind, a bad token, an integer out of range, an unknown origin or rule kind, an empty enum or target list, an enum-list value its enum lacks, or a flag on the wrong origin |
| `duplicate` | two predicates with one name, or a repeat within one enum, enum list, target list, key or body |
| `bad-atom` | an atom that is empty, a comparison or built-in in a head, a bad variable, a malformed comparison, or an atom whose length is not its predicate's arity |
| `kind-mismatch` | a variable given two kinds within one rule or overturn condition, a comparison over a variable of another kind, or a pair conflict whose keys have different kinds |
| `unbound-comparison` | a comparison whose variable no predicate atom of its body binds |
| `unknown-param` | a comparison naming no integer or decimal parameter |
| `bad-key` | a key position outside its predicate's arity, negative or past 2^53 - 1, a pair's keys of different lengths, or a pair with `a` equal to `b` |

An undeclared predicate is not a load error: it is the checker's `unknown-predicate` (2.2). Phase 2 does not check an atom whose predicate is undeclared, or a built-in naming no single conflict.

### 1.6 Tests

- **P1-P17** (`lints.json`). Each load case gives exactly its codes: one code each for P1-P15, two for P16, and for P17 only phase 1's code, though phase 2 would find another. P1's variants give `not-toml` for each form of 1.1's last paragraph; P2-depth-32 nests to the limit and is read; the other variants each hold one more way to give their code.
- **X19.** The same set written as inline tables and as tables, in another order, with comments, literal strings and reordered keys loads to the same set (section 6).

## 2. The checker

### 2.1 What the lints read

- **Readable.** A body or overturn atom is readable when its predicate is declared and given, or declared, derived and the head of some rule; a built-in is readable when its conflict exists.
- **The dependency graph.** An edge runs from predicate `s` to predicate `t` when a rule concluding `t` reads `s` in its body, or an overturn condition targeting such a rule reads `s`. A built-in reads every predicate of its conflict.
- **What rests on checked facts.** The least set holding every `checked` predicate, and every derived predicate whose concluding rules, of which there is at least one, each read a body atom in the set. A built-in is in the set when every predicate of its conflict is. A comparison is never in it.
- **What a model can write.** The least set holding every given predicate marked `model_writable`, every derived predicate some concluding rule of which reads a body atom in the set, and every derived predicate that a conflict joins to a predicate in the set. A built-in is in the set when some predicate of its conflict is.
- **Outranking** is the declared pairs that name two rules, and their transitive completion, computed once.
- **Teams.** For a conflict, a team is the default rules whose heads conflict under it and are equal up to renaming their variables. Team `T` beats team `U` when every rule of `U` is outranked by some rule of `T`.
- **May conflict.** Two head patterns may conflict under a functional conflict when both are its predicate, no key position holds two different constants, and some other position does not hold one constant in both. Under a pair, when one is `a` and the other `b` and no pair of key positions holds two different constants.

### 2.2 The lints

Each finding is a lint and a part: `rule:<id>`, `overturn:<id>`, `conflict:<id>`, `outranks:<higher>><lower>` or `predicate:<name>`. `check` returns every finding once, sorted by the lint's place in `ALL` and then by part; an empty list accepts the set. `check_without(lint)` leaves one lint out.

| Lint | Fires on | Part |
|---|---|---|
| `unknown-predicate` | a rule whose head is undeclared or whose body reads an atom that is not readable; an overturn condition that reads one; a conflict naming an undeclared predicate | the rule, overturn condition or conflict |
| `derived-and-given` | a given predicate that is the head of some rule | the predicate |
| `loop` | a predicate on a cycle of the dependency graph, an overturn condition's edges included (design 9) | each predicate on the cycle |
| `duplicate-id` | one id given to two entries among rules, overturn conditions and conflicts, which share one space of ids; one outranking pair declared twice | each entry kind holding the id, or the pair |
| `unknown-rule` | an overturn target, `higher` or `lower` naming no rule | the overturn condition or pair |
| `outranking-cycle` | a rule that outranks itself in the transitive completion | the rule |
| `overturn-on-fixed` | an overturn condition targeting a fixed rule | the overturn condition |
| `head-var-unbound` | a head variable no predicate or built-in atom of the body binds | the rule |
| `inferred-only-counted` | a rule whose head predicate is `counted` and none of whose body atoms rests on checked facts (design 9: an evidence item, a confirmed link, a hit, eligibility, a band or an opening) | the rule |
| `overturn-reads-model-writable` | an overturn condition reading an atom a model can write (design 9) | the overturn condition |
| `conflict-across-stages` | a conflict naming a given predicate, or whose predicates, joined with every predicate a chain of conflicts joins them to, lie on a cycle of the dependency graph with each such joined set taken as one node | the conflict |
| `unranked-conflict` | a conflict without `may_be_undecided`, all of whose predicates are declared, under which two distinct default rules' heads may conflict while neither rule outranks the other and neither's team beats the other's | the conflict |

A rule whose own heads may conflict with each other, as in X24, is not flagged: only facts can make that happen, and a run then records `undecided` (4.4).

### 2.3 Tests

- **L1-L12** (`lints.json`). Each fixture gives its lint and no other, and passes the checker with that lint left out.
- **L13.** Three lints in one set come in `ALL` order, and leaving each out removes only its own findings.
- **L14** (`lints.json`). The edges of the lints' matching, each set with the findings the reference gives, none, one or several: which conflict a built-in reads, constants and variables at key positions, a team of one shape, ranked within or not, a team that beats another one way only, a pair's two sides, an overturn condition and a rule with one id, outranking through unknown rules, built-ins and given heads in the two least fixpoints, the edges of what rests on checked facts (a built-in rests only when every predicate of its conflict does, a comparison never, and a derived predicate only when each rule concluding it reads an atom that does), a built-in that a model can write since a predicate of its conflict is, read through a derived predicate and directly, chains the fixpoints climb in reverse name order, a conflict that joins a given predicate to one a model can write and so passes it nothing, a pass of the second fixpoint that grows its set through a conflict alone and so must count as growing, and conflicts that chain into one node. A second engine can pass L1-L13 and still part from the reference here.
- **X5, X7, X9, X13-X16, X20.** The refused sets of foundation 5.2's table give their lints; X5 and X7 without `may_be_undecided` give `unranked-conflict`.

## 3. Stages

### 3.1 The rule

Given predicates are stage 0. Derived predicates joined by conflicts, directly or through a chain of conflicts, form one class and share one stage. A class's stage is one more than the highest stage of every predicate its rules read in their bodies or through overturn conditions targeting them, and 1 when they read none (foundation 3.3). Every declared derived predicate has a stage, read by a rule or not, so stages run from 1 to the highest with none skipped. The checker's `loop` and `conflict-across-stages` lints make the stages exist.

### 3.2 Tests

- **X2.** `b` is stage 1 and `c`, which reads `b`, stage 2; each stage's trace names its predicates.
- **X5.** `x` and `y`, joined by a conflict, share stage 1; `q` and `flag`, which read them, are stage 2.
- **X2-class.** `x` reads only a fact but shares `y`'s stage 2, so it meets its rival there.
- **X10.** A stage with no candidate is still in the trace, with its predicates.

## 4. A run

### 4.1 Facts

A fact is a ground atom of a given predicate. It is refused, before any run, with the first code that applies:

| Code | Refuses |
|---|---|
| `unknown-predicate` | an undeclared predicate |
| `not-given` | a derived predicate |
| `bad-atom` | not a non-empty list of strings, or not the predicate's arity |
| `bad-value` | an argument longer than 128 characters or not of its kind |

The facts are a set: one fact given twice is one fact.

### 4.2 One stage

Stages run in order, each from scratch. At stage `s`:

1. **Candidates.** Every instance of every rule whose head is stage `s`: one per distinct binding under which each predicate atom of its body matches a fact or a conclusion of an earlier stage, each built-in matches an earlier undecided key, and each comparison holds.
2. **Fixed rules.** Every fixed candidate's head is held. Two fixed heads that conflict are the error `fixed-conflict` (4.5).
3. **Overturned.** A default candidate is overturned when an overturn condition targeting its rule matches under some binding that extends the candidate's: a variable of the condition with the same name as one of the rule's takes the candidate's value.
4. **Blocked.** A default candidate that is not overturned is blocked when a held fixed head conflicts with its head.
5. **Surviving** default candidates are grouped by head: a head's team is the rules of its surviving candidates.

Two ground atoms conflict under a functional conflict when both are its predicate, they differ, and their keys are equal; under a pair, when one is `a` and the other `b` and their keys are equal.

### 4.3 Outranking

- **Held.** A surviving head is held when, for every surviving candidate that conflicts with it, some rule of its team outranks the rival's rule (foundation 3.3; team outranking, foundation 12, question 6).
- **Outranked.** A head that is not held is outranked when some rival head's team dominates its team: every rule of its team is outranked by some rule of the rival's. Its candidates name, as `outranked_by`, the rules of each dominating team that outrank one of its own.
- **Undecided.** A head neither held nor outranked is undecided. Its candidates name, as `against`, the rules of the rivals whose heads its team does not dominate.

### 4.4 Undecided

For each conflict and key, the undecided heads with a rival under that conflict that their team does not dominate form one record: `{conflict, key, heads, rules}`, where `heads` are those heads and `rules` their teams and the teams of those rivals, both sorted. A rival outranked by a third rule still counts when the undecided head does not beat it (X25). Neither rival's head is held, so no later stage reads it; a later stage reads `["undecided:<conflict>", key...]` instead (foundation 3.3). A key whose candidates come from only part of a team can be undecided under a conflict the checker accepted, as in X4-a1-b2, and so can a key one rule concludes twice, as in X24: `may_be_undecided` only says the checker need not refuse the set.

### 4.5 Limits and errors

The limits bound totals over the whole run:

- `max_facts`: the facts, checked before stage 1; the error's stage is 0.
- `max_candidates`: the bindings that every stage's joins have formed so far, below, checked as each is formed. A stage's candidates are among them, so the total is never less than the candidates so far.
- `max_held`: the conclusions held so far, facts and undecided records not counted, checked at the end of each stage.

**What a join forms.** A join matches the predicate and built-in atoms of a body one after another, in the body's sorted order, each extending a binding, and tests each comparison as soon as its variable is bound. With k atoms to match, it forms, for each i from 1 to k, every binding of the first i atoms under which they all match and every comparison whose variable is bound holds; a body with no atom to match forms the binding it starts from. A start binding under which a comparison fails forms nothing. A stage's joins are, first, each of its rules' bodies from no binding, whose full bindings are the candidates; then, for each overturn condition and each distinct binding that a default candidate of a rule it targets gives the condition's variables, the condition's body from that binding, joined in full. So the total bounds the work of a stage's joins whatever the facts: a body whose atoms share no variable forms every combination of their matches though few survive its last atom (X11-join), and an overturn condition's join counts though its rule has few candidates (X11-overturn). The count does not depend on the order in which an engine tries the readable atoms, and an engine may stop at the binding that passes the limit, since the error is the same.

Each is exceeded when the total is greater than it. At a stage the order is: `max_candidates`, then `fixed-conflict`, then `max_held`; the overturn conditions are joined, and counted, before the fixed rules are compared (X11-overturn-clash). An error is `{code, stage}` with `limit` naming the limit for `limit`, and `rules`, sorted, naming every fixed rule of the clash for `fixed-conflict`. A run that fails concludes nothing: there is no partial result (foundation 3.3).

### 4.6 The run and its trace

A run is `{held, undecided, trace}`: every held head, sorted; every undecided record, sorted by conflict and key; and one trace entry per stage, `{stage, predicates, candidates, held, undecided}`, its undecided records sorted the same way, whatever order the text lists conflicts in. A candidate is `{rule, kind, head, body, fate}`, its body instantiated and sorted, its fate one of `held`, `overturned`, `blocked`, `outranked`, `undecided`, with `overturned_by`, `blocked_by`, `outranked_by` or `against` when they apply. Candidates sort by rule and body; two candidates of one rule with one sorted body keep the order of their bindings, each binding compared as its list of (variable, value) pairs sorted by variable, strings by their bytes (X29). Every list is sorted, so no output depends on the order of rules, facts, overturn conditions, conflicts, outranking pairs or body atoms. Strings sort by their bytes, and atoms as lists of strings, element by element, a list before any longer list it begins.

### 4.7 Tests

- **X1-X8, X10, X11, X17, X18, X21-X29** (`conformance.json`). Each gives its held atoms, undecided records or error, and its trace.
- **X27.** Keys in their declared order: a pair conflict with `key_b = [1, 0]` compares `x`'s first argument with `y`'s second, so `x(t1, t2)` and `y(t2, t1)` conflict and `x(t1, t2)` and `y(t1, t2)` do not; with `key_b = [0, 1]` the other way round; a functional key `[1, 0]` is undecided as `[t2, t1]`, and the built-in that reads it binds its variables in that order.
- **X28.** Three conflicts written `zc`, `bc`, `ac`: stage 1's records come as `bc` then `zc`, and the run's as `ac`, `bc`, `zc`, though `ac` is stage 2's.
- **X29.** `p(?y) <- link(?x, ?y), link(?y, ?x)` on `link(t1, t2)` and `link(t2, t1)` gives two candidates with one sorted body; `p(t2)`'s comes first, its binding `?x = t1` sorting first, though `p(t1)` sorts before `p(t2)`.
- **X11's work.** X11-join's one rule forms 3, then 12, then 1 binding for its one candidate, 16 in all; X11-overturn's rule forms 3 for its three candidates, which give its overturn condition two bindings, `?t = t1` and `?t = t2`, whose joins form 5 and 4, 12 in all, the condition joined once for the two candidates that share `?t = t1`. Each fails one below its total and concludes at it. X11-overturn-clash adds two clashing fixed rules: with the overturn work the stage passes the limit before the clash is found; with `d(t1)` alone it clashes.
- **Every X case**, in the generator, gives the same outcome under 64 seeded shuffles and a reversal of every list; F1.3's tests run every permutation up to 8 items, else 2,000 seeded ones (foundation 5.2, reading 32).
- **X1-two.** Two overturn conditions, one with two targets, so that their order is tried: a candidate both match names both, in either order.
- **X11, X21.** A limit or a clash at a later stage leaves nothing held.
- **R1** (`random.json`). 2,000 seeded sets give their held atoms, undecided records and trace, or their error, the same under a reversal of every list and two seeded shuffles. F1.4's `tests/random.rs` runs every set on its facts and answers its queries in the crate, compares each case's answer with the file's, member for member and in the order written, then writes the whole file again with the crate's answers and compares it with the committed file byte for byte (reading 35). It also counts the crate's answers against "Random sets".

### 4.8 Properties

Foundation 5.2 names three. F1.4's `tests/props.rs` checks each on every run that concludes, of the sets of `random.json` and of small sets proptest draws (reading 34). The checks read the run's trace and the set's declared conflicts, and test whether two atoms conflict with code of their own.

- **Conflicting defaults.** Two conflicting default heads are never both held. Nor are any two held heads: two conflicting fixed heads are the error `fixed-conflict`, and a fixed head blocks a default head it conflicts with.
- **Adding an outranking pair.** For every pair of the set's rules that the set does not hold already, and whose addition the checker accepts, the run with the pair, when it concludes, still holds every atom that the run without it held at a stage whose reading the pair leaves as it was: the same candidates, and the same ones overturned. Such an atom is never undecided there (reading 17).
- **Why.** Every held atom has a why, at the stage that holds it, naming exactly the held candidates the trace gives that head.

Tests:

- **Drawn sets.** 4 to 8 rules over the given predicates `a`, `b`, `c` and `n` and the derived `x`, `y`, `z` and `w`, each derived predicate the head of one rule at least, fixed about one time in seven, with comparisons on `n`'s count and built-ins of declared conflicts; up to 3 overturn conditions on default rules; any of four conflicts; outranking pairs along one order of the rules; 2 to 10 facts. A conflict the checker finds unranked is marked `may_be_undecided`, as in R1, and any other finding fails the test.
- **R1's sets**, each with every pair it can take.
- **Where the second stops.** Two sets in which adding `rx` over `ry` turns a held `q` atom undecided: one where holding `x` gives a candidate a new head at the next stage (reading 17's example), and one with the same candidates, where an overturn condition reading `undecided:xy` stops matching. The reference gives the same runs.
- **The checks themselves.** Each check, handed a trace edited to break its property, fails.

## 5. Why and why not

Both are views of a run: they read only its facts and trace, and no other code path (foundation 3.3).

### 5.1 Why

`why(atom)` is `{"given": true}` for a fact; `{stage, by}` for a held head, `by` naming each held candidate's rule, kind and body; `{stage, undecided: {heads, rules}}` for an undecided key written as its built-in atom; and `null` otherwise.

### 5.2 Why not

`why_not(rule, head)` is `{reason}` with one of:

| Reason | When | With |
|---|---|---|
| `no-such-rule` | the set has no such rule | |
| `head-mismatch` | the head is not ground, or no binding of the rule's head gives it | |
| `held` | a candidate of the rule with that head is held | |
| `refused` | the rule has candidates with that head and none is held | `candidates`: each one's body, fate and its `overturned_by`, `blocked_by`, `outranked_by` or `against` |
| `missing` | no candidate, and some body atom, with the head's binding, matches nothing readable at the rule's stage | `missing`: those atoms, sorted; a comparison is listed when the head binds its variable and it fails; a variable the head does not bind stays a variable |
| `no-joint-match` | no candidate, and each body atom matches on its own | |

It never depends on the order body atoms are tried.

### 5.3 Tests

- **X8.** Why not `rd` names the fixed rule `rf` that blocks it, and only the overturn condition once one applies (X8-c).
- **X10.** Why not `rh` names `m(t1)` as missing.
- **X18.** One set and run give every reason and every fate: overturned, blocked, outranked, undecided, `no-joint-match`, `missing`, `held`, both kinds of `head-mismatch`, `no-such-rule`; and why for a held head, a fact, an unheld atom and an undecided key.

## 6. The hash

The set becomes one JSON value: `{id, engine, enums, params, predicates, rules, overturns, conflicts, outranks, limits}`, with

- each enum's values and each enum list's values sorted;
- an integer parameter as a JSON integer and a decimal parameter as a JSON string, so `2` and `"2"` differ;
- predicates sorted by name, with `model_writable` and `counted` written out;
- rules sorted by id, each body sorted; overturn conditions sorted by id, with targets and body sorted;
- conflicts sorted by id, each `{id, predicate, key, may_be_undecided}` or `{id, a, b, key_a, key_b, may_be_undecided}`, keys in their declared order;
- outranking pairs as `{higher, lower}`, sorted;
- entries that tie on id, which only a refused set has, sorted by their canonical bytes.

The hash is `sha256:` and the lowercase hex SHA-256 of that value's canonical bytes (RFC 8785, as `tools/ref/canon.py` writes them), so TOML formatting and order never change it, and any change of meaning does (foundation 3.3).

### 6.1 Tests

- **X19.** Two texts of one set give one id and hash; the set with a parameter moved by one gives another.
- **H1-H14** (`hash.json`). H1's set in texts that vary its table order, key order, whitespace and TOML forms, and the order of its lists that carry none, one aspect at a time and all at once, gives H1's hash; so does each parameter form written another way. Any change to a parameter of any form, and to any other part, gives another hash, each its own. Renaming a rule's variables, or swapping a pair conflict's sides, gives another hash too: the hash reads the set's data as written, and sorts only what this section sorts (reading 24). So does swapping two positions of a key (H13-key-order against H13-key-pair), whose normalised value keeps them as declared.

## 7. Parts and removal

The parts of a set are its rules, overturn conditions, conflicts and outranking pairs, named `rule:<id>`, `overturn:<id>`, `conflict:<id>` and `outranks:<higher>><lower>`, sorted. `without(part)` removes every entry with that name. Removing a rule also removes the outranking pairs naming it and drops it from every overturn condition's targets; an overturn condition left with no target goes too.

### 7.1 Tests

- **X12.** For every accepted set in `conformance.json`, removing any one part changes the lints, held atoms, undecided records or error of some case of that set (design 9, "Lesson from DSS"); the generator asserts it, and two X12 cases record each removal for the sets of X5 and X18. F1.5 runs the same over the shipped sets.

## 8. Vectors

Every file follows the envelope of [README.md](README.md). A rule set is carried as `rules`, its TOML text as a list of lines, each ending in a line feed when joined. A line that is not printable ASCII is a `utf8_hex` carrier ([README.md](README.md)); P1-bom's first line is the only one.

- **`conformance.json`.** `input`: `rules`, `facts` (atoms), and optionally `why` (atoms) and `why_not` (`{rule, head}`). `expect`: `id`, `hash`, `lints`; for an accepted set `run`, which is the run of 4.6 or `{"error": ...}`; and `why` and `why_not`, one result per query. An X12 case's `expect` is `{parts, without}`, each entry `{part, parts, lints}`, `parts` being those of the set less that part, and, when that set is accepted, `run` as `{held, undecided}` or `{"error": ...}`.
- **`lints.json`.** An L case: `input.rules`, `expect.lints`; L13 adds `expect.without`, one `{lint, lints}` per lint present. An L14 case's `expect.lints` may be empty or hold several lints. A P case for loading: `input.rules`, `expect.load`, the codes. A P case for a fact: `input.rules` and `input.fact`, `expect.fact`, the code.
- **`random.json`.** An R1 case, named `R1-` and its seed's number in four digits: `input`: `rules`, `facts`, and, when the run concludes, `why` and `why_not` with one query each; `expect` as in `conformance.json`: `id`, `hash`, `lints` (always empty), `run`, and `why` and `why_not` when asked. Its rule sets' TOML is written with literal strings, so the file holds no escaped quotes.
- **`hash.json`.** An H case: `input.rules`; `expect`: `id`, `hash`, and, for H1 and each set whose hash is not H1's, `normalised`, the value of section 6 whose canonical bytes the hash is of.

## 9. The draft rule sets

Foundation step F1.5 writes the five first-slice decisions of design 9's table, and the decay windows, as rule sets under `rules/`, each `pneuma-rules-<name>/0` on `pneuma-reason/0` (question 3's default). They are drafts: F3.3a to F3.3f finalise each with Python fact builders and vectors under `spikes/vectors/decide/`, and F3.4 compiles them into `pneuma-decide`. The cases here are foundation 5.4's, written as fact fixtures in `crates/pneuma-rules/tests/cases/`. Their letters P and L are not this contract's load and lint cases, and no case table of this contract lists them.

### 9.1 What each set decides

| Set | Facts plain code writes | Conclusions | Stages | Rules, overturn conditions, conflicts, pairs |
|---|---|---|---|---|
| `place` | `default_place`, from the type list; `person_claim` and `model_claim` (inferred, model-writable), each claim a record of its own that names one record; `person_also`, the person's act that sets only "also" entries, a record of its own that names one record; `later_claim`, a later claim on the same record by the same source; `later_also`, a later act of the person's that sets "also" entries, a claim or another such act, after one that sets only them; `retracted`; `closed`, a claim of either source naming a category that is not open, as its address or as an "also" entry, or an act setting an "also" entry that is not; `other_session`, a model's claim of another session's record | `replaced`; `place(record, address, source, claim)`, one per record: the person over a model over the default, and a later claim over its source's earlier one unless the later is retracted, closed or another session's; a claim refused when it is retracted or names a closed category, as its address or an "also" entry, of either source, and a model's when its record is another session's; a model's claim of the default place not placed, yet still replacing the model's earlier claim; `also(record, act, source)`, one per record: the person's act that sets only "also" entries over the claim the place names, the record itself for the default, unless the act is retracted, closed or replaced by a later act of the person's that sets entries | 3 | 7, 5, 2, 3 |
| `evidence` | `quote_match`, `id_match`, `verified`, `copy_match`, `same_path`, `repeat_path`, `tainted`, `not_captured`, `model_written`, `already_counted`, `unmatched_paste` | For each use of record y by reply x, y verifying at x's write, the counted `citation(x, y, how)`, `later_citation(y, x, how)` and `quote_truth(y, x)`, a quote outranking an id; for each matching copy w of reply r by a capture path that has given r no copy before, the counted `witness(r, w)`, one per path; each refusal an overturn condition named for design 9's reason | 1 | 6, 7, 2, 2 |
| `standing` | `supersedes` and `contradicts` (inferred, model-writable); `maker_established`, `tainted`, `thin`; `retracted(s, t)`, the person's retraction of one supersession or contradiction | `supersession_stands` and `contradiction_stands`; `demoted(t)` by a fixed rule, once however many supersessions stand; `disputed(t)` for a Thin target, blocked by `demoted(t)` under the pair conflict `superseded` | 2 | 4, 2, 1, 0 |
| `recall` | For each searched record `in_scope`, `state` (six skip reasons), `matches` and `verified`; for the query `out_of_scope`, `unknown_place` and `unknown_terms` | The counted `eligible` and `hit`, a hit by a fixed rule; each skipped record overturned with its reason; `abstain(reason)`, one per query when no hit survives, the first in the order of the outranking pairs | 3 | 7, 7, 1, 4 |
| `links` | `proposed`; `verified_between`, with the record of the two that quotes or cites the other; `joint_use`, `shared_kind`, `in_force`, `moved`, `tainted`, `model_written`; each pair with the lower record id first (reading 67) | The counted `confirmed(a, b)`, by a verified quote, the person's joint use or a shared kind, unless either record is tainted or the quote is a model-written record's; `retired(a, b)` after a move, unless a confirmation still holds | 1 | 4, 3, 1, 3 |
| `decay` | None | None: the windows as parameters, `thin_rolloff` 1, `disputed_expiry` 2, `fade_every` 7, `fade_out` 3 and `period_secs` 345,600 | 0 | 0, 0, 0, 0 |

Plain code reads each run's held atoms and trace. It labels the place in force with its source, and takes the "also" entries in force from the act that `also` names: a claim, the record's stored default, or the person's act that sets only "also" entries (reading 66); counts the evidence items per factor from the four evidence conclusions (a citation is a link item to x, with a truth item when it quotes; a later citation a link item to y, with a care item when it quotes; a quote's truth a truth item to y; a witness a truth item to r); applies `demoted` and `disputed` to the counted and capped grade (reading 47); returns the hits, each skipped record with the overturn condition that refused it, and `abstain` with every abstain reason whose candidate the run did not overturn; and writes each confirmed or retired link as an event naming its rule, or with why not the missing fact. Parameters no rule reads are data for plain code and part of the hash: the place set's type list, the evidence set's quote limits, day, taint sources and compare and witness normalisations (reading 65), and the decay windows.

### 9.2 Tests

- `crates/pneuma-rules/tests/shipped.rs`. `rules/` holds exactly the six files; each loads, passes the checker, carries `pneuma-rules-<name>/0` and `pneuma-reason/0`, and compiles to its hash. Each of the 140 cases of the five sets with rules holds exactly the atoms it lists, leaves nothing undecided, and gives each of its why-not queries, 138 in all, its answer: each refused candidate's fate with the ids that decided it, or the missing atoms. The cases cover every id of foundation 5.4, and the two counts are pinned. Each set's predicates are pinned with their argument kinds and their origin, model-writable and counted flags, each to its class in design 9, "Inference proposes, determinism confirms", since the checker's guards read the flags and no run does; and each rule's kind, recall's `hit` and the standing set's `demote` fixed and the other 26 default, since no run tells a fixed rule that nothing overturns, blocks or outranks from a default one, and the checker's `overturn-on-fixed` reads the kind. Removing any one of the 71 parts changes the held atoms, undecided records or error of some case; the 17 removals the checker refuses run on their repair (reading 62), and a rule that decides nothing, placed inside an outranking chain of the place or recall set, is found so, and so is an outranking pair that decides nothing, ranking a rule no case fires last in the recall set's abstain order, since its removal's repair leaves the conflict undecided, not dropped; a conflict added on the recall set's `eligible`, and a rule added reading the standing set's `disputed`, each leave a removal whose repair drops a conflict, and each removal is still judged. Each set's rules, overturn conditions, conflicts and outranking pairs, each list alone, and each case's facts, in every order up to 8 items and in 2,000 seeded orders beyond (reading 32's counts; 5 and 64 unoptimised), leave the hash and every case's run, trace and why-not answers as written, and so do 64 seeded orders of every list at once (16 unoptimised). The decay set's parameters are design 5's, and the evidence and place sets' are pinned too: the quote rule's 12 words, 3 other records and day, the three taint sources, the compare and witness normalisations, and the four part lists of the type list (readings 41, 46 and 65). Every pair a links case writes, holds or asks why not of has the lower record id first (reading 67). Each held place of the place cases names a claim of its source that the case's facts hold at its address, or the record itself for the default, and each placed record holds one `also`, naming the place's claim and source or the person's act that sets only "also" entries (reading 66). Each claim and act a place case writes names one record, each `later_claim` joins two claims of one record by one source, and each `later_also` an act to a later claim or act of the person's on its record. Each set's three limits are pinned at reading 52's drafts, since no case comes near them and a limit cut down to what the largest case needs would fail only a larger batch.
- `pneuma-scan rules` takes every set under `rules/` through the loader and the checker ([scan.md](scan.md), section 13).
- The reference engine, run by hand over the same sets and cases at F1.5, gives every held atom, why-not answer and removal the crate gives. F3.3 makes that agreement a vector check.

### 9.3 The cases

- **Place, P1-P9.** As foundation 5.4's table, P6 being P3 with its facts in another order. P3-model has a model's later claim replace its earlier one, and P3-retracted a retracted later claim leave the earlier in force. P5-after-claim and P7-after-claim give P5's and P7's refused claim after a model's claim in force, which stays, and P5-person the person's claim of a closed pair after their own claim in force. P4-model and P4-model-later retract a model's claim, alone and after the model's earlier claim, which is then in force again (reading 64). A place run decides a batch's records and a source may claim more than twice, so P1-two-records holds two records' places, one record's model claim naming the other's default, P3-three three claims of the person with the newest retracted, and P4-alone the person's only claim retracted, which leaves the default. P8-person and P8-person-alone give the person's claim of the default place, over a model's claim and alone; P8-after-claim a model's later claim of the default place, which replaces its earlier one; and P9-default a model's claim of the default place while the person's claim is in force (reading 40). Each case holds the `also` its placed record's entries come from, and twelve set "also" entries by an act of the person's that names no address (reading 66): P2-also has a model's claim in force and the model's later claim replace it and place, and P9-also-default the default in force and a model's later claim place, each beside the person's entries, so the act changes neither address nor source; P2-also-default leaves the record placed by default; P3-also-then-claim, P3-claim-then-also and P3-also-twice give the person's later act, a claim or another such act, the entries, and P3-also-claim-retracted a claim that replaces the act and a later claim, retracted, which replaces nothing, so a retraction stops only its own claim's replacement; P3-also-two-records sets entries on two records, one act each, and a later claim on one replaces its act alone, beside a model's closed claim on the other, which stops no replacement on the first; P4-also retracts the act, and P4-also-later-claim the later claim, which then replaces nothing; P5-also sets an entry of a closed pair, refused, and P5-also-later-claim has a later claim of one, which replaces nothing. P5-also-entry and P5-person-also-entry give a model's claim of Images and the person's later claim of Sound, each with an "also" entry of a closed pair, refused as P5's and P5-person's claims are (reading 57).
- **Evidence, V1-V9.** V1, a verified quote; V1-and-id, a quote and an id of one record, one use by quote; V1-several, a reply quoting two records and another reply quoting one of them, each use counted, so the conflicts' keys hold one use per reply and record and no fewer; V2, an id alone, and V2-unverified, one whose record fails to verify, as V2-unverified-quote's quoted record does; V3 to V8, one refusal each: tainted, not-captured, model-written (a citation by id), already-counted, same-path (beside a witness by another path) and unmatched-paste; V3-id, V4-id, V5-quote and V6-id give the first four refusals the other form of use, since each refuses both; V6-same-batch, two versions of one reply in one batch quoting one record, the later refused as already counted (reading 45); V6-two-records, a reply whose session already counted for one record it quotes and not for the other, which still counts; V6-other-session, a reply of a session that never used the record quotes it in the batch of the person's paste of it, and the use and the paste both count; V6-own-session, a session's first reply to quote its own earlier turn, which counts (reading 45); V7-second-paste and V7-later-paste, a second paste of a reply by one path, in the first paste's batch and in a later one, refused with repeat-path; V7-second-paste-both-ways, a hook-captured reply and two pastes of it in one batch, with every match plain code writes among the three: the capture and the first paste are each other's witness and the second paste is the capture's, since a paste matching a reply captured by another path counts for that reply both ways (design 5), while the capture gains no second witness by the paste path and the two pastes none from each other, so `same-path` refuses a copy of its own reply's path only; V9, a record returned only in `inferred[]` and quoted. A run decides a batch's uses and copies together, and an overturn condition's variable that its target does not bind matches any value (4.2), so V2-two has two replies each use its own record, one by id and one by quote, V2-unverified-beside an id of a record that fails to verify beside another reply's verified quote, V8-id an id of an unmatched paste, whose link stays as V8's does, and V7-beside-uses uses and copies in one batch, among them a use every use refusal applies to: each refusal refuses only its own use or copy, and a copy refusal no use, a use refusal no copy.
- **Standing, W1-W8.** As foundation 5.4 lists them, W7 as W7-before and W7-after the person's acts lift the maker. W2-contradiction gives W2's thin maker a contradiction of a Thin record, which does not stand either. W5-superseded has a Thin target of both a standing supersession and a standing contradiction, and W8-contradiction a tainted maker's contradiction beside a retracted one. W8-one-of-two has a note contradict two Thin records and the person retract one contradiction, which leaves the other standing (reading 63). A recount holds several targets, so W5-two-targets and W6-two-targets put a Thin record nothing contradicts beside a contradicted Thin or Established one, which alone may be disputed, and W5-other-target a standing supersession of one record beside a standing contradiction of another, so the conflict `superseded` keys one target and no fewer.
- **Recall, L1-L8.** L1 to L6, one skip reason each, beside a hit; L7-hit, and L7-hit-unknown-terms and L7-hit-every-reason, where query-level reasons apply and a hit survives, so no reason holds; each L7 abstain reason alone, L7-no-match-verified, an eligible record that verifies and does not match, and L7-all-skipped, where the only matching record is skipped, with L7-all-skipped-collapsed and the rest for each other skip reason; L7-hit-beside-unverified, a hit beside an eligible match that fails to verify, and L7-skipped-beside-eligible, a skipped match beside an eligible record that does not match, since design 7 abstains only when no hit survives and an overturn condition's variable that its target does not bind matches any value (4.2); L7-out-of-scope-every-skip, L7-unknown-place-every-skip, L7-unknown-terms-every-skip and L7-none-verified-every-skip, each abstain reason beside six matching records skipped one for each reason, so a skip refuses only its record's eligibility, never an abstain reason; L8, the six pairs of the first four reasons, and L8-every-reason. No match has an empty body and applies to every query no hit survives, so each L7 case of another reason is also that reason's pair with no match.
- **Links, N1-N7.** N1 and N2; N3-first and N3-second, one tainted record each, and N3-first-joint, N3-second-quote, N3-kind-first and N3-kind-second, so each record's taint refuses each confirmation; N3-model-written, a pair a model-written note's citation alone joins, and N3-model-written-cited, the same pair with a captured reply's quote of the note; N4, with why not naming each missing fact, and N4-unproposed, every confirming fact for a pair nobody proposed, and N4-other-proposed, the same beside two proposed pairs that each share one of its records; N5, and N5-quote, N5-joint-use and N5-kind, a moved pair that one confirmation still holds; N5-unmoved, a link in force whose records did not move, and N5-retired, a move of a pair with no link in force, neither retired; N6, a relink; N7-kind and N7-modes. A run decides an idle-pass batch, and `model-written-citation` reads `?c`, which only `confirm-by-quote` binds, so N2-beside-note and N7-kind-beside-note confirm a pair by joint use and by a shared kind beside an unrelated model-written note, and N6-mixed holds in one batch a model-written note the person attaches with another record, a pair that shares a kind, and a moved link whose second record is the kind pair's, so `confirmed-or-retired` keys the pair and no less.

V6-own-session, V9, W7-before, W7-after and N7-modes give the facts of V1, V1, W2, W1 and N4, and P5-also-entry and P5-person-also-entry those of P5 and P5-person at other addresses: the property each names, a use from the used record's own session, a record only in `inferred[]`, a model-written maker, first-slice places and a closed "also" entry, lies in which facts plain code writes, not in what the set decides from them. Here they cover their ids for the set only; F3.3a, F3.3b, F3.3c and F3.3e's fact builders cover the rest.

### 9.4 Gate A

Foundation 7.2's gate A holds: each first-slice decision is a set that passes the checker, removal and shuffle (9.2); no set has a loop, so no run recurses; and the facts plain code writes are byte and id checks, log order, counts, period arithmetic and the log's own earlier events as of the run's seq, never a status a set decides (readings 38, 45, 47, 58, 60, 66 and 67). `docs/decisions.md` records it, with the seams it leaves for F2.5 and F3.3, and its rechecks after each of the gate's audits.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. Rule ids, predicates and facts are as the vectors write them; `t1` to `t4` are values of the enum `thing`.

### The engine

| Case | Setup | Expected |
|---|---|---|
| X1 | `r1: p <- a`, `r2: q <- a, b`, overturn `o1` of `r1` when `q`; facts `a`, `b` (X1-no-b: `a` only); X1-two: `r1: p <- a`, `r2: q <- a`, `o1` of `r1` when `b`, `o2` of `r2` and `r1` when `c` | `q` held, `p` overturned by `o1` (X1-no-b: `p` held, why not `r2` names `b`); X1-two: a candidate both conditions match is overturned by `o1` and `o2`, and `p(t4)`, `q(t2)` and `q(t4)` are held |
| X2 | default `rb: b <- a`; fixed `rc: c <- b`; X2-class: `rx: x <- a` and `ry: y <- m`, `m <- b`, conflicting, `ry` outranking `rx` | `b` and `c` held, at stages 1 and 2; X2-class: `x` waits for `y`'s stage, so `y` alone is held |
| X3 | `ra: x`, `rb: y`, `rc: z`, each from its own fact, pairwise conflicting; `ra` outranks `rb`, `rb` outranks `rc`; all facts, and three subsets | `x` (transitive completion: `z` outranked by `ra` and `rb`); each subset holds its own winner |
| X4 | `a1`, `a2`, `a3` conclude `pick(t, one)`, `b1`, `b2` `pick(t, two)`, each from its own fact; `a1` outranks `b1`, `a2` outranks `b2` | `pick(t1, one)`, held by all three (team outranking), `b1` and `b2` outranked by `a1` and `a2`; X4-a1-b2 and X4-a3-b1: undecided |
| X5 | `rx: x`, `ry: y`, unranked, `may_be_undecided`; `q_yes: q(yes) <- x`; `q_no: q(no) <- f`; `q_yes` outranks `q_no`; `flag <- undecided:xy` | undecided `x`/`y`; `q(no)` and `flag` held; why not `q_yes` names `x`; X5-a: `x` and `q(yes)`; X5-strict: `unranked-conflict` |
| X6 | `ra: x <- a` outranks `rb: y <- b`; `rd: d <- y` | `x`; neither `y` nor `d`; why not `rd` names `y` |
| X7 | `rw: x`; `rl1: y`; `rl2: y`; `rw` outranks `rl1` only; `may_be_undecided` | undecided, against `rl1` and `rl2`; X7-strict: `unranked-conflict` |
| X8 | fixed `rf: x`; default `rd: y`, conflicting; an overturn condition `o1` on `rd` when `c` | `x`; why not `rd` names `rf`; X8-c, with `c` too: `rd` is overturned, not blocked |
| X9 | an overturn condition targeting a fixed rule | refused: `overturn-on-fixed` |
| X10 | no facts; `rh: h <- m` | why not `rh` names `m(t1)` missing; X10-m: `h` held |
| X11 | a chain of five rules, `max_candidates = 4` (X11-at-limit: 5); X11-join, a body of three atoms, one sharing no variable, forming 16 bindings for one candidate, `max_candidates = 15` (X11-join-at-limit: 16); X11-overturn, an overturn condition whose joins form 9 of the stage's 12 bindings, `max_candidates = 11` (X11-overturn-at-limit: 12); X11-overturn-clash, with two clashing fixed rules, `max_candidates = 13`, and X11-overturn-clash-d, its facts `d(t1)` alone | `limit` `max_candidates` at stage 5; nothing concluded (X11-at-limit: all five held, since a limit met exactly is no error); X11-join and X11-overturn: `limit` at stage 1 (at the limit: `x(t1)` held; `x(t2)` held and both of `x(t1)`'s candidates overturned); X11-overturn-clash: `limit` at stage 1, not `fixed-conflict`; X11-overturn-clash-d: `fixed-conflict` naming `f1` and `f2` |
| X12 | every accepted set above | removing any one part changes some case of its set |
| X13 | an outranking pair, or an overturn target, naming an unknown rule | refused: `unknown-rule` |
| X14 | two rules with one id | refused: `duplicate-id` |
| X15 | `p <- q`, `q <- p` | refused: `loop` on `p` and `q` |
| X16 | a body predicate declared derived that no rule concludes, or not declared | refused: `unknown-predicate` |
| X17 | `warrant(t, open)`, `warrant(t, walk)`, no conflict declared | both held |
| X18 | one set with every fate, and every why and why-not reason | as 5.3 says |
| X19 | one set in two texts; the set with `min_n` moved from 2 to 3 | one id and one hash for the two texts; another hash and other held atoms for the third |
| X20 | an inferred body concluding a counted `item` | refused: `inferred-only-counted`; X20-checked, with a checked atom too, and X20-derived, through a derived predicate resting on a checked one: accepted |
| X21 | two fixed rules conflicting at stage 2, after a stage-1 conclusion; `max_held` and `max_facts` exceeded, and each met exactly | `fixed-conflict` naming both rules; `limit`; nothing concluded; a limit met exactly is no error |
| X22 | `rw: x <- g` (`g` absent), `rl: y <- f`, `rw` outranks `rl` | `y` held; X22-g: `x` held |
| X23 | `at-least` with the integer parameter `min_n = 2`; `below` with the decimal parameter `cap = "9007199254740993"` | exact comparisons, past 2^53; why not names a failing comparison, or `no-joint-match` |
| X24 | one rule concluding `grade(t1, one)` and `grade(t1, two)` under a functional conflict | that key undecided, against the rule itself; no lint |
| X25 | `ra: pick(one)`, `rb: pick(two)`, `rc: pick(three)`; `rc` outranks `rb`; `may_be_undecided` | `rb` outranked by `rc`; `ra` and `rc` undecided, the record naming `rb` too, since `ra` does not beat it; `rc` is against `ra` only |
| X26 | an argument of every kind but `enum`, at its edges (`b0`, `b26-s26-s26`, the seq 2^64), and constants of kinds in a body | each fact read, and the constants matched |
| X27 | a pair conflict `rev` of `x` and `y`, `key_a = [0, 1]`, `key_b = [1, 0]`, `may_be_undecided`; facts `f(t1, t2)` and `g(t2, t1)` (X27-same-order: `g(t1, t2)`); X27-ascending and X27-ascending-same-order: `key_b = [0, 1]`; X27-builtin: a functional conflict `pc` on `w` keyed `[1, 0]`, with `flag(?a, ?b) <- undecided:pc(?a, ?b)` | `rev` undecided over `[t1, t2]` (X27-same-order: both held); X27-ascending holds both, and X27-ascending-same-order leaves them undecided; X27-builtin: `pc` undecided over `[t2, t1]`, and `flag(t2, t1)` held |
| X28 | conflicts written `zc`, `bc`, `ac`, each `may_be_undecided`: `zc` and `bc` at stage 1, `ac` at stage 2, which reads `m` | stage 1's records `bc` then `zc`, stage 2's `ac`; the run's `ac`, `bc`, `zc` |
| X29 | `p(?y) <- link(?x, ?y), link(?y, ?x)` on `link(t1, t2)` and `link(t2, t1)` | `p(t1)` and `p(t2)` held; the trace lists `p(t2)`'s candidate first, by its binding |

### The checker

| Case | Fixture | Lint |
|---|---|---|
| L1 | an undeclared head; a conflict over an undeclared predicate; an unknown built-in; an overturn condition reading a derived predicate no rule concludes | `unknown-predicate` |
| L2 | a rule concluding a checked predicate | `derived-and-given` |
| L3 | `rp: p <- a`, `rq: q <- p`, an overturn condition on `rp` reading `q` | `loop` |
| L4 | a rule and a conflict with one id; one outranking pair twice | `duplicate-id` |
| L5 | an overturn condition targeting an unknown rule | `unknown-rule` |
| L6 | `r1` outranks `r2` and `r2` outranks `r1` | `outranking-cycle` |
| L7 | an overturn condition targeting a fixed rule | `overturn-on-fixed` |
| L8 | `p(?t, ?u) <- a(?t)` | `head-var-unbound` |
| L9 | a counted head from an inferred atom, directly or through a derived predicate | `inferred-only-counted` |
| L10 | an overturn condition reading a model-writable predicate, directly, through a derived one, or through a derived one that a conflict joins to one a fixed rule concludes from a model-writable predicate; one reading a checked atom beside a model-writable one | `overturn-reads-model-writable` |
| L11 | a conflict between `p` and `q <- p`; a conflict naming a checked predicate that `p <- b` does not read | `conflict-across-stages` |
| L12 | two default rules under a conflict, unranked | `unranked-conflict` |
| L13 | three lints at once | in `ALL` order; each left out alone |
| L14 | L14-builtin-conflict, L14-key-constants, L14-key-variable, L14-key-variables, L14-key-same, L14-one-shape, L14-one-shape-ranked, L14-team, L14-pair-sides, L14-pair-arity, L14-overturn-id, L14-outranks-unknown, L14-builtin-rests, L14-builtin-rests-every, L14-given-head-rests, L14-checked-chain, L14-compare-rests, L14-derived-rests-each, L14-given-head-written, L14-written-chain, L14-builtin-written, L14-given-conflict-written, L14-conflict-written-chain, L14-conflict-chain: the edges of 2.3 | the reference's findings, none or several |

### Refusals before a run

| Case | Input | Code |
|---|---|---|
| P1 | an unterminated string; P1-inline-newline, P1-inline-comment, P1-trailing-comma, P1-escape-e, P1-escape-x, P1-time: TOML 1.1's forms; P1-bom, P1-leap-second, P1-year-zero, P1-integer, P1-float, P1-depth, P1-depth-100: the edges where readers part (reading 27) | `not-toml` |
| P2 | a rule with an extra key; P2-depth-32: an extra key holding arrays nested to the limit, which is read | `unknown-member` |
| P3 | a rule without `body` | `missing-member` |
| P4 | a rule kind as an integer; P4-float: a parameter as a TOML float | `wrong-type` |
| P5 | `id = "rules-p/0"` | `bad-id` |
| P6 | `engine = "pneuma-reason/1"` | `wrong-engine` |
| P7 | a rule id with a capital letter; P7-reserved: a predicate named `below`; P7-reserved-pair: a pair conflict's side named `below` | `bad-name` |
| P8 | an argument of kind `enum:colour`, which no enum declares; P8-constant: a constant at that position, which is not also `bad-value` | `bad-kind` |
| P9 | the constant `t9`, which `thing` lacks; an enum list holding it; the address `b0-s1`; P9-empty-enum: an enum with no values | `bad-value` |
| P10 | two predicates named `a` | `duplicate` |
| P11 | `a` with two arguments, of arity 1; P11-comparison: a comparison over a constant; P11-builtin-head: a built-in as a head | `bad-atom` |
| P12 | `?t` as a thing and as a count; a comparison over a thing; a pair conflict keyed on a thing and a count | `kind-mismatch` |
| P13 | a comparison over a variable no atom binds | `unbound-comparison` |
| P14 | a comparison naming no parameter | `unknown-param` |
| P15 | a conflict key past its predicate's arity; P15-lengths: a pair's keys of different lengths; P15-same-sides: a pair with `a` equal to `b`; P15-one-side: one side's key past its arity; P15-past-safe: a key position of 2^53, refused in phase 1 | `bad-key` |
| P16 | a bad id and a wrong engine | both codes |
| P17 | a bad id and an unknown parameter | `bad-id` only (phase 2 does not run) |
| P18 | the fact `zz(t1)` | `unknown-predicate` |
| P19 | the fact `p(t1)`, `p` derived; P19-arity: `p(t1, t2)`, the first code that applies | `not-given` |
| P20 | the fact `a()` | `bad-atom` |
| P21 | the fact `a(t9)`; a record, seq, address, mode and source not of their kinds | `bad-value` |

### Random sets

Each set is drawn from its own seeded stream (readings 18 to 22): 1 to 3 given and 1 to 4 derived predicates, 6 at most, over `enum:thing` (`t1` to `t3`), `enum:choice` (`one`, `two`) and `count` (`0` to `3`); 1 to 8 rules, each derived predicate the head of one at least, fixed about one time in seven; up to 3 overturn conditions; up to 2 conflicts, functional or pair; outranking pairs drawn along a random order of the rules, so none forms a cycle; the parameters `min_n`, an integer, `cap`, a decimal, and `kinds`, an enum list; and up to 10 facts.

| Case | Setup | Expected |
|---|---|---|
| R1 | 2,000 sets, `R1-0000` to `R1-1999`, each with its facts, and one why and one why-not query when its run concludes | each set accepted; its run with held atoms, undecided records and trace, or its error; the why and why-not answers; the same outcome under a reversal of every list and two seeded shuffles |

What the 2,000 cases hold, which the generator asserts exactly:

| Outcome | Count |
|---|---|
| runs that conclude | 1,851 |
| runs ending in `fixed-conflict` | 48 |
| runs ending in `limit` `max_facts` | 34 |
| runs ending in `limit` `max_candidates` | 28 |
| runs ending in `limit` `max_held` | 39 |
| runs that meet a limit exactly | 141 |
| runs with an undecided record | 165 |
| runs with 1 stage | 941 |
| runs with 2 stages | 802 |
| runs with 3 stages | 108 |
| candidates held | 9,381 |
| candidates overturned | 2,137 |
| candidates blocked | 504 |
| candidates outranked | 527 |
| candidates undecided | 1,019 |
| candidates reading a built-in | 92 |
| candidates comparing with `at-least` | 633 |
| candidates comparing with `below` | 489 |
| why given | 595 |
| why held | 646 |
| why undecided | 41 |
| why null | 569 |
| why not `held` | 612 |
| why not `refused` | 249 |
| why not `missing` | 961 |
| why not `no-joint-match` | 29 |

### The hash

H1's set is written as plain text: inline tables, one entry of an array per line, members in a fixed order, basic strings and decimal integers. H2 to H7 vary five aspects of that text from seeded streams (reading 23):

- **order**: the top-level sections, and the entries of each array of tables;
- **keys**: the keys of every table and inline table;
- **space**: spacing around `=` and `,`, indentation, blank lines and comments;
- **forms**: an array of tables as `[[rule]]` tables, as inline tables one per line, or on one line; `enums`, `params` and `limits` as inline tables, tables or dotted keys, and an enum list as an inline table, a sub-table or dotted keys; bare and quoted keys; basic, literal, multi-line and escaped strings; signed, hexadecimal, octal, binary and underscored integers; absent flags written out as `false`;
- **lists**: the order of enum values, enum-list values, bodies and targets.

Every text is TOML 1.0 (reading 16).

| Case | Text | Hash |
|---|---|---|
| H1 | one set with every part: given and derived predicates with both flags, fixed and default rules, both comparisons, a built-in, overturn conditions with one and two targets, functional and pair conflicts, outranking pairs, limits, and five parameters: the integers `min_n = 2` and `spare = -70`, the decimals `cap = "9007199254740993"` and `floor = "12"`, and the enum list `kinds` | its own, with its normalised value |
| H2 | H1's sections and entries in other orders; four seeds | H1's |
| H3 | H1's keys in other orders; four seeds | H1's |
| H4 | other spacing, indentation, blank lines and comments; four seeds | H1's |
| H5 | other TOML forms; six seeds | H1's |
| H6 | enum values, enum-list values, bodies and targets in other orders; four seeds | H1's |
| H7 | every aspect at once; 16 seeds written, of 256 the generator checks | H1's |
| H8 | the integers: `min_n` as `+2`, `0x2`, `0o2` and `0b10`, `spare` as `-7_0`; then `min_n` as 3 and as 1, `spare` as 70 and as -69 | H1's for the first five; another for each change |
| H9 | the decimal `cap` as a literal string, with an escaped digit, and as multi-line basic and literal strings; then moved by one either way, past 2^53 | H1's for the first four; another for each change |
| H10 | the enum list `kinds` with its values in another order, its keys in another order, as a sub-table and as dotted keys; then with a value added, one removed, one replaced, and another enum | H1's for the first four; another for each change |
| H11 | `min_n` as the decimal `"2"`; `floor` as the integer 12 | another each |
| H12 | a parameter added, removed or renamed | another each |
| H13 | the id, a rule's kind, a body, a head, `may_be_undecided`, a conflict's key, that key widened to two positions and those two swapped, an outranking pair reversed, an overturn condition's targets, a `counted` flag, a limit and an enum's values, each changed | another each |
| H14 | the same meaning in other data: a rule's variables renamed; a pair conflict's `a` and `b` swapped | another each (reading 24) |

## Claims

The expected outcomes of foundation 5.2's table, recomputed by the generator.

| Claim (foundation 5.2) | Recomputed | Verdict |
|---|---|---|
| X1: `q` held; `p` overturned | `q(t1)` held; `r1`'s candidate overturned by `o1` | Confirmed, with `q` reading `b` too so that removing `r1` shows (X12) |
| X2: `b` and `c` held (stages) | both held, at stages 1 and 2 | Confirmed |
| X3: `x` (transitive completion) | `x(t1)`; `z` outranked by `ra` and `rb` | Confirmed |
| X4: `x` (team outranking) | `pick(t1, one)`, by `a1`, `a2` and `a3` | Confirmed |
| X5: undecided x/y; `q_no` held | undecided `xy` over `t1`; `q(t1, no)` and `flag(t1)` held | Confirmed |
| X6: `x`; neither `y` nor `d` | `x(t1)` alone | Confirmed |
| X7: undecided | undecided `xy` over `t1`, rules `rl1`, `rl2`, `rw` | Confirmed |
| X8: `x`; why-not for `D` names `F` | `x(t1)`; `rd` blocked by `rf` | Confirmed |
| X9, X13-X16, X20: refused | each refused with the lint above | Confirmed |
| X10: why-not names `m` missing | `missing: [m(t1)]` | Confirmed |
| X11: `Limit` error; nothing concluded | `limit` `max_candidates` at stage 5; no run | Confirmed |
| X12: removing any one part changes some case | true for every part of the 38 accepted sets | Confirmed |
| X17: both held | `warrant(t1, open)`, `warrant(t1, walk)` | Confirmed |
| X18: why-not comes from the trace | every reason from the trace's candidates and fates | Confirmed |
| X19: one decision called from two callers gives one rule-set id and hash in both events | the text half: one id and hash for two texts of one set, another hash after a parameter change | Confirmed for the text half only; the two callers and their events are F3.4's (reading 55) |
| X21: error; nothing concluded | `fixed-conflict` naming `f1` and `f2` at stage 2 | Confirmed |
| X22: `y` held | `y(t1)` | Confirmed |
| X5 and X7 without `may_be_undecided` are refused | `unranked-conflict` on `xy` for both | Confirmed |
| `random.json`: 2,000 seeded small rule sets (up to 6 predicates, 8 rules, 3 overturn conditions, acyclic outranking, 10 facts) with held atoms, undecided and trace | 2,000 cases, each within the bounds and accepted, the same bytes from two runs in two processes; every fate, both run errors, every limit failing and met exactly, undecided records and built-ins among them | Confirmed |
| `hash.json`: one set in shuffled TOML gives one hash, and any parameter change another | 51 texts of H1's set give its hash, and 256 more are checked; 15 parameter changes and 15 other changes give 30 other hashes, each its own | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/reason/` follows the envelope in [README.md](README.md), with the inputs and expectations of section 8.
- **Error codes.** No case uses the envelope's `error` member: refusals are expectations (`load`, `fact`, `lints`, `run.error`), since a load can hold several codes and a run error carries its stage. The enums are `LoadCode::ALL` (1.5, the codes a `LoadError` holds), `Lint::ALL` (2.2), `FactError::ALL` (4.1), `RunError::ALL` (`limit`, `fixed-conflict`), `Limit::ALL` (`max_facts`, `max_candidates`, `max_held`), `Fate::ALL` (4.6) and `WhyNot::ALL` (5.2), each in the order written here. The generator's `--check` holds the reference's tuples, and `tests/vectors.rs` the crate's `ALL`, to the tables of 1.5, 2.2, 4.1 and 5.2.
- **Decimal members.** None beyond the envelope's. Atom arguments are strings by construction; `stage` is a small structural integer.
- **Byte for byte.** The hash, as `sha256:<hex>`, must match exactly. The rest is compared as parsed values, in the order written: every list in an expectation is sorted as this contract says, so order is part of the comparison. `hash.json`'s `normalised` is compared as a parsed value too; its canonical bytes are what the hash is of. `random.json` is compared byte for byte as well: the file written again with the crate's answers, in the layout of `tools/ref/canon.py`'s `layout`, is the committed file (reading 35).
- **Carried as text.** A rule set is TOML text, as a list of lines, each printable ASCII or a `utf8_hex` carrier, so a reader loads the same bytes the generator did.

## Ablation

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| each lint | `Lint::ALL` | `check_without` | its L case, whose set then passes the checker |
| each rule, overturn condition, conflict and outranking pair of a vector set | the set's parts | `RuleSet::without` | some case of its set (X12) |
| each limit | `Limit::ALL` | the set's limit raised to 2^53 - 1 | X11 (`max_candidates`), X21-held (`max_held`), X21-facts (`max_facts`) |
| the fixed-conflict error | `RunError::ALL` | none: a refusal, not a rule | X21 |

## Mutants

### Hand list

Changes that removal cannot make, each with the case that must fail (foundation 2.5 and 5.2). The generator asserts each one changes its case's outcome in the reference. F1.4 adds them to `tools/hand_mutants.toml` against the crate's tests: each changes one line of its case's rule text in `conformance.json`, reached through `after`, the case's `"name"` line, since the line repeats in the other cases of its set ([ci.md](ci.md), reading 41).

| File | Text | Replacement | Case that must fail | Test |
|---|---|---|---|---|
| X5's set | `q_no`'s `kind = "default"` | `kind = "fixed"` (a default rule made fixed) | X5-a | `runs`, `x5_a_decides_as_written` |
| X3's set | `{ higher = "ra", lower = "rb" }` | `{ higher = "rb", lower = "ra" }` (an outranking pair reversed) | X3 | `runs`, `x3_decides_as_written` |
| X24's set | `key = [0]` | `key = [0, 1]` (a conflict key widened) | X24 | `runs`, `x24_decides_as_written` |
| X23's set | `min_n = 2` | `min_n = 3` (a parameter moved by one) | X23 | `runs`, `x23_decides_as_written` |

Each test runs its case and compares its lints, and its held atoms and undecided records or its error, with the file's, leaving out the id and hash that any change of text moves (reading 36). All four are killed, each by what its rules decide: X5-a then holds `q(t1, no)` where it held `q(t1, yes)`; X3's reversed pair leaves `ra` and `rc` unranked under `xz`, which the checker refuses with `unranked-conflict`; X24 holds both grades of `t1`, which were undecided; X23 no longer holds `enough(t2, 2)`.

The checker adds one that cargo-mutants cannot make, since it deletes no statement: in the conflict clause of the least fixpoint of what a model can write, `grown = true;` dropped, so that a pass growing the set through a conflict alone ends the fixpoint. `vectors.rs`'s `every_lint_fixture_gives_its_lints_and_passes_without_them` fails at L14-conflict-written-chain, which then gives no lint; the generator fails the same fixture when the reference drops its `changed = True` there.

Four more change one line of the checker's two least fixpoints, and every crate test passed each until its fixture landed: no fixture read a built-in whose conflict a model's fact decides, or held a comparison on a counted path, a built-in on a conflict whose predicates only partly rest, or a derived predicate with both a checked and an inferred rule. They are a built-in that is never what a model can write, which L14-builtin-written then fails, giving no lint; a comparison that rests on checked facts (L14-compare-rests); a built-in that rests when some predicate of its conflict does, not every one (L14-builtin-rests-every); and a derived predicate that rests when some rule concluding it reads a resting atom, not each (L14-derived-rests-each). Each is an entry in `tools/hand_mutants.toml` against `every_lint_fixture_gives_its_lints_and_passes_without_them`, and all four are killed. The same changes to the reference fail the generator at the same fixtures; before them, the first passed the generator's check and the other three moved only the random tally.

One more, from the gate's fifth audit, changes a line of the checker that every crate test passed: an overturn condition reads what a model can write only when every atom of its body does. No fixture joined a checked atom to a model-writable one in an overturn condition, and L10-mixed now does, giving no lint under the change. It is an entry against the same test, and it is killed. The same change to the reference fails the generator at the same fixture; before it, it failed only the random tally and the reference's unit tests.

The draft sets under `rules/` add their own (AGENTS.md: a change to rule text adds the mutant its tests must kill). Each changes one line of a set, and `shipped.rs`'s `each_case_holds_what_the_design_says` must fail, or, for a parameter or a limit, the pin that holds it. Removal cannot make these changes: the first four, `hit` made default and the place set's `also` pair reversed and `one-also` widened are foundation 2.5's kinds, and the rest drop a body atom, add or drop a target, rename a variable or a predicate so that an atom joins otherwise, or narrow a conflict's key, each of which a case pins (9.3), or drop a normalisation step or cut a limit, which the pins hold. The reference, run by hand on each, fails the same cases.

| Set | Change | Case that fails |
|---|---|---|
| `place` | `by-default` made fixed | 25 of the place cases, P1 among them: the default stands against every claim |
| `place` | `one-place`'s key `[0]` widened to `[0, 1]` | 24 of them, each record holding a place per address |
| `place` | `later-replaces` dropped from `closed`'s targets | P5-after-claim, P5-person and P5-person-also-entry |
| `place` | `by-model` dropped from `retracted`'s targets | P4-model and P4-model-later |
| `place` | `one-place`'s key narrowed to `[]` | P1-two-records and P3-also-two-records, one place per batch |
| `place` | `same-as-default` reading `default_place(?b, ?a)`, any record's default | P1-two-records |
| `place` | `by-person` added to `same-as-default`'s targets | P8-person and P8-person-alone |
| `place` | `by-default` added to `retracted`'s targets | P4-alone, P4-model and P4-also-later-claim |
| `place` | `by-default` added to `replaced`'s targets | P8-after-claim, P3-also-twice and P3-also-two-records |
| `place` | `later-replaces` reading `later_claim(?e, ?z)`, so that any retraction stops every replacement | P3-three |
| `place` | `also-by-person` over `also-of-place` reversed, so that a claim's "also" entries win over the person's act | the eight cases whose act is in force, P2-also and P9-also-default among them |
| `place` | `one-also`'s key `[0]` widened to `[0, 1]` | the same eight, each record holding the entries of every act |
| `place` | `one-also`'s key narrowed to `[]` | P1-two-records and P3-also-two-records, one act's entries per batch |
| `place` | `also-by-person` dropped from `replaced`'s targets | P3-also-then-claim, P3-also-twice, P3-also-claim-retracted and P3-also-two-records |
| `place` | `also-by-person` dropped from `retracted`'s targets | P4-also |
| `place` | `later-also-replaces` dropped from `retracted`'s targets | P4-also-later-claim |
| `place` | `also-by-person` dropped from `closed`'s targets | P5-also |
| `place` | `later-also-replaces` dropped from `closed`'s targets | P5-also-later-claim |
| `place` | `later-also-replaces` reading `later_claim(?e, ?c)`, so that the person's later claim leaves an act's entries in force | P3-also-then-claim, P3-also-twice, P3-also-claim-retracted, P3-also-two-records, P4-also-later-claim, P5-also-later-claim and P7-after-claim |
| `place` | `later-also-replaces` reading `later_also(?e, ?z)`, so that any retraction or closed claim stops every act's replacement | P3-also-claim-retracted and P3-also-two-records |
| `evidence` | `min_words` 12 moved to 13 | the parameters' pin |
| `evidence` | `trim-u0020-lf` dropped from `witness_norm` | the parameters' pin |
| `evidence` | `max_candidates` cut to 26, what V7-beside-uses forms | the limits' pin, `each_set_s_limits_are_the_contract_s_drafts` |
| `evidence` | `cite-by-quote` over `cite-by-id` reversed | V1-and-id, the id outranking the quote |
| `evidence` | `verified(y)` dropped from `cite-by-quote`, and from `quote-adds-truth` | V2-unverified-quote |
| `evidence` | `already-counted` reading `already_counted(?r, ?x)`, any record's | V6-two-records |
| `evidence` | `cite-by-id` reading `id_match(?x, ?z)`, so that an id cites every verified record | V2-two, V2-unverified-beside and V7-beside-uses |
| `evidence` | `used-by-id` added to `unmatched-paste`'s targets | V8-id |
| `evidence` | `used-by-quote` and `quote-adds-truth` added to `same-path`'s targets | V7-beside-uses |
| `evidence` | `copy-witnesses` added to `already-counted`'s targets | V7-beside-uses |
| `evidence` | `same-path` reading `same_path(?s, ?w)`, so that a copy by any reply's own path is no witness | V7-second-paste-both-ways |
| `standing` | `maker_established` dropped from `supersession-stands`, and from `contradiction-stands` | W2 and W7-before, and W2-contradiction |
| `standing` | `retracted` reading `retracted(?s, ?z)`, so that one retraction drops all its maker's | W8-one-of-two |
| `standing` | `mark-disputed` reading `contradiction_stands(?s, ?z)`, so that any standing contradiction marks every Thin record | W5-two-targets, W6-two-targets and W8-one-of-two |
| `standing` | `superseded`'s keys narrowed to `[]` | W5-other-target |
| `recall` | `matches` dropped from `hit` | L7-no-match-verified and L7-skipped-beside-eligible |
| `recall` | `has-hit` reading `hit(?r)`, which binds the candidate's record | L7-hit-beside-unverified |
| `recall` | `abstain-none-verified` reading `eligible(?z)`, any eligible record | L7-skipped-beside-eligible and L7-hit-beside-unverified |
| `recall` | `abstain-no-match` added to `collapsed`'s targets | L7-all-skipped-collapsed |
| `recall` | `abstain-unknown-terms` added to `erased`'s targets | L7-unknown-terms-every-skip |
| `recall` | `hit` made default | the rule kinds' pin, `each_rule_is_of_the_kind_the_design_names` |
| `links` | `proposed` dropped from each of the three confirming rules | N4-unproposed and N4-other-proposed |
| `links` | `moved` dropped from `retire-after-move` | N5-unmoved |
| `links` | `confirm-by-joint-use` added to `model-written-citation`'s targets | N2-beside-note and N6-mixed |
| `links` | `retire-after-move` added to `model-written-citation`'s targets | N6-mixed |
| `links` | `confirm-by-joint-use` reading `proposed(?z, ?b)`, and `confirm-by-shared-kind` reading `proposed(?a, ?z)` | N4-other-proposed |
| `links` | `confirmed-or-retired`'s keys narrowed to `[1]` | N6-mixed |

The table's 47 rows make 52 entries in `tools/hand_mutants.toml`, since a row that changes two or three rules is an entry for each. All 52 are killed. The reference fails the cases each row names on all but the two parameters, the limit and `hit` made default, which only the parameters', limits' and rule kinds' pins see.

One more changes `shipped.rs`'s repair of a refused removal (reading 62): a conflict left unranked dropped, not let stay undecided. Every other test passes it, since the planted dead rules are removed through the kept outranking; `an_outranking_pair_that_decides_nothing_fails_removal` fails, its dead pair then judged live.

### cargo-mutants

`cargo mutants -p pneuma-rules` with `.cargo/mutants.toml`, before the crate lands. F1.1a has no Rust. F1.2 ran it over the whole crate. The first run missed 81 mutants and timed out on 16. The timeouts were loops that a mutant could keep from ending: the TOML lexer's cursor, the checker's two least fixpoints and its union-find. Each now walks a bounded range, so a mutant can make it wrong but not endless. The survivors were killed by L14, the new P variants, the lexer's and the parameter's unit tests and `tests/api.rs`. In the second run one mutant survived. It made a pair of rules that one outranks directly pass only if their teams are ranked too, which differs only for two rules of one shape. L14-one-shape-ranked kills it, and a rerun over `check.rs` caught every mutant of that file. The table counts the second run, with that mutant caught. F1.3 and F1.4 run it again over what they add, and F1.4 records the crate's result after its own run.

F1.3 ran it over the lines it changes, with `--in-diff` against F1.2's commit, as the mutants workflow runs a pull request. The first run tested 171 mutants and missed 7, with no timeout. Two changed the stage loop's early exit, which only saved passes: the loop's bound settles every stage anyway, so the loop now runs every pass and has no exit to change. One read a negative integer parameter's test `< 0` as `<= 0`, which no count can tell apart; the parameter is now read as an unsigned integer or not at all. The other four, a rule kind's spelling and the guards of `Conflict::key_of`, are killed by `tests/api.rs`. The second run, over the same lines as they now stand, missed none.

F1.4 ran it over the whole crate, as the mutants workflow runs every crate each night, in two round-robin shards. F1.4 changes none of the crate's sources, only its tests, so every mutant met `tests/random.rs`, `tests/props.rs` and the hand list's cases in `tests/runs.rs` beside the earlier tests, unoptimised, with the counts of reading 34. It tested 753 mutants and excluded none. It missed none and none timed out; the 79 unviable ones do not compile. The last row is the crate's result after F1.4.

The F1 review's fixes ran it with `--in-diff` over the lines they change in `src/` since F1.5: the readable index and its probe, the depth-first join and its count, the overturn joins and the grouping of heads by conflict and key. It tested 54 mutants and missed none, with no timeout. A probe that kept its own index into the atoms could be made to loop forever, so it walks slice iterators instead; and its unit test pins the group it picks, so a mutant that picks a larger group, which changes no outcome, fails there.

The gate A audit's fixes ran it with `--in-diff` over the lines they change in `src/` since F1's review: the conflict clause of the model-writable fixpoint and its bound. It tested 7 mutants. The first run missed one, which let a conflict pass a model's write to a given predicate; a conflict naming a given predicate is refused anyway, so only an overturn condition reading that predicate could tell, and L14-given-conflict-written now does. The second run missed none, with no timeout.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-rules` (F1.2) | 591 | 0 | 533 | 58 | 0 | 0 |
| `pneuma-rules` (F1.3, the lines it changes) | 163 | 0 | 141 | 22 | 0 | 0 |
| `pneuma-rules` (F1.4, the whole crate) | 753 | 0 | 674 | 79 | 0 | 0 |
| `pneuma-rules` (F1 review fixes, the lines they change) | 54 | 0 | 50 | 4 | 0 | 0 |
| `pneuma-rules` (gate A audit fixes, the lines they change) | 7 | 0 | 6 | 1 | 0 | 0 |

## How this was checked

- The generator asserts every case's claims, the shuffle and reversal of every list (64 seeded shuffles per case), X12 over every accepted set, the hand mutants, each lint fixture alone and with its lint left out, and each L14 set's findings under a reversal and a shuffle; for R1, each set's bounds, its outcome under a reversal and two shuffles, and the tally above; for H1-H14, which texts share H1's hash, that each other hash is its own, and that eight texts of each changed set with every aspect varied give its hash. It runs in about 20 seconds; `random.json` is about 15 MB.
- `tools/ref/tests/test_reason.py` runs the generator twice, in two processes with other `PYTHONHASHSEED` values, each on its own copy of `tools/`, and compares every file byte for byte with the other run and with the committed file. It also checks R1's bounds, shapes and tally against this contract, H1-H14's hashes and normalised values, that a variant with another hash, a variant that is H1's text and a change that keeps H1's hash each fail the build, and that each aspect alone gives another text of one set.
- `tools/ref/tests/test_reason.py` checks that `--check` fails when an X case or an L case of this contract has no vector case, when 2.2 lists a lint with no L fixture or renames one, and when an enum table is reordered or lost, that the build fails when a claim or a lint fixture is lost, and the engine's units: phases, completion, removal, shuffles, limits and why-not.
- Nothing is checked against CER here; `pneuma-decide` checks the hash against CER's `canon::digest` (foundation 3.3).
- F1.2's tests, `crates/pneuma-rules/tests/vectors.rs`, load every set of `lints.json`, `conformance.json` and `hash.json` and compare its load codes, id, hash, normalised value, lints, parts and each part's removal with the file; give every P fact case's fact and compare its code; leave out each lint of `Lint::ALL` and find a fixture that then passes; and refuse a float parameter in TOML and in JSON. `tests/api.rs` reads one set back through every accessor, `Compiled` and `Facts` included. Unit tests cover the spellings, the TOML edges of reading 27 and the lexer that finds them, the RFC 8785 bytes, the parts' names and the parameter's refusals.
- F1.3's tests, `crates/pneuma-rules/tests/runs.rs`, run every X case's set on its facts and compare the run or its error, and every why and why-not answer, with `conformance.json`, and X12's removals' held atoms and undecided records or errors with theirs. They check that every fate, every why-not reason and both run errors appear; that X11, X21, X21-held and X21-facts fail with their limit or clash and give no run; that raising each limit to 2^53 - 1 lets its case conclude ("Ablation"); that every candidate a why or why-not answer names is an entry of the trace; that each stage of the trace is a stage of the set, with only earlier stages read (3.1); and every case under the orders of reading 32. Unit tests in `src/run.rs` cover comparisons at every size, matching, the index's probe, the bindings a join forms and where it stops, the grouping of heads by conflict and key, instantiating, the limit test and the codes; those in `src/why.rs` edit a run's trace and see why and why not follow it (reading 31); `tests/api.rs` adds each side's key of a conflict and the spellings of kinds and limits. The file takes about 2 seconds unoptimised and 12 optimised.
- F1.4's tests: `tests/random.rs` gives every R1 case's answer equal to the file's, member for member, writes the file again from the crate's answers byte for byte as committed, reads and writes the file unchanged to the same bytes, and counts the crate's answers to the table of "Random sets", the built-in and comparison rows included. `tests/props.rs` checks the three properties of 4.8 in the release build on every set of `random.json`, 1,851 runs that conclude and 34,981 runs with a pair added, comparing 107,871 held atoms at stages that read as they did, and on 1,024 drawn sets, about 23,000 runs with a pair added (proptest seeds each run afresh); unoptimised, on every sixteenth set of `random.json` and 32 drawn sets. It runs both sets of 4.8's "Where the second stops", which the reference, run by hand on the same texts, answers alike, and hands each check a broken trace. The release build takes about 12 seconds for the properties and 1 for `random.json`; the unoptimised build about 5 and 5. `python3 tools/hand_mutants.py` kills the four hand mutants; a check outside the runner put each change into the file and found only its named case changed.
- F1.5's tests, `crates/pneuma-rules/tests/shipped.rs`, take the six sets under `rules/` through the checker, their 140 hand-written cases, the removal of each of their 71 parts, a refused removal on its repair, and every order of section 9.2, and `pneuma-scan rules` takes them through the checker; the reference engine, run by hand over the same files, agrees on every case and removal, each refused removal repaired as there. The release build takes about 21 seconds for the file, the unoptimised build about 2.

## Readings

Where the design and the foundation are unclear or silent, and the reading taken.

1. **Rule-engine semantics.** Foundation 12, question 6. Reading: team outranking; ambiguity blocking with a readable `undecided`; outranking completed transitively by the engine; no negation and no recursion; no arithmetic beyond comparing a count with a parameter. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
2. **Derived predicates are declared.** Foundation 3.3 gives `origin` as `checked | inferred`, but a rule's head needs argument kinds too. Reading: a third origin, `derived`, for predicates rules conclude; `checked` and `inferred` predicates are given, and `derived-and-given` refuses a rule concluding one.
3. **Counted conclusions.** Design 9 names them (an evidence item, a confirmed link, a hit, eligibility, a band, an opening) but no format marks them. Reading: `counted = true` on a derived predicate.
4. **"All inferred".** Foundation 3.3's `inferred-only-counted` refuses "a rule whose body is all `inferred`". Reading: a body none of whose atoms rests on checked facts (2.1), so an inferred fact cannot reach a counted conclusion through a derived predicate either (L9-derived). A comparison rests on nothing (L14-compare-rests); a built-in rests only when every predicate of its conflict does (L14-builtin-rests-every); and a derived predicate only when each rule concluding it reads an atom that does, so one rule on a checked fact beside another on an inferred one is not enough (L14-derived-rests-each). A checked atom that shares no variable with the head, as in `hit(?r) <- neighbour(?r), in_scope(?any)`, still meets the letter of design 9 and passes. Asking that every head variable be bound by an atom resting on checked facts would refuse that slip, but it changes what rests on checked facts, and 15 of the 2,000 random sets would be refused and drawn again; no shipped set reads an inferred fact on a counted path, and each shipped counted rule would pass it. It waits for the first set that does.
5. **What a model can write.** `model_writable` marks given predicates; a derived predicate is model-writable when a rule concluding it reads one (L10-derived), and a built-in when its conflict names one, so an overturn condition may not read `undecided:<c>` for a conflict a model's fact decides, directly or through a derived predicate (L14-builtin-written). A derived predicate is model-writable too when a conflict, directly or through a chain of conflicts, joins it to one a model can write: a fixed rule concluding `q` from a model's fact can block an atom of `p` under a pair conflict and so let a rival atom of `p` be held, and an overturn condition reading `p` would then be tripped by the model's fact (L10-conflict), against design 9's "overturn conditions read only evidence a model cannot write". The built-in's clause already treated a conflict as passing a model's influence on; this clause does the same for the predicates the conflict decides. Like the rest of the set it over-approximates: three of the random sets drawn before it, R1-0883, R1-1503 and R1-1994, were refused by it and drawn again, one of them harmlessly, since an outranking pair keeps the model's fact from deciding anything there. No shipped set is touched: the place set's only conflict is on `place`, which no overturn condition reads, and the links set's pair conflict joins no predicate a model can write.
6. **Enum-list parameters.** Foundation 3.3 allows them but gives rules no way to read them. Reading: they are hashed data for plain code (1.3); rules read only integer and decimal parameters, in comparisons.
7. **Comparisons.** Reading: `at-least` is "at least" and `below` "less than"; both compare exact integers of any size, so a decimal parameter past 2^53 compares exactly (X23).
8. **Outranked or undecided.** Foundation 3.3 says when a head is held and that conflicting heads none of which is held are undecided. Reading: a head beaten by a rival's whole team is outranked, and only a head no rival dominates is undecided (4.3), so a chain such as X3 records no undecided.
9. **What the checker's `unranked-conflict` covers.** Foundation 5.2's X4 is accepted although `a1` and `b2` are unranked. Reading: the lint compares teams as declared (2.1); a run in which only part of a team fires can still leave a key undecided (X4-a1-b2), and a rule giving two conflicting heads is not a pair of rules (X24).
10. **Stage numbers.** Reading: every declared derived predicate has a stage, and the trace has an entry for every stage from 1 to the highest, empty ones included.
11. **Limits.** Foundation 3.3 names the limits but not what they count. Reading: totals over the run, exceeded when greater, in the order of 4.5; distinct facts only; `max_candidates` counts the bindings joins form, which bound the work of a run's joins, though not of its fate step (reading 54).
12. **Removing a rule.** Reading: its outranking pairs and its place in overturn targets go with it, and an overturn condition left with no target goes too, so removing a rule never leaves an `unknown-rule` finding behind (7).
13. **One space of ids.** Foundation 3.3's `duplicate-id` covers "two rules, overturn conditions or conflicts with one id". Reading: the three share one space of ids, so a rule and a conflict may not share one (L4), and a repeated outranking pair is a duplicate too.
14. **Why for an undecided key.** Reading: `why` of the built-in atom returns its record, so a later stage's conclusion that reads it can be traced back (X5).
15. **Why not with unbound variables.** Reading: a missing atom keeps the variables the head does not bind (X18's `link(t3, ?u)`), and a comparison is judged only when the head binds its variable (X23).
16. **The format's text form.** Reading: any TOML 1.0 text with the data of 1.1 over which no two readers part (reading 27); the vectors use inline tables for brevity, and X19 shows the table form gives the same set. TOML 1.1's additions are refused, not merely unused, so `tomllib` and the crate read the same texts.
17. **Adding an outranking pair.** Foundation 5.2's property says adding a pair never turns a held atom undecided. It holds at each stage whose candidates, and the overturn conditions that match them, the pair leaves as they were, since the held test only gains pairs there, but not at a stage whose candidates change: with `x` and `y` undecided, `q(no) <- f` is held; ranking `x`'s rule over `y`'s holds `x`, which lets `q(yes) <- x` fire at the next stage, and if `q(yes)` and `q(no)` are unranked under a conflict with `may_be_undecided`, `q(no)` is now undecided. Nor at a stage whose candidates stay but are overturned otherwise: F1.4 found that with `q(yes) <- f` and `q(no) <- f`, and an overturn condition on `q(no)` reading `undecided:xy`, `q(yes)` is held; the pair removes the undecided key, the condition stops matching, and `q(yes)` is undecided against `q(no)`, with the same candidates as before. Reading: the property is claimed for the stages whose candidates, and which of them overturn conditions match, the pair leaves as they were; there every held atom stays held, and F1.4 tests it there (4.8).

18. **What a random set is.** Foundation 5.2 gives the bounds of a random set (up to 6 predicates, 8 rules, 3 overturn conditions, random acyclic outranking, 10 facts) but not how one is drawn. Reading: each bound is a maximum, drawn per set as "Random sets" says. Derived predicates take levels, and a rule or overturn condition reads only given predicates and lower levels, so no set has a loop; a pair conflict joins two predicates of one level. Facts are drawn with repeats, and a repeat stays in the input as one fact (4.1).
19. **Only accepted sets.** Reading: every R1 set is accepted, since a refused set has no run, and the L and P cases cover refusals. A conflict the checker finds unranked is marked `may_be_undecided`; a set with any other finding is drawn again from the same stream.
20. **Limits in random sets.** Reading: about one set in eight has one limit, drawn, set to the total its run reaches or one less, so each limit both fails and is met exactly; the others have limits no set reaches (100 facts, 1,000 candidates, 1,000 held).
21. **Queries in random sets.** The plan names held atoms, undecided and trace. Reading: each run that concludes also carries one why query, for one of its facts, held atoms or undecided keys or for a derived atom it may not hold, and one why-not query, for one of its rules and a head that rule has a candidate for or could have; both are views of the trace (section 5) and cost little.
22. **The streams.** Reading: each set is drawn from Python's `random.Random` seeded with the text `20261206-random-<n>`, and its shuffles from `20261206-random-<n>-order`. The streams belong to the generator, not to this contract: a second implementation reads the sets from the file and never draws them.
23. **"Shuffled TOML" and "any parameter change".** Reading: a text varies in the five aspects of "The hash", one at a time and all at once; a parameter change is each form's value moved by one, an integer's sign flipped, a value added to, removed from or replaced in an enum list, another enum, another of the three forms, and a parameter added, removed or renamed.
24. **The hash reads the data as written.** Section 6 sorts the lists whose order carries no meaning, and nothing else. Reading: renaming a rule's variables, or writing a pair conflict's `a` and `b` the other way round, gives another hash though the set means the same (H14). Any change of meaning changes the hash; not every change of the hash is one of meaning.
25. **The normalised value in the vectors.** Reading: `hash.json` carries the normalised value of H1 and of each set whose hash is not H1's, so a second implementation can compare its value before its bytes; a text of H1's set carries its hash alone.
26. **The size of `random.json`.** Foundation 2.2 lets a huge table be committed as a digest and counts. Reading: `random.json` holds every case in full, about 15 MB in the shared layout, since F1.4 compares held atoms, undecided records and traces case by case, and a digest would not show where two engines part.
27. **Where TOML readers part.** Foundation 3.3 asks for a TOML format and a hash that ignores formatting, and the reference and the crate must accept the same texts. The crate's `toml` reads TOML 1.1, and TOML 1.0 readers part at a few edges. Reading: a text is read only when every reader reads it alike, and is `not-toml` otherwise (1.1). The crate refuses the forms TOML 1.1 adds, which `tomllib` refuses; a byte-order mark, a leap second and the year 0, which `tomllib` refuses and `toml` reads; and an integer outside signed 64 bits and a float written finite that overflows, which `toml` refuses and the reference now refuses too. Nesting is capped at 32, the document counted as 1, so neither reader's recursion is the limit; a rule set needs 5. A key position past 2^53 - 1 is `bad-key` in phase 1, as an integer out of range is elsewhere, since a position past what JSON holds exactly could not be written into a record. P1's variants, P2-depth-32 and P15-past-safe hold the cases.
28. **The fact check lands in F1.2.** Foundation 7.1 gives F1.2 the loader, checker, hash and removal, and F1.3 the run, but `lints.json`'s P18-P21, which F1.2's acceptance reads, are fact refusals. Reading: F1.2 lands `compile` and `Facts::insert` with the codes of 4.1, and F1.3 adds stages, the run, its trace, why, why not and limits, through the seam `Compiled` leaves.
29. **The API's types.** Foundation 3.3 sketches `check` and `compile` as returning lints, and `Facts::insert` a `TypeError`. Reading: they return findings, each a lint and a part (2.2), since `check_without` and X12 compare parts, and `Facts::insert` returns a `FactError` of 4.1; `LoadError` holds the `LoadCode`s of 1.5; facts are inserted through `Compiled::facts`, since the check reads the set's predicates and enums; and a `Param` reads through serde from any format, refusing a float, boolean, date or array there as the loader does.
30. **The run's API.** Foundation 3.3 sketches `run(c: &Compiled, f: &Facts)`, a `Run` with public `held`, `undecided` and `trace`, `RunError::Limit { name, stage }` and `why_not(&self, r: &RuleId, head)`. Reading: `run(&Facts)`, since facts come from `Compiled::facts` and carry their set, so no run pairs facts with another set; a `Run` keeps its facts and trace and gives `held()` and `undecided()` read from the trace, so no run's conclusions can disagree with its trace; a limit error names its `Limit` as `limit`; a rule is named by its id as `&str`; `RunError::ALL` and `WhyNot::ALL` are their codes, since their variants carry data; a candidate's `fate` is a plain `Fate` and its `by` holds the ids of its `overturned_by`, `blocked_by`, `outranked_by` or `against`; and a stage number is a `u32`.
31. **What the views read.** Foundation 3.3 makes why and why not views of the trace "with no other code path". Reading: `why` reads the facts and the trace. `why_not` reads them and the set's rules and parameters, which it needs to name `no-such-rule`, `head-mismatch` and a failed comparison; what a rule's stage can read is the facts and what the trace holds or leaves undecided at earlier stages. Neither runs a stage again. Unit tests in `src/why.rs` hand both an edited trace and see the answers follow it.
32. **Which orders F1.3's tests try.** Foundation 5.2 asks for every permutation of rules, facts, overturn conditions and outranking pairs, up to 8 items, else 2,000 seeded ones. Reading: each of those lists, and the conflicts, is permuted alone with the others as written, in every order when it has up to 8 items and in 2,000 seeded orders otherwise; a list of one item is skipped, and each list must have two or more in some case. Each case also takes 64 seeded orders of every list at once, enums, parameters, predicates, body atoms and targets included. X12's two sets have one overturn condition and one outranking pair at most, so their removals are permuted over rules, facts and conflicts. The release build tries these counts, as CI's release step runs it; the unoptimised build, which cargo-mutants runs, tries every order up to 5 items, else 64 seeded ones, and 16 at once. The orders come from a splitmix64 stream seeded from the case's name, so every run tries the same ones.
33. **X1-two.** No case had two overturn conditions, so permuting them would try nothing. Reading: F1.3 adds X1-two to the generator, with two conditions, one of them targeting two rules, so that list and a target list are tried in every order (4.7).
34. **How many sets the properties take.** Foundation 2.5 asks for proptest with its regression files committed, and 5.2 names the properties, but neither gives a count or a source of sets. Reading: two sources, sets proptest draws from the small grammar of 4.8, which shrink to a small failing set, and `random.json`'s 2,000 sets, which the reference has run. The release build, which CI's `rust` and `no-network` jobs run, draws 1,024 sets and takes every set of `random.json`; the unoptimised build, which the `rust` job runs too and cargo-mutants runs for each mutant, draws 32 and takes every sixteenth. Proptest seeds each run afresh, as in the spike's crates, so the drawn sets differ from run to run while `random.json`'s are always the same. Each set takes every outranking pair the checker accepts beside its own. A regression file is committed when proptest writes one, which it does when a property fails; none has.
35. **Byte for byte.** Foundation 7.1 asks that "all 2,000 random cases agree with Python byte for byte", while "Conformance" compares parsed values. Reading: both. Each case's answer equals the file's member for member, in the order the reference writes; then the file, written again in `tools/ref/canon.py`'s layout with the crate's answers in place of the reference's, equals the committed bytes. The crate's serialisers write members in the reference's order, so the second compare needs no reordering; it holds the first to the file's text and not only to its parsed value.
36. **What a hand mutant's case compares.** Any change to a set's text moves its hash, so a test that compared the hash would kill every mutant of rule text whatever the rules then decided. Reading: the hand list names a test per case that compares only what the rules decide, the lints, and the held atoms and undecided records or the error, as X12 compares a removal and as the generator asserts each mutant of the reference. A mutant the checker refuses is killed by its lints, as X3's is.
37. **Where the draft cases live.** Foundation 5.4 names the P, V, W, L and N cases, and F3.3a to F3.3e make them vectors under `spikes/vectors/decide/` with Python fact builders. Reading: F1.5 writes them by hand as fact fixtures beside the crate's tests, one TOML file per set, with synthetic record ids, every atom each run holds and the why-not queries that name its refusals; F3.3 replaces them with vectors. They stay out of this contract's case table, whose P and L ids are load and lint cases.
38. **A source's later claim replaces its earlier one in the set.** Foundation 3.3's draft gives `person_claim` as the "latest unretracted per source by seq", which plain code would pick. Reading: plain code writes every claim, and `later_claim(c, d)` when d is a later claim on the same record by the same source, which is log order; the default rule `later-replaces` concludes `replaced(c)`, overturned when d is retracted, and a replaced claim places nothing. Its body calls the later claim `?c`, as the bodies of `by-model` and `by-person` call theirs, so an overturn condition reading `?c` binds the claim it refuses in each (4.2): one condition per reason both refuses a claim and stops it replacing another. So retracting the later claim puts the earlier back in force (P3-retracted), a model's claims replace each other the same way (P3-model), and the precedence design 9's table names is a rule, not a status plain code sets beside the set (gate A). A later claim the set refuses as another session's, closed or retracted replaces nothing either: `other-session` and `closed` overturn `later-replaces` when the later claim is another session's or names a closed category (P7-after-claim, P5-after-claim), as `retracted` does when it is retracted. A model's claim of the default place is not refused so: `same-as-default` keeps it from placing but not from replacing, since design 9 lets each source's later claim replace its earlier one and a model has no other way to undo its own placement (P8-after-claim; reading 40). Otherwise a model in another session, which injected content may have steered, could put this session's model placement back to the default, though design 9 lets a check on a model's proposal refuse only that proposal. `later_claim` between two model claims exists because a model wrote the later one; it is log order, a checked fact as `other_session` is, and it joins one source's claims only, so a model's claim never replaces the person's. Plain code does not leave a refused claim out of `later_claim`, which would set a status beside the set.
39. **The other-session test.** F3.3a's set reads `record_session`, but the engine compares no two values (reading 1). Reading: plain code compares the claim's session id with its record's and writes `other_session(c)` when they differ, an id check, and the overturn condition `other-session` reads it. It writes it for a model's claim only: the person's claims come from the viewer and belong to no session, so `other-session` never stops the person's later claim replacing their earlier one. F3.3a keeps this or names the fact otherwise.
40. **A model's claim of the default place.** P8 expects `same_as_default` and no other change. Reading: the overturn condition `same-as-default` keeps a model's claim of the place the default gives from placing, and the `place` tool answers `same_as_default`, which design 6 lists apart from `refused`. The place in force is whatever else the set decides: the default when no other claim is in force (P8), and the person's claim when one is (P9-default). In that case too the tool answers `same_as_default`, not `outranked`: the claim is overturned before it meets the person's, the engine has no negation to read "unless the person's claim is in force", and plain code does not relabel the state, which design 6's states allow either way, since the claim changes nothing. The claim still replaces the model's earlier claim, so the record goes back to its default place, labelled as placed by default (P8-after-claim). Only a model's claim is so kept: the person's claim of the default place is placed by the person and outranks a model's (P8-person, P8-person-alone; design 3).
41. **The type list.** Design 3 gives the default place by declared type, and the type list belongs to the rule version. Reading: four enum-list parameters of the place set over the enum `part`: text gives Text, `image/*` Images, `audio/*` Sound, and a tool use and its result Actions. Plain code reads them to write `default_place`; no rule does. A turn of several modes is F3.1's (question 21).
42. **Uses, not items.** Foundation 3.3's draft decides items, `admit` against `refuse`, per item. Reading: the set decides each use of record y by reply x through four counted conclusions, from which plain code counts items: `citation(x, y, how)`, x's verified citation; `later_citation(y, x, how)`, a later citation of y; `quote_truth(y, x)`, the truth item a quote adds to y; and `witness(r, w)`. Each refusal is an overturn condition, so a refused use names its reason in why not. The conflicts `one-citation` and `one-later-citation` keep one use per reply and record, the quote outranking the id, whose link it already holds.
43. **What a refusal refuses.** Design 5 counts a later citation once per citing session and "only from a captured, untainted reply", and none from a model-written record. Reading: tainted, not-captured, model-written and already-counted refuse what the used record gains, its later citation and the quote's truth item; the reply keeps its own verified citation, which design 5 counts for the reply. An unmatched paste refuses only the quote's truth item to it, since design 5 says a reply quoting one "adds no truth item to it"; its link and care stay. F3.3b settles both against the vectors.
44. **Facts that hold where the draft's do not.** The engine has no negation (reading 1), and an overturn condition fires on a fact that holds. Reading: plain code writes `not_captured` where the draft has `captured`, and the query facts `out_of_scope`, `unknown_place` and `unknown_terms` where it has `known_place` and `known_terms`, each a byte, id or index check, so every refusal and abstain reason is a fact the run reads.
45. **Facts read from the log's own events.** `already_counted`, `unmatched_paste`, `maker_established`, recall's `state`, `in_force` and `moved` read what earlier runs and plain code wrote. Reading: plain code reads those events as of the run's seq and never decides them again, so a conclusion of one batch reaches another set's facts at the next run that reads it. A paste is unmatched while no witness event in the log matches it to a capture by another path. `already_counted(y, x)` holds when the log holds a use of y by a reply of x's session that the evidence set admitted, its later citation of y: design 5 limits uses alone, "either counts once per citing session", so no other item for y from x's session writes it, not y's own prompt, turn-id and previous-turn items nor the next prompt's care, which y's own session always holds, and a session's first reply to quote or cite its own earlier turn counts (V6-own-session). It also holds when a reply of x's session earlier in the same batch, in log order, quotes or cites y, as `repeat_path` reaches an earlier copy in the batch (reading 58): design 6 writes every version of a reply as its own record, repeated Stops and a display copy that differs among them, often in one batch, and design 5 counts a use "once per citing session". Plain code reads the earlier reply's match, not the run's own conclusion, so the fact does not wait on the run; a session's taint lasts from the turn that took it on, so the earlier reply's use is refused for taint only where the later one's is too. The later reply keeps its own citation (reading 43; V6-same-batch). The fact is per citing session alone: the person's acts on y that count once per record per day, a copy, an open or an attach, are care that plain code counts (design 5), and write it for no reply, so such an act on the day of another session's use refuses none of that use (V6-other-session).
46. **Taint sources.** Reading: a provisional enum list of tool kinds, `web-fetch`, `web-search` and `outside-tool`, beside `shell`, `file-read` and `file-edit`, which plain code reads when it writes taint; F3.3b and F8.1c settle the kinds once the hook events' kinds are known.
47. **Demotion and Disputed in the set.** Design 9's table gives the standing decision's outcome as "stands or not; Disputed; one-grade demotion"; foundation 3.3's draft decides only whether one stands, and `pneuma-grade`'s final grade orders the step and the mark (foundation 3.3, reading 1). Reading: the set also concludes `demoted(t)` by a fixed rule, one atom however many supersessions stand, and `disputed(t)` for a Thin target, which the pair conflict `superseded` sets against `demoted(t)`, so the fixed `demote` blocks it and a contradiction is ignored while a supersession stands. No overturn condition reads `demoted`, which a model's supersession gives (reading 61). `thin(t)` is the counted and capped grade before any mark. F2.5's `Standing` takes these two conclusions and applies the step and the mark; given them, reading 1's order gives the same grade, and the precedence is written once.
48. **Chains without recursion.** A supersession stands on its maker's own count as of the previous seq, before any demotion (design 5). Reading: `maker_established` is that count, so whether a maker is itself superseded never enters the run, and a chain of versions needs no recursion: in W3, v3's supersession of v2 is retracted and v2's of v1 stands.
49. **Recall's shape.** Reading: hits are concluded by the fixed rule `hit`; each skip reason is an overturn condition on `eligible`, so a skipped record names its reason; each abstain reason is a default rule that any hit overturns (`has-hit`), and the conflict `abstain-first`, with an empty key, keeps one per query, ordered by four outranking pairs as question 15's default has it.
50. **No match has no condition.** Reading: `abstain-no-match` has an empty body, so it applies to every query no hit survives and loses to any other reason that applies, and a query where none verified lists it among the reasons that applied. An overturn condition reading an eligible match would keep it off that list but change no abstain reason, so removal would flag it as deciding nothing (design 9, "Lesson from DSS"); F3.3d decides how the query's `why_not` shows it.
51. **Confirmation outranks retirement.** Foundation 3.3's draft has retirement outrank confirmation. Reading: the other way round. Design 5 retires, after a move, "the links its old category path confirmed", and question 19's default keeps those its new path supports, so a move retires a link in force that no checked fact confirms any longer, and a pair that a verified quote, the person's joint use or a shared kind still confirms keeps its link (N5-quote, N5-joint-use, N5-kind). Plain code proposes a moved pair again with its current facts, and `in_force(a, b)`, which the draft does not list, is a confirmed link no event has retired.
52. **Limits and size.** Reading: the limits are drafts, 100,000 of each for a batch of records or uses and 1,000,000 for a query or an idle-pass batch, and the decay set's are 0, since it holds no rule; gate C and F3.4 set them from measured batches. `max_candidates` counts the bindings joins form (reading 54), which on the shipped sets' cases is at most 26 (V7-beside-uses, for 11 candidates) and at most five for each candidate a case makes (N3-second forms 5 for 1, and N4-other-proposed 5 for none), so the drafts stand until those batches are measured; `shipped.rs` pins them, so a cut shows. The rule text is written one table per entry, 574 lines without comments or blank lines against design 9's estimate of 150-300, since the table form reads better in review; the vectors' inline form would take about a third of that.

53. **Candidates of one rule with one body.** 4.6 sorts candidates by rule and body, but two bindings can give one sorted body, as `link(?x, ?y), link(?y, ?x)` does under `?x = t1, ?y = t2` and its mirror. Reading: such candidates keep the order of their bindings, each compared as its list of (variable, value) pairs sorted by variable, strings by their bytes, which both engines' sort keeps since it is stable; X29 shows it, its head order being the other way round.
54. **What bounds a run's work.** Foundation 3.3 asks for limits that bound a run, and reading 11 counted candidates, but a body whose atoms share no variable forms every combination of their matches before its last atom keeps few or none, and an overturn condition's join was not counted at all, so a run could do work far past its limits and still conclude. Reading: `max_candidates` counts every binding a stage's joins form, as 4.5 defines them, before the fixed rules are compared; both engines join depth first in the body's sorted order, test a comparison as soon as its variable is bound and stop at the binding that passes the limit, and join an overturn condition once for each distinct binding of its variables, in full, so its count does not depend on which candidate asks first. A candidate is formed at its body's last atom, so the total is never below the candidates, and a set within its limits did no more join work than they allow. Recall's `has-hit` shares no variable with the abstain rules it targets, so it is joined once per run, reading every hit once; the crate keeps each readable predicate's atoms indexed by each argument position's values and probes the smallest group a constant or bound variable allows, and compares heads only within one conflict and key. With 8,000 records of two candidates each under one functional conflict, a probe outside the tests found the release build taking about 0.2 seconds where the earlier engine, which compared every pair of heads, took about 27; F6.3's scale job, which times the shipped sets at the design's sizes, is to keep this case beside them. No limit counts the fate step, though: within one conflict and key, each surviving head is compared with every rival head there, and each default candidate with every fixed head, so that work grows with the square of the heads under one key. Gate A's third audit ran the place set on one record with N model claims at distinct addresses, none replaced or ranked, which leaves one undecided record of N heads: the release build took about 0.8 seconds for N = 1,000 and 66 for N = 8,000, four times as long at each doubling, though 8,000 facts is 8% of `max_facts`; the reference, which compares every pair of surviving heads, grows the same way. No shipped set meets this with the facts plain code writes: `later_claim` orders each source's claims and leaves at most one unreplaced (reading 38), so a record has at most three place heads, and every other shipped conflict gathers at most five heads per key. Before a set that can gather many heads under one key, as a person-tuned set of phase 2 might, the fate step is to group each key's heads by team, since teams alone decide dominance and outranking, or a limit is to count its comparisons; and F6.3's scale job keeps a case of thousands of unranked heads under one key beside the case above.
55. **X19's two callers.** Foundation 5.2's X19 is "one decision called from two callers", expecting "one rule-set id and hash in both events". F1 has neither callers nor events: the engine is pure and writes nothing. Reading: F1 tests the text half, that two texts of one set, in another order and form, load to one id and one hash and that a parameter change moves the hash (X19-a to X19-c). The other half, two callers of one decision whose `Decision` stamps and decision events carry the same rule-set id and hash, waits for `pneuma-decide` and its events: F3.4 adds it as the test `x19_two_callers_carry_one_rule_set` in `crates/pneuma-decide/tests/`, and until then the claim stands confirmed for the text half only.
56. **Enum kinds.** Foundation 3.3 writes an argument kind `enum:<list>` without saying where the list is written. Reading: the list is named, `enum:<name>`, and declared once in the top-level `enums` table (1.1), so predicates share one list and an enum-list parameter names the same lists (1.3); a kind naming no declared enum is `bad-kind`. Writing the values inside the kind would repeat them per argument and put a list inside a token.
57. **A closed claim.** Foundation 3.3's draft gives `closed` as a fact about a category. Reading: `closed(c)` names a claim, of either source, that names a category that is not open as of the run's seq, as its address or as one of its "also" entries, which plain code finds by comparing the claim's categories with the open ones, an id check like reading 39's. Each "also" entry gets codes as if it were the place (design 3), and routes go to open categories only (design 4, R9), so plain code could neither code an entry that is not open nor drop it from a claim in force without setting a status beside the set; the claim is refused whole, as its address would refuse it (P5-also-entry, P5-person-also-entry). So one fact, read by the one overturn condition `closed`, both refuses the claim and stops it replacing an earlier claim (reading 38); an overturn condition on `later-replaces` could reach the later claim's category only through `model_claim`, which a model can write. A place is a mode, an open pair or an open trio for the person too (design 3), so `closed` refuses the person's claim as a model's: the viewer offers only open targets, and the set refuses any other all the same (P5-person). No claim names the core, which design 3 never makes a place: plain code builds claims from `pneuma-lattice`'s `Place`, which has no core.
58. **One witness per capture path.** Design 5 counts truth as "each witness, one per capture path" and makes a second paste the person's copy (care), never truth, and design 9 refuses a copy by "same capture path". Foundation 3.3's draft has `same_path` only, which compares a copy with the reply's own path, so a reply pasted twice gave two witnesses. Reading: plain code also writes `repeat_path(r, w)` when a matching copy of r by w's path came before w in log order, in the log or earlier in the batch, and the overturn condition `repeat-path` refuses the witness (V7-second-paste, V7-later-paste). Both conditions are design 9's same capture path: `same-path` a sibling of the reply, `repeat-path` a repeat of a witness's path. The set decides only the truth half: a paste's care half is the person's copy, which plain code counts with the person's other acts, once per record per day, as design 5's list of care has it. Plain code does not leave a repeat out of `copy_match`, which would set a status beside the set.
59. **A quote's record verifies too.** Design 5 says a reply uses a record when it cites its id "and the record verifies, or when it quotes a span of it", and foundation 3.3 has `pneuma-match` take the verify result for citations by id only. But design 3 counts each verified citation by 7 and 11, 11 being "That record verifies at write"; design 5 calls a quoting use one of the reply's verified citations; and design 7 counts a record the reply "quotes or cites, verified". Reading: the quote rules read `verified(y)` as the id rules do, so a quote of a record that fails to verify at the reply's write, as one erased or altered after recall returned it, adds nothing (V2-unverified-quote). Design 7's step 6 verifies every returned record, so this changes only that case.
60. **A model-written record's citation confirms no link.** Design 5's idle pass "never counts a model-written record's citation toward the cited record", and a note's citation by id gives "the cited record" nothing (design 6), but foundation 3.3's `verified_between` names only the pair, so a note citing a record of a pair that shared use proposed confirmed the link and gave the cited record a link item. Reading: `verified_between(a, b, c)` names c, the one of the two that quotes or cites the other, and plain code writes one atom per such record; the links set reads `model_written(c)` in the overturn condition `model-written-citation` on `confirm-by-quote`. A captured reply's quote of a note still confirms the pair (N3-model-written-cited). `model_written` is the author, a checked fact as in the evidence set.
61. **Supersessions and contradictions are inferred.** Foundation 3.3's draft lists neither `supersedes` nor `contradicts` with an origin. Design 9 counts "the claims in a model-written record" among inferred facts, and in the first slice every supersession comes from `record_supersession` and every contradiction from a note's citation marked `contradicts` (design 6), which the person can only retract (design 10). Reading: both are `inferred` and `model_writable`, as the place set's `model_claim` is. So `supersession_stands`, `contradiction_stands`, `demoted` and `disputed` are what a model can write (reading 5), and the checker would refuse an overturn condition that read any of them; the precedence of a supersession over a contradiction is the pair conflict `superseded` instead, which the fixed `demote` wins (W5-superseded). The overturn conditions `tainted` and `retracted` read the person's acts and taint, and `maker_established` keeps a model's supersession from standing until the person's own acts lift its maker. A run that reads these facts reads inferred ones, which design 9 stamps on its events.
62. **A refused removal still runs its cases.** Design 9 asks that "every rule and overturn condition must change some outcome, shown by tests that remove each one", and foundation 2.5 that removing any one part fail a vector. X12 counts a change of lints as a change (reading 36), which suits the lint fixtures, whose removals are about the checker. For the shipped sets, though, 17 of the 66 removals were judged by the checker alone, and a rule placed inside an outranking chain passed though it decided nothing, since its removal left the chain's ends unranked. Reading: `shipped.rs` makes a refused removal well-formed with the least change and runs the cases on it. A rule's removal keeps the outranking the set completed to among the rules left; a conflict whose rivals no outranking then decides may stay undecided; a derived predicate that no rule now concludes is given by no fact; and a conflict naming such a predicate, which would then lie across stages, goes, since with no rule concluding the predicate it blocks and outranks nothing. A rule reading that conflict's built-in is beyond the repair, and no shipped set has one. Some case's held atoms, undecided records or error must then change. A rule inside a chain that decides nothing fails, as the test shows for one in the place set and one in the recall set. So does an outranking pair that decides nothing, as one ranking a rule no case fires last in the recall set's abstain order: its removal leaves the conflict unranked, the repair keeps the conflict and lets it stay undecided, the other rules under it keep their order, and no case changes; dropping the conflict instead would let several abstain reasons hold and judge the pair live. X12 over the vector sets stays as written.
63. **A retraction names one supersession or contradiction.** Design 5 lets a supersession or contradiction stand "until the person retracts it", design 10's viewer can "retract a supersession or contradiction", and design 6 lets a note mark "a citation" `contradicts`, so one note can contradict several records. A retraction keyed on its maker, `retracted(s)`, would drop every one of a note's contradictions when the person retracts one, or have plain code leave the retracted one out of `contradicts`, a status beside the set as readings 38 and 58 rule out. Reading: `retracted(s, t)` names the supersession or contradiction of t by s, written from the person's retraction event, and the overturn condition `retracted` reads it with both variables, so retracting one of a note's contradictions leaves the others standing (W8-one-of-two), and retracting A restores B alone (design 5; W3).
64. **A retracted claim of either source.** The place set's `retracted(c)` is the person's retraction of claim c, and design 9's place decision reads "the person's claims and retractions". The viewer retracts the person's own claims (P4), and design 3 has the person correct a model's place by moving the record, a claim of their own. But the draft refused only the person's retracted claim: a retracted model claim stayed in force, and a retracted later one stopped replacing the earlier yet still placed, so two model places met under `one-place` and the record had none. Reading: `retracted` refuses a claim of either source and stops it replacing another, as its comment says, so a retraction of a model's claim puts back the model's earlier claim or the default (P4-model, P4-model-later). Should F3.3a or F8.3 build one `retracted` fact for every record the person retracts, a model's claim among them, the set then decides it.
65. **The normalisations belong to the evidence set.** Design 5 makes a witness a copy "equal in bytes after the rule version's stated normalisation", design 9 makes the rule version the sets in force and keys every event by a set's id and hash, and foundation 12, question 8, lets phase 0's client tests change the quote or the witness normalisation "by a new rule version". The draft stated neither, so a change to `pneuma-match` would have left every hash as it was, and no event could tell which normalisation it was compared under. Reading: two enum-list parameters of the evidence set over the enum `norm` state them: `compare_norm`, under which a quote is found, CRLF and lone CR becoming LF (`crlf-and-cr-to-lf`) and each run of U+0020 one (`collapse-u0020`); and `witness_norm`, under which a copy equals its reply, the same and then U+0020 and LF trimmed at both ends (`trim-u0020-lf`). Nothing else: no case folding, and no NFC or NFD, so the two forms do not match (question 8's default, taken here). A list's order carries no meaning (1.3), and needs none: the first two steps touch different characters and commute, and the trim comes last. No rule reads them, as reading 6 has it. `pneuma-match` (F3.2) applies them and refuses a set in force that names a step it lacks or leaves out one it applies, and F3.3b's builders read them, so a change to either is a new hash, which every quote and witness event carries.
66. **The "also" entries in force.** Design 3 lets the person move records "to a target they pick, and set 'also' entries. Each counts as placed by the person and wins over a model's claim and the default", keeps a turn's other modes in the default place's "also", and says "The app never fills in a target from a model's claim"; design 6's `place` takes `also?` beside a category; design 8 counts a record's "also" entries only when placed by default or by the person; and the rule engine decides which claim is in force. But the draft's `place(record, address, source)` named no claim, and no fact or rule mentioned "also". Reading: each claim carries "also" entries beside its address, and the default place its stored ones; the person may also set "also" entries alone, by an act of their own that names no address, `person_also(r, c)`. Each claim and each act names one record, since `replaced`, `retracted` and `closed` name it alone: were one act to stand for several records, a later claim on one would replace it on all, and a retraction or a closed entry on one would refuse it everywhere, the shape reading 63 took out of the standing set. So the person's move of several records, or their setting of entries on several, is one claim or act per record, as foundation F8.3 makes a move of several records one event per record, and F3.3a and F8.3 build them so (P3-also-two-records). The set decides both: `place(r, a, s, c)` names the claim c whose address is in force, or for the default the record itself, whose capture stores the default place; and `also(r, c, s)` names the act whose entries are in force, one per record (`one-also`). The person's act outranks the entries of the claim the place names (`also-by-person` over `also-of-place`), whatever that claim's source, the person's own earlier claim included; and the person's later act that sets entries, a claim or another act that sets only them, replaces such an act (`later_also`, read by `later-also-replaces`), unless the later one is retracted or closed. `closed` refuses an act that sets an entry that is not open, as it refuses a claim, of either source, whose address or any of whose entries is not (reading 57; P5-also, P5-also-entry). So setting "also" entries leaves the address and its label with the claim that placed it: with a model's claim in force the record stays "placed by a model", and a model's later claim still replaces the earlier (P2-also); with the default in force, it stays "placed by default", and a model's later claim still places (P2-also-default, P9-also-default); and the person's entries stay through both. An earlier form of this reading had plain code write an act that sets only "also" entries as a claim of the person's at the address in force. That filled in the person's target from a model's claim, against design 3, relabelled the model's address "placed by you", which design 8 would then count, and let it outrank the model's own later correction. `same-as-default` compares the address alone, since P8 names "the place the default already gives" and design 8 calls the address the place beside its "also" entries: a model's claim of the default address with other "also" entries is not placed, so its entries are not in force and the default's are (P8), and the tool answers `same_as_default`. F3.3a and F8.3, which build the claims, the acts and the tool's states, keep this. `shipped.rs` checks that every held place names a claim of its source the facts hold at its address, or the record for the default, and that every placed record holds one `also`, the place's claim or an act of the person's.
67. **One order per pair.** The links set joins on the pair (a, b) as written, and `confirmed-or-retired` keys it in that order, but no text said which record comes first. Written (a, b) in one fact and (b, a) in another, one pair is two: proposed and joint use written each way round confirm both (a, b) and (b, a), against design 5's "once per pair", and a link in force written (a, b) beside a confirmation of (b, a) is both retired and confirmed, against reading 51; a verified quote written the other way round confirms nothing. Since `in_force` is read from earlier link events (reading 45), and plain code proposes a moved pair again from its current facts (reading 51), an order taken from attach or log order could flip between runs. The engine compares no two values (reading 1), so the order is plain code's. Reading: plain code writes every pair the links set reads with the lower record id first, by the bytes of the ids, in `proposed`, `joint_use`, `shared_kind`, `in_force`, `moved` and the first two arguments of `verified_between`, whose third is either record, and names the pair the same way in its link events, so `confirmed` and `retired` come out in that order too. Comparing two ids is a fact plain code may write, not a status. `shipped.rs` checks that every links case writes, holds and asks why not of its pairs so; F3.3e's builders take the same order.

## Done when

- `python3 tools/make_reason_vectors.py --check` passes, so the vectors match this contract, every case id above has a vector case, every lint of 2.2 has its fixture, and the enum tables are the reference's order.
- F1.2 and F1.3: the crate's loader, checker, hash and run agree with `conformance.json`, `lints.json` and `hash.json`, X1-X26 under every permutation up to 8 items, else 2,000 seeded ones.
- F1.4: the crate agrees with all 2,000 cases of `random.json`, byte for byte; the three properties of 4.8 hold on drawn sets and on every set of `random.json`.
- Every part in "Ablation" fails a case when removed, and every hand mutant fails its case.
- `cargo mutants -p pneuma-rules` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- F1.5: each set under `rules/` passes the checker, removal and shuffle on its cases, and gate A is recorded in `docs/decisions.md`.
- Every reading has a default.
