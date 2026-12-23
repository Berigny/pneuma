# A formal second check of the rule engine

The spike of [E57-T04](../../development/epics/epic-57-borrowed-patterns/tickets/E57-T04-formal-check.md), outside the shipped crates. It states a part of the rule engine `pneuma-reason/0` a third time, as definitions for a solver, and asks the solver what the Python reference and the Rust crate cannot be asked: whether a claim holds for every set of facts, and for every rule set up to a bound. It is wired into nothing. No crate, test or CI job reads it, it needs a solver that the repository does not install, and it is run by hand.

The findings, with every figure, are in [04-formal-check.md](../../development/epics/epic-57-borrowed-patterns/findings/04-formal-check.md). In short: the three readings agree everywhere they were compared, the solver proved the claims below up to its bounds, and it found nothing the two implementations get wrong.

## The part modelled

From the [reason contract](../../docs/contracts/reason.md), for a rule set the checker accepts:

| Modelled | Contract |
|---|---|
| Given facts, as a set. Checked and inferred facts run alike; the origin matters only to the checker | 4.1 |
| Each predicate's stage | 3.1 |
| Candidates: predicate atoms, the comparisons `at-least` and `below` over exact integers, and the `undecided` built-in | 1.4, 4.2 step 1 |
| Fixed rules, and the error `fixed-conflict` with its stage and rules | 4.2 step 2, 4.5 |
| Overturn conditions, blocking by a fixed head, and teams | 4.2 steps 3 to 5 |
| Outranking: held, outranked and undecided, with the rules each candidate names | 4.3 |
| Undecided records, and what a later stage reads | 4.4 |
| The run and its trace as a vector writes them, order included | 4.6 |

Left out:

- **Requests for a check.** Everything `pneuma-reason/1` adds: request predicates, the two status built-ins and reported facts.
- **Limits.** The model has no `max_facts`, `max_candidates` or `max_held` and never answers `limit`, so it does not count the bindings a join forms (4.5).
- **Loading.** The text is read with Python's `tomllib`; no load error is modelled, and no text over which TOML readers part.
- **The checker.** The model is given accepted sets. It decides no lint, and no fact refusal.
- **Why and why not, the hash, parts and removal** (sections 5 to 7).
- **The Rust crate's own code.** The crate is reached only through the vectors it is held to, and through its `plans` test on sets written here (below).

## How it is built

| File | What it is |
|---|---|
| `ground.py` | Reads a rule set's TOML and lists its ground instances by trying every assignment of constants to variables. Plain Python, no solver. It decides nothing |
| `model.py` | The stages as definitions for the solver, each beside the sentence of the contract it states: candidates, fixed heads, overturned, blocked, teams, held, outranked, undecided, records |
| `concrete.py` | A known rule set as a program for the model; the stage rule of 3.1 for the solver; the model's run written as a vector writes one |
| `bounded.py` | Any program up to a bound: every rule, head, body, kind, stage, conflict key and outranking pair is the solver's to choose |
| `claims.py` | What the contract says of every run, as conditions the solver is asked to break |
| `replay.py` | Writes a program the solver found as a rule set in TOML, so the reference can run it |
| `draw.py` | Seeded rule sets in shapes the 2,000 of `random.json` lack |
| `run.py` | The runner |
| `figures.txt` | The saved report, which `run.py --check` holds to a fresh run |
| `found.json` | The rule sets the solver found, which every run gives again to the reference and to the model |

The same definitions serve a known rule set and an open one. For a known set each entry of the program is a plain true or false and only the facts are the solver's; for an open program every entry is the solver's. So what is compared with the vectors is what the claims are proved about.

`model.py` was written from sections 4.2 to 4.4 and 4.6 of the contract. The reference's `run`, which is its reading of those sections, and the crate's library code were not read at all, before or since; of the crate only its `plans` test was read, to write sets for it. The stage rule in `concrete.py` is from section 3.1, but the reference's `compile_set`, which holds its stage rule, had been seen by then. The shape of a run was taken from the vectors, and the reference is called only through `parse_toml`, `check`, `compile_set` and `run`.

## Running it

The solver is Z3, installed by hand as the Python package `z3-solver` in an environment outside the repository. Nothing here installs it.

```sh
PY=~/.local/share/pneuma-formal/venv/bin/python
$PY -I spikes/reason-formal/run.py --check --times      # every part, held to figures.txt
$PY -I spikes/reason-formal/run.py --only vectors,search
$PY -I spikes/reason-formal/run.py --write              # write figures.txt and found.json again
```

Versions used: Z3 5.5.0 as `z3-solver` 5.5.0.0, Python 3.13.3, on macOS. The report's first line names the solver's, so a run with another version fails `--check` until the report is written again. The streams of `draw.py` and of the reference's generator are Python's `random.Random`, seeded with text.

It uses no network, and writes `figures.txt` and `found.json` only with `--write`. A whole run takes about seven and a half minutes on a 16-core laptop with 12 worker processes (`--jobs`); the proofs over open programs start first and run beside the other parts.

To let the crate run the fresh sets too, write those the model concluded where the crate's own `plans` test looks, run that test, and remove the file:

```sh
$PY -I spikes/reason-formal/run.py --only fresh --emit target/plan-sets
cargo test -p pneuma-rules --release --locked --test plans -- --ignored
rm target/plan-sets/formal-fresh.json    # the file the runner wrote
```

