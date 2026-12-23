# Finding 04 · A formal second check of the rule engine

- **Kind** Comparison and bounded proof, by a spike that is wired into nothing ([spikes/reason-formal](../../../../spikes/reason-formal/README.md)).
- **Checked** 2026-12-24, on the branch of E57-T04, cut from `8df88ad`. Run by hand with a solver installed outside the repository; no CI job runs it, by the ticket's fourth task.
- **Bears on** [E57-T04](../tickets/E57-T04-formal-check.md) and RULE-57-04; the epic's overturn condition, "the rule engine drops an unresolved conflict"; and Epic 44, which the epic hands these findings to.

Every figure below is a whole-number count. The lines in the blocks are lines of `spikes/reason-formal/figures.txt`, which the runner holds to a fresh run. Every rule set is a vector's, a shipped set under `rules/`, or made from seeded draws. Nothing here changes the rule engine, a rule set, a vector or a test.

## 1. The answer

**Nothing new is wrong.** A third reading of the rule engine's stages, stated for a solver from the contract's text, gives the run the vectors hold on every case of the part, and the run the Python reference gives on 30,000 fresh rule sets. The solver, asked to break each claim the contract makes about a run, could not, for every rule set up to the bound of section 4. It found no case where the two implementations are wrong, and no property of the contract that is false as written.

What the solver added that two implementations and 2,000 random rule sets could not:

- **Proofs up to a bound, not samples.** That a conflict nothing outranks is undecided, is in a record, leaves no rival held and supports nothing after it, at any remove, is proved for every rule set and every set of facts whose ground instances fit the bound, and for every set of facts over the constants of each vector's and each shipped set's cases. The same for the epic's overturn condition: no conflict is dropped (section 4).
- **The two documented limits of the second property, found again unprompted**, each in its smallest form (section 5.1). The contract's reading 17 already states both, so this confirms it and adds nothing.
- **A weaker condition under which adding an outranking pair keeps what was held** than the one the contract states and tests (section 5.2). True up to the bound; the contract does not claim it.
- **One thing the contract does not say in words.** Under a pair conflict, a key can have an undecided record and hold an atom at once. Under a functional conflict it cannot. Both implementations already agree on it, and one of the 2,000 random vectors shows it, but no named case does and no sentence was found that states it (section 5.3).
- **Which shipped sets can leave a key undecided at all.** Over the constants of their cases, the evidence, standing, recall and links sets cannot on any facts, and none of the five can end in `fixed-conflict`. The place set can, on facts no case holds (section 5.4).

It cost a solver to install, about seven and a half minutes a run, and a third statement of sections 4.2 to 4.4 to keep in step with the contract. Section 8 says what keeping it would take, and section 9 what would change the answer.

## 2. What was modelled

The part is the ticket's: `pneuma-reason/0` with given facts, fixed and default rules, comparisons, the `undecided` built-in, overturn conditions, conflicts and outranking, by stages, with the run's held atoms, undecided records and trace, and the error `fixed-conflict`. The spike's README gives the table by contract section.

Left out: requests for a check and everything else of `pneuma-reason/1`; the limits, so no run here ends in `limit` and no binding is counted; loading and its errors; the checker and its lints, since the model is given accepted sets; why and why not; the hash; parts and removal.

The model is one set of definitions, `model.py`, each beside the sentence of the contract it states. It was written from sections 4.2 to 4.4 and 4.6. The reference's `run`, which is its reading of those sections, and the crate's library code were not read at all, so that the comparison would mean something. The first comparison that ran agreed on all 63 conformance cases of the part.

The same definitions are used three ways:

1. **A known rule set on known facts.** Plain Python lists the ground instances; the solver decides everything else. This is what is compared with the vectors and the reference.
2. **A known rule set on any facts.** The facts are the solver's to choose over a set of constants.
3. **Any program up to a bound.** Every rule, kind, head, body, stage, conflict key and outranking pair is the solver's to choose.

So what is compared in the first is what is proved about in the other two.

## 3. Agreement

### 3.1 The vectors

```text
vectors conformance.json cases=87 in-part=63 agree=63 one-answer=63 the-same-from-the-instances-the-facts-leave=63 left-out-other-engine=6 left-out-refused=10 left-out-limit=6 left-out-removal=2
vectors random.json cases=2000 in-part=1899 agree=1899 one-answer=1899 the-same-from-the-instances-the-facts-leave=1899 left-out-other-engine=0 left-out-refused=0 left-out-limit=101 left-out-removal=0
```

A case agrees when the model's run equals the vector's member for member: the held atoms, the undecided records, and every stage of the trace with each candidate's fate and the rules it names, in the vector's order, or the same `fixed-conflict` with its stage and rules. `one-answer` counts the cases where the solver, asked for a second answer to the definitions, had none.

Of 2,087 cases, 1,962 are in the part and all 1,962 agree. The 125 left out are the 107 that end in `limit`, the 6 of the other engine, the 10 refused sets and the 2 removal cases. The Rust crate is held to these same files by CI, so on them the three readings agree.

### 3.2 Fresh rule sets

```text
fresh as-r1 seed=20261224-formal sets=20000 compared=20000 agree=20000 one-answer=20000 run-from-every-instance=2000 left-out-limit=0 drawn-again=0
fresh own seed=20261224-formal sets=10000 compared=10000 agree=10000 one-answer=10000 run-from-every-instance=1000 left-out-limit=0 drawn-again=0
```

30,000 seeded rule sets that no vector holds, each run by the model and by the Python reference: all agree, in the same full sense.

- **`as-r1`** 20,000 drawn by the generator's own code, as the contract's random sets are, from other seeds, without the tightened limits that make some of R1 end in `limit`.
- **`own`** 10,000 drawn by the spike's `draw.py`, in shapes R1 lacks: predicates of no argument to three, conflict keys of no position, a later position or two, pair keys in different orders, a predicate under two conflicts, built-ins with constants, overturn conditions that read a built-in or hold a comparison, four stages, up to 12 rules and 20 facts. Of these, 557 end in `fixed-conflict`, 1,758 leave a key undecided, and 534 have an overturn condition reading a built-in.

The Rust crate ran 4,799 of them, those of the first 2,500 of each stream that conclude (2,433 and 2,366), through its own ignored `plans` test, which compares held atoms only: it holds what the model holds in all 4,799. With one held atom taken out of the last set by hand, that test failed on that set, so it does read them.

### 3.3 The shipped sets

```text
shipped place cases=45 agree=45 one-answer=45 proved-over=45 proved=45 too-large-to-prove-over=0 most-given-atoms=360 can-leave-a-key-undecided=45 can-end-in-fixed-conflict=0
shipped evidence cases=53 agree=53 one-answer=53 proved-over=53 proved=53 too-large-to-prove-over=0 most-given-atoms=792 can-leave-a-key-undecided=0 can-end-in-fixed-conflict=0
shipped standing cases=27 agree=27 one-answer=27 proved-over=27 proved=27 too-large-to-prove-over=0 most-given-atoms=60 can-leave-a-key-undecided=0 can-end-in-fixed-conflict=0
shipped recall cases=51 agree=51 one-answer=51 proved-over=51 proved=51 too-large-to-prove-over=0 most-given-atoms=83 can-leave-a-key-undecided=0 can-end-in-fixed-conflict=0
shipped links cases=42 agree=42 one-answer=42 proved-over=42 proved=42 too-large-to-prove-over=0 most-given-atoms=152 can-leave-a-key-undecided=0 can-end-in-fixed-conflict=0
```

The ticket asks only for the vectors under `spikes/vectors/reason/`. These are the 218 cases of `spikes/vectors/decide/` that hold a run of the place, evidence, standing, recall or links set: the model, given the set under `rules/` and the facts the case holds, gives the case's run in all 218.

## 4. What was proved

### 4.1 The ticket's claim

"A conflict nothing outranks is undecided and passes that on to what depends on it" is stated as these, each from a sentence of the contract:

| Claim | In words |
|---|---|
| `a-head-with-an-unbeaten-rival-is-not-held` | A surviving head with a surviving rival candidate that no rule of its team outranks is not held |
| `an-undecided-head-is-in-a-record` | It is undecided when no rival's team dominates its own, and then it stands in a record under a conflict and key |
| `no-rival-of-an-undecided-head-is-held` | Neither rival's head is held |
| `an-undecided-or-outranked-head-is-not-held` | Not by a fixed rule or another default rule either |
| `a-candidate-reads-only-held-atoms-and-undecided-keys` | No later stage reads it: a candidate's body holds only held atoms, and keys that have a record |
| `nothing-held-rests-on-an-atom-that-is-not-held` | Through any number of rules, nothing held rests on an atom that is undecided, outranked, overturned or blocked |
| `no-conflict-is-dropped` | No set of heads is each outranked by another of the set. So every outranked head is beaten, at the end of a chain of dominating rivals, by a head that is held or undecided: a conflict never ends with nothing held and no record |