That test compares held atoms only, and takes any file under `target/plan-sets`. With `--emit` the runner writes the first 2,500 sets of each stream that conclude.

## What the report says

`figures.txt` is whole numbers and names. Its parts:

- **`vectors`** Every case of `spikes/vectors/reason/conformance.json` and `random.json` that is in the part: the model's run against the vector's, member for member and in order. `one-answer` counts the cases where the solver, asked for a second answer to the definitions, had none. The cases left out are counted by why.
- **`fresh`** Seeded rule sets no vector holds, each run by the model and by the Python reference and compared the same way. `as-r1` draws them with the generator's own code, as the contract's random sets are drawn, from other seeds and without the tightened limits; `own` is `draw.py`. Every tenth set is run from every instance over its constants, the rest from the instances its facts leave; the `vectors` part runs every case both ways and counts the cases where the two give the same run.
- **`every-set-of-facts`** For each rule set of the vectors, the claims of `claims.py` proved for every set of facts over a universe: every value of every enum, the counts around each parameter, and the constants the set and its case name. Also whether any facts could leave a key undecided, or end in `fixed-conflict`.
- **`shipped`** The five rule sets under `rules/` with rules, on the cases of `spikes/vectors/decide/`: the model's run against the vector's, then the same proofs over the constants of each case.
- **`embed`** The vector cases whose ground instances fit the bound, each pinned into an open program, which must then exist and hold what the vector holds. This shows that what the open program is told about rule sets does not shut real ones out.
- **`bounded`** Each claim, proved for every open program of the bound.
- **`search`** and **`found`** Rule sets the solver was asked for, the smallest it could find by number of instances, and whether the reference and the model, given the saved set again, agree and show what it was saved as showing. The last search is over facts for the shipped place set. The report holds each find's size, not its text, since which smallest set the solver gives may vary.

## The claims

Each is proved for every program of the bound, with any facts, in every run that concludes.

| Claim | Contract |
|---|---|
| `no-two-held-atoms-conflict` | 4.8, "Conflicting defaults" |
| `a-head-with-an-unbeaten-rival-is-not-held` A surviving head with a surviving rival candidate that no rule of its team outranks is not held | 4.3 |
| `an-undecided-head-is-in-a-record` | 4.4 |
| `no-rival-of-an-undecided-head-is-held` | 4.4, "Neither rival's head is held" |
| `an-undecided-or-outranked-head-is-not-held` Not by a fixed rule either | 4.2, 4.3 |
| `a-candidate-reads-only-held-atoms-and-undecided-keys` | 4.4, "no later stage reads it" |
| `nothing-held-rests-on-an-atom-that-is-not-held` The same through any number of rules | 4.4 |
| `no-conflict-is-dropped` No set of heads is each outranked by another of the set: every outranked head is beaten, at the end of a chain, by a head that is held or undecided | the epic's overturn condition |
| `a-refused-candidate-names-what-refused-it` | 4.3, 4.6 |
| `a-functional-key-with-a-record-holds-nothing` | none; see the findings |
| `one-answer` The definitions have exactly one answer | 4.6 |
| `a-new-pair-keeps-what-was-held-where-a-stage-reads-as-it-did` | 4.8, "Adding an outranking pair" |
| `a-new-pair-keeps-what-was-held-where-a-stage-keeps-its-survivors` The same under a weaker condition | none; see the findings |

The ticket's claim, that a conflict nothing outranks is undecided and passes that on to what depends on it, is the second to the eighth together.

## The bound

An open program is ground: it has atoms and instances, not variables. The bound counts, for a rule set and its facts, the given atoms some rule reads, the derived atoms, the rules, the instances (a rule under one assignment of constants), the matches of overturn conditions for each instance, the conflict keys (a conflict with one key) and the stages. An instance or a match that a missing fact or a failing comparison rules out can never match and is not counted. A claim proved at a bound holds for every accepted rule set and every set of facts whose instances, so counted, fit it, whatever the set's text. It says nothing of a larger one.

The bounds used are in `run.py` and on the report's `bound` lines: 3 given atoms, 6 derived atoms, 6 rules, 8 instances, 2 matches of overturn conditions each, 3 conflict keys and 3 stages for the claims about one run; 2, 5, 4, 5, 1, 2 and 3 for the claims that hold two runs side by side; and 2, 4, 4, 5, 1, 2 and 3 for the searches.

`bounded.py` tells the solver only this about what a rule set is, each from a sentence of the contract: stages run from 1; a rule is fixed or default; outranking is transitive and no rule outranks itself; a conflict is functional or a pair and joins atoms of one stage; an instance has one rule and one head; what a rule reads, or an overturn condition targeting it reads, is of an earlier stage. It is told nothing of the checker's other lints, so the claims do not lean on them.

## Limits

- The proofs are up to a bound, and the bound is small. Nothing is proved for every rule set.
- The instances of a known rule set are listed by plain Python. A slip there would show only in the comparison with the vectors and the reference; no proof would catch it. The proofs over open programs do not use it.
- The order of a trace is sorted by Python as 4.6 says, not decided by the solver.
- The crate ran the fresh sets only through its `plans` test, which compares held atoms.
- Every rule set here is a vector's, a shipped set, or made up from seeded draws. No real data is read.

## Clean room

The third audit noticed the pattern in another tool. Nothing here is copied from or linked to that tool or its rule engine, none of its source or documentation was read for this spike, and neither is a dependency. The model is this repository's own contract, read again.