"Passes on" means two things and not a third. What depends on an undecided atom gets no support from it, and can read that the key is undecided. It does not make what depends on it undecided in turn: in X5, `q(no)` is held while `x` and `y` are undecided, because `q(yes)`, which read `x`, is no candidate at all.

### 4.2 For every program up to a bound

```text
bounded bound given=3 derived=6 rules=6 insts=8 overturns=2 cells=3 stages=3
bounded no-two-held-atoms-conflict proved
bounded a-head-with-an-unbeaten-rival-is-not-held proved
bounded an-undecided-head-is-in-a-record proved
bounded no-rival-of-an-undecided-head-is-held proved
bounded an-undecided-or-outranked-head-is-not-held proved
bounded a-candidate-reads-only-held-atoms-and-undecided-keys proved
bounded a-refused-candidate-names-what-refused-it proved
bounded a-functional-key-with-a-record-holds-nothing proved
bounded nothing-held-rests-on-an-atom-that-is-not-held proved
bounded no-conflict-is-dropped proved
bounded bound-for-two-runs given=2 derived=5 rules=4 insts=5 overturns=1 cells=2 stages=3
bounded one-answer proved
bounded a-new-pair-keeps-what-was-held-where-a-stage-reads-as-it-did proved
bounded a-new-pair-keeps-what-was-held-where-a-stage-keeps-its-survivors proved
```

"Proved" means the solver showed that no program of the bound, no facts and no run break the claim. The bound counts ground things, after leaving out every instance a missing fact or a failing comparison rules out: up to 3 given atoms read, 6 derived atoms, 6 rules, 8 instances, 2 matches of overturn conditions for each instance, 3 conflict keys and 3 stages. A rule set with variables is covered when its instances on the facts at hand fit.

The open program is told only this about what a rule set is, each from the contract: stages run from 1; a rule is fixed or default; outranking is transitive and no rule outranks itself; a conflict is functional or a pair and joins atoms of one stage; an instance has one rule and one head; whatever a rule or an overturn condition targeting it reads is of an earlier stage. It is told none of the checker's other lints, so the claims do not lean on them.

Three checks that the bound is not empty of real rule sets, and that the proofs are not proofs about nothing:

```text
embed conformance.json concluded=61 fit=54 agree=54
embed random.json concluded=1851 fit=836 agree=836
search a-key-can-be-undecided-and-a-later-stage-reads-it found instances=3
search without-the-cycle-lint-two-held-atoms-conflict found instances=2
```

- 54 of the 61 conformance runs that conclude and 836 of the 1,851 random ones fit the bound. Each, pinned into the open program, exists there and holds what its vector holds.
- The open program can leave a key undecided and have a later stage read it.
- Without the one thing it is told about outranking cycles, the first claim breaks at once: two rules that each outrank the other both hold conflicting heads. So that lint is needed, and the solver does find a break when there is one.

The second property of section 4.8, with the run that has the pair and the run without it side by side, and `one-answer`, are proved at a smaller bound, since they hold two runs.

### 4.3 For every set of facts

```text
every-set-of-facts conformance.json sets=42 proved=42 given-atoms=888 most-given-atoms=256 instances=1008 can-leave-a-key-undecided=12 can-end-in-fixed-conflict=2
every-set-of-facts random.json sets=2000 proved=2000 given-atoms=24951 most-given-atoms=45 instances=123101 can-leave-a-key-undecided=547 can-end-in-fixed-conflict=119 left-a-key-undecided-on-its-own-facts=165 ended-in-fixed-conflict-on-its-own-facts=48
```

For each rule set of the vectors, whole, variables and all: the claims of 4.1 hold on every set of facts over a universe of constants. The universe is every value of every enum, the counts around each parameter, and the constants the set and its case name. This is not bounded by the size of the rule set, only by the constants.

It also says what a sample cannot. Of the 2,000 random sets, 165 leave a key undecided on the facts their case holds, but 547 can on some facts; 48 end in `fixed-conflict`, but 119 can. The shipped sets' lines in 3.3 are the same proof over each case's constants: all 218 proved.

### 4.4 Planted mistakes

Agreement and "proved" mean little if a wrong model would also agree and prove. Four mistakes were planted by hand, one at a time, in copies of `model.py` outside the repository, and each copy run against the vectors and, at a small bound (2 given atoms, 3 derived atoms, 3 rules, 4 instances, 1 match, 2 keys, 2 stages), against the claims:

| Planted mistake | Cases that differ, of 63 and 1,899 | Claims the solver broke |
|---|---|---|
| Every surviving head is held, whatever its rivals: the conflict is dropped | 24 and 276 | 2 |
| An outranked head is also called undecided | 13 and 153 | 2 |
| A blocked candidate survives | 2 and 117 | 7 |
| A record is written only when no rule on either side is ranked | 1 (X25) and 8 | 1 |

All four are caught both ways. The first is the epic's overturn condition, stated as a mistake. The copies are not kept and the runner does not repeat this, so it is a check made once by hand.

## 5. What the solver found

Each was found by asking the solver for a program, not by drawing one. Each is saved in `found.json` as a rule set in TOML, smallest by number of instances, and every run gives the saved set again to the Python reference and to the model: both give the same runs, and the runs show what is said.

```text
found a-new-pair-turns-a-held-atom-undecided instances=4 the-reference-and-the-model-agree-and-show-it=yes
found the-same-candidates-are-not-enough instances=3 the-reference-and-the-model-agree-and-show-it=yes
found a-new-pair-turns-a-held-atom-undecided-among-the-same-candidates instances=4 the-reference-and-the-model-agree-and-show-it=yes
found a-pair-key-with-a-record-holds-an-atom instances=3 the-reference-and-the-model-agree-and-show-it=yes
found a-key-can-be-undecided-and-a-later-stage-reads-it instances=3 the-reference-and-the-model-agree-and-show-it=yes
found the-place-set-leaves-a-key-undecided instances=2 the-reference-and-the-model-agree-and-show-it=yes
```

### 5.1 The second property's two limits, again

Foundation 5.2 said that adding an outranking pair never turns a held atom undecided. F1.4 found that false as written, and reading 17 narrowed it. Asked for a program where a held atom turns undecided under a new pair, the solver gave both of reading 17's cases with no hint of either:

- **A new candidate at the next stage.** Four rules with no facts. `r3: k0(m0)` and `r0: k0(m1)` conflict and are unranked; `r1: k1(m3)`; `r2: k1(m2) <- k0(m1)`. Without a pair `k0` is undecided, `r2` is no candidate, and `k1(m3)` is held. Add `r0` over `r3`: `k0(m1)` is held, `r2` fires, and `k1(m3)` is undecided against it. This is reading 17's first example. Four instances is the fewest.
- **The same candidates, overturned otherwise.** Four rules and one overturn condition. `r1: k0b(m0)` and `r3: k0a(m1)` conflict, unranked; `r2: k1a(m2)` and `r0: k1b(m3)` conflict, and an overturn condition on `r0` reads `undecided:c0`. Without a pair `r0` is overturned and `k1a(m2)` is held. Add `r3` over `r1`: the key is decided, the condition stops matching, and `k1a(m2)` is undecided against `k1b(m3)`. This is the way of the case F1.4 found.

A third, of three instances, shows why the first half of the contract's condition is not enough alone, by a shorter road than F1.4's: `r1: d3` with an overturn condition reading `k0b(m1)`, and `r2: k0b(m1)`, `r3: k0a(m2)` unranked. Add `r2` over `r3`: `k0b(m1)` is held, and `d3`, held before, is overturned, with the same candidates as before.

Nothing here is new. It is a check that a solver, given only the definitions, arrives where a person did at F1.4.

### 5.2 A weaker condition is enough

The contract claims the second property at a stage with "the same candidates, and the same ones overturned". Up to the bound, less is enough: the same fixed candidates and the same surviving default candidates, whichever were overturned or blocked on the way.

```text
bounded a-new-pair-keeps-what-was-held-where-a-stage-reads-as-it-did proved
bounded a-new-pair-keeps-what-was-held-where-a-stage-keeps-its-survivors proved
```

The first is the contract's. The second is the weaker one: whatever meets the contract's condition meets it, and it does not ask which of the refused candidates were overturned. It is proved only at the smaller bound and the contract does not claim it. It changes no test; it is noted in case the property is ever restated.

### 5.3 A pair's key can be undecided and hold an atom

Under a pair conflict, one key can have an undecided record and a held atom at once. The smallest set, three rules with no facts:

```toml
rule = [
  { id = "r1", kind = "default", head = ["k1b", "m1"], body = [] },
  { id = "r0", kind = "default", head = ["k1b", "m2"], body = [] },
  { id = "r3", kind = "default", head = ["k1a", "m3"], body = [] },
]
conflict = [
  { id = "c1", a = "k1a", b = "k1b", key_a = [], key_b = [], may_be_undecided = true },
]
outranks = [
  { higher = "r1", lower = "r3" },
]
```

`k1b(m1)` beats its only rival and is held. `k1a(m3)` is outranked by it. `k1b(m2)` has the same rival, which its rule does not outrank and which does not dominate it, so it is undecided, and the key has a record naming `r0` and `r3`. Two atoms of one side do not conflict under a pair, so nothing is wrong: every claim of 4.1 holds, and both implementations give this run.

What follows from it is for whoever writes a rule that reads `undecided:<conflict>` on a pair: the built-in being true does not say the key holds nothing. Under a functional conflict it does, and that is proved up to the bound (`a-functional-key-with-a-record-holds-nothing`).

How often it shows:

```text
vectors conformance.json the-model-counts concluded=61 fixed-conflict=2 with-a-record=14 stages-1=42 stages-2=18 stages-3=0 candidates-held=97 candidates-overturned=11 candidates-blocked=2 candidates-outranked=15 candidates-undecided=33 candidates-reading-a-built-in=2 records=16 records-at-a-key-that-holds-an-atom=0 with-such-a-record=0
vectors random.json the-model-counts concluded=1851 fixed-conflict=48 with-a-record=165 stages-1=941 stages-2=802 stages-3=108 candidates-held=9381 candidates-overturned=2137 candidates-blocked=504 candidates-outranked=527 candidates-undecided=1019 candidates-reading-a-built-in=92 records=268 records-at-a-key-that-holds-an-atom=1 with-such-a-record=1
```

No named conformance case has it. One random vector does, R1-1422, where rule `r4` reads both the key and an atom held at it; the crate and the reference agree there, so the behaviour is covered, by chance. The fresh sets have it in 32 of 20,000 and 98 of 10,000. Two shipped sets have a pair conflict, standing and links, and neither can leave any key undecided over its cases' constants (5.4), so no shipped set shows it.

A named case and a sentence in section 4.4 would make it deliberate. That is a change to the contract and the vectors, so it is left for a ticket.

### 5.4 Which shipped sets can leave a key undecided

From the lines of 3.3: over the constants of each of their cases, with any facts whatever, the evidence, standing, recall and links sets cannot leave a key undecided, and none of the five can end in `fixed-conflict`. The vectors' generator asserts that no case holds anything undecided; this says no facts over those constants could.

The place set can. The fewest facts, over the constants of its first case, are two claims by a model for one record with nothing that puts one after the other:

```text
search the-place-set-leaves-a-key-undecided found candidates=2
```

`by-model` then concludes two `place` atoms for the record, one for each claim, under `one-place`, and no rule outranks itself. This is the shape of X24, a key one rule concludes twice, which section 4.4 names as possible under a conflict the checker accepted. Neither of the place set's conflicts is marked `may_be_undecided`.

Whether plain code can ever build those facts is outside the model: it knows the rule set and not the fact builders of the [decide contract](../../../../docs/contracts/decide.md), which say with `later_claim` which of a source's claims replaces which. So this is no fault found. It says where the place set leans on its builder, in a form the reference and the model both run.

## 6. What it could not express

- **Every rule set.** The proofs are up to a bound, and a small one. There is no proof by induction over stages or over the size of a rule set here; that would want a proof assistant, a different tool and a larger job.
- **Rules with variables, as such.** An open program is ground. A rule set with variables is covered through its instances on given facts, so the bound is on instances, not on text. Joins, shared variable names and the kinds of arguments are handled by plain Python that lists the instances, and no proof checks that listing; only the comparison with the vectors and the reference does.
- **The limits.** `max_candidates` counts bindings as a join forms them, which is a statement about how the engine works through a body. The model says what holds, not how it is reached, so the 107 vector cases that end in `limit` are out.
- **The checker.** The model takes accepted sets. It cannot say whether a lint refuses exactly the sets it should, which is where a solver might next be useful: for instance whether `unranked-conflict` is silent only on sets that cannot leave that conflict's keys undecided by two rules.
- **Loading, why and why not, the hash, and removal.**
- **Requests for a check.** Left out by the ticket.
- **The Rust crate's code.** The model checks a reading of the contract, not the crate. The crate is reached through the vectors it is held to, and through held atoms on 4,799 fresh sets.

## 7. Time

On a 16-core laptop with 12 worker processes, the run that wrote the saved report took 441 seconds, 7 minutes 21. By part, as the runner's `--times` gave them on that run, each beside whatever else was running:

| Part | Time |
|---|---|
| The vectors, each case run two ways | 41 s |
| 30,000 fresh sets, model and reference | 215 s |
| Every set of facts, 2,042 sets | 20 s |
| The shipped sets, 218 cases | 96 s |
| The vector cases pinned into the open program | 16 s |
| `no-conflict-is-dropped` | 436 s |
| `no-two-held-atoms-conflict` | 58 s |
| The other eight claims about one run | 5 to 40 s each |
| The three claims that hold two runs | 25 to 50 s each |
| The seven searches | 5 s |

The proofs over open programs start first and run beside the other parts. The longest is `no-conflict-is-dropped`, which sets the length of the whole run; the others each take under a minute. Run with nothing beside them, and the two-run claims at a smaller bound, the proofs finished in 245 seconds. One model run of a random vector's set takes about 25 milliseconds on one core.

The bound was chosen to finish in minutes. One step up in any count multiplies the time: the two-run proofs at 5 derived atoms, 5 rules and 6 instances took six minutes when tried by hand, against under a minute at the bound used.

## 8. What keeping it would cost

- **A tool to install.** Z3 5.5.0, as the Python package `z3-solver` 5.5.0.0, about 140 MB in an environment outside the repository. Nothing in the build, the tests or CI needs it, and nothing here installs it. The solver is a large program from outside, so a result here is as good as the solver; that is why every rule set it finds is run again by the reference.
- **Time.** About seven and a half minutes a run, by hand. Too long and too far from deterministic in time for the `no-network` job, and the ticket keeps it out of CI in any case.
- **A third reading to keep.** About 2,400 lines of Python, of which the definitions that restate the contract are `model.py`, under 400. Any change to sections 3.1 or 4.2 to 4.4 of the contract needs the same change there, by someone who reads the contract and not the other two implementations, or the third reading stops being a third. A change that leaves those sections alone needs nothing.
- **A saved report tied to a solver version.** The report's first line names the version, so a new solver means writing the report again and reading the difference.

A fair use at this cost: run it by hand when sections 4.2 to 4.4 change, or when the rule engine's code is rewritten for speed, and not otherwise. It found nothing wrong this time, so running it on every change would buy little.

## 9. What would change the answer

- A fresh or shipped case where the model and the reference differ. The runner prints the case and fails.
- A claim that breaks at a larger bound. The claims here fail at none up to the bound, and the vector cases that fit it are 890 of 1,912, so a break would have to need more than 8 instances, 6 rules or 3 conflict keys at once.
- Requests for a check added to the part. `pneuma-reason/1` adds a fourth origin and two built-ins whose reading rules are lints; the claim worth proving there is that a status never supports a claim.
- A change to how the crate works a stage out, such as a rewrite for speed. The model is then a reading the new code can be held to that shares nothing with it.
- The limits or the checker modelled. Those are where the contract says most about how, and where this model says nothing.

## 10. Limits of this finding

- Up to a bound, not for all rule sets; over stated constants, not all.
- The instance listing is plain code that no proof covers.
- One author wrote the model in one day, without reading the reference's `run` or the crate's code, but from the same contract, worked cases included, that both were written to. A sentence of the contract that all three read wrongly in the same way would not show.
- The crate was compared on fresh sets by held atoms only, through a test of its own that was written for another purpose.
- Times are from one machine and one run.
- A solver's "proved" rests on the solver. No second solver was tried: the ticket's environment has one, and installing another was not approved.

## 11. Clean room

The third audit noticed this pattern in another tool. None of that tool's source, documentation or dependencies was read, fetched or opened for this spike, nothing is copied from or linked to it, and no network was used. The model is this repository's own reason contract, read a third time.
