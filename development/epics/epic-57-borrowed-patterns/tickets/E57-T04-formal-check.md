# E57-T04 · Spike a formal second check of the rule engine

## Record

```record
trace = "ticket-walk/0"
subject = "task:formal-check"
context = "epic-57"
goal = "Third audit section 2.3 and the reason contract. Find what a formal model of the rule engine shows that two implementations do not."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-57-04"
says = "A formal model of the rule engine's stages, for a stated part of `pneuma-reason/0`, agrees with the Python reference and the Rust crate on that part's vectors, run by hand and outside CI. The findings say what it found that two implementations and 2,000 random rule sets had not, and what keeping it would cost."
artifacts = [
  { path = "spikes/reason-formal/README.md" },
  { path = "development/epics/epic-57-borrowed-patterns/findings/04-formal-check.md" },
  { path = "spikes/reason-formal/ground.py" },
  { path = "spikes/reason-formal/model.py" },
  { path = "spikes/reason-formal/concrete.py" },
  { path = "spikes/reason-formal/bounded.py" },
  { path = "spikes/reason-formal/claims.py" },
  { path = "spikes/reason-formal/replay.py" },
  { path = "spikes/reason-formal/draw.py" },
  { path = "spikes/reason-formal/run.py" },
  { path = "spikes/reason-formal/figures.txt" },
  { path = "spikes/reason-formal/found.json" }
]
checks = [
  { command = "~/.local/share/pneuma-formal/venv/bin/python -I spikes/reason-formal/run.py --check --times", by = "local" },
  { command = "~/.local/share/pneuma-formal/venv/bin/python -I spikes/reason-formal/run.py --only fresh --emit target/plan-sets", by = "local" },
  { command = "cargo test -p pneuma-rules --release --locked --test plans -- --ignored", by = "local" },
  { command = "cargo test -p pneuma-rules --release --locked --test vectors --test random --test runs", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E57-T01](E57-T01-patterns-decision.md).

**Origin** Third audit section 2.3 and the reason contract. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Choose the part: checked facts, fixed and default rules, overturn conditions and outranking, without requests for a check.
2. State in the model that a conflict nothing outranks is undecided and passes that on, and prove or test it there.
3. Compare its results with the vectors under `spikes/vectors/reason/`.
4. It adds a tool to install. Keep it out of CI and of the `no-network` job, and record the versions used.

## Acceptance criteria

- [ ] RULE-57-04. A formal model of the rule engine's stages, for a stated part of `pneuma-reason/0`, agrees with the Python reference and the Rust crate on that part's vectors, run by hand and outside CI. The findings say what it found that two implementations and 2,000 random rule sets had not, and what keeping it would cost.

## Verification

```sh
hence query explain ready-formal-check development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
~/.local/share/pneuma-formal/venv/bin/python -I spikes/reason-formal/run.py --check --times
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

**Left open (2026-12-24).** E57-T01 to T03 closed on this day and this ticket did not. Its plan task is ready, the spike is on main, and nothing of it is unbuilt. But the ticket keeps the check out of CI, so no CI job checks the claim, and a record may cite only CI jobs. It stays open until the owner says what its record may cite, or asks for the check, or a part of it, to run in CI ([decisions](../../../../docs/decisions.md#every-build-keeps-the-similarity-model-for-now)).

**Built, not closed (2026-12-24).** It waits for a CI run that passed on the pushed branch; no box is ticked and the record is not pinned. The ticket keeps the check itself out of CI, so no job of that run will have checked the claim, and what the record cites when it closes is the owner's to say.

Built: `spikes/reason-formal/`, wired into nothing. `model.py` states the rule engine's stages as definitions for a solver, each beside the sentence of the [reason contract](../../../../docs/contracts/reason.md) it states: candidates, fixed heads and `fixed-conflict`, overturned, blocked, teams, held, outranked, undecided and the records, for `pneuma-reason/0` without requests for a check. It was written from sections 4.2 to 4.4 and 4.6; the reference's `run` and the crate's library code were not read. `ground.py` lists a rule set's ground instances in plain Python, `concrete.py` gives the model a known rule set and writes its run as a vector does, `bounded.py` gives it any program up to a bound, `claims.py` holds what the contract says of every run, `replay.py` writes a program the solver found as a rule set in TOML, `draw.py` draws seeded rule sets in shapes the random vectors lack, and `run.py` runs every part and holds its report to `figures.txt` and the saved finds in `found.json`. Left out, and said so in the [README](../../../../spikes/reason-formal/README.md) and the [finding](../findings/04-formal-check.md): the other engine, the limits, loading, the checker, why and why not, the hash and removal.

The solver is Z3 5.5.0, the Python package `z3-solver` 5.5.0.0 under Python 3.13.3, in an environment outside the repository that the owner approved. Nothing in the repository installs or needs it, `.github/workflows/ci.yml` is unchanged, and no test that CI runs imports it: the spike has no file named as a test, and CI's discovery does not look under `spikes/reason-formal/`.

Run by hand on 2026-12-24, which supports nothing as a capture:

- `run.py --write`, then `run.py --check` on a fresh run: the same 48 lines, exit 0, in 441 and 452 seconds on a 16-core laptop.
- The vectors under `spikes/vectors/reason/`: of 87 conformance cases 63 are in the part, and of 2,000 random ones 1,899; all 1,962 agree with the model member for member, trace order and named rules included, and for each the solver has no second answer. Left out: 107 that end in `limit`, 6 of the other engine, 10 refused sets and 2 removal cases.
- 30,000 fresh seeded rule sets, the model against the Python reference: 20,000 drawn by the generator's own code from other seeds and 10,000 by `draw.py`; all agree.
- The shipped place, evidence, standing, recall and links sets on the 218 cases of `spikes/vectors/decide/` that hold a run: all agree.
- Proved for every program up to 3 given atoms, 6 derived atoms, 6 rules, 8 ground instances, 2 matches of overturn conditions each, 3 conflict keys and 3 stages, with any facts: the ten claims about one run, among them that a head with an unbeaten rival is not held, that an undecided head is in a record and no rival of it is held, that nothing held rests at any remove on an atom that is not held, and that no conflict is dropped. At 2, 5, 4, 5, 1, 2 and 3: that the definitions have one answer, and the second property of section 4.8, under the contract's condition and under a weaker one.
- The same claims for every set of facts over stated constants, for each of the 2,042 rule sets of the vectors and over each of the 218 shipped cases: all proved.
- 890 of the 1,912 vector runs that conclude fit the first bound; each, pinned into the open program, exists there and holds what its vector holds.
- Four mistakes planted by hand in copies of the model outside the repository: each made vector cases differ (24, 13, 2 and 1 of the 63; 276, 153, 117 and 8 of the 1,899) and each broke a claim at a small bound. Not kept and not repeated by the runner.
- The Rust crate: `cargo test -p pneuma-rules --release --locked --test vectors --test random --test runs`, 31 tests, passed; and its ignored `plans` test on 4,799 of the fresh sets written by `run.py --emit`, held atoms only, passed, and failed on the last set when one held atom was taken out of it by hand. Both from a build made after touching every Rust source of this branch.
- The scans `leak` and `primes`, `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`: clean.

Found: nothing wrong in the reference, the crate or the contract. The solver gave again, unprompted and in their smallest forms, the two limits of the second property that reading 17 records. It showed that the property holds under a weaker condition than the contract states, up to the bound. It showed one thing no sentence of the contract says and no named case holds, though one random vector (R1-1422) does: under a pair conflict a key can have an undecided record and hold an atom at once, which a functional conflict cannot. And it showed that over their cases' constants the evidence, standing, recall and links sets can leave no key undecided on any facts, while the place set can, by one rule concluding twice, on facts no case holds and that its fact builder may never form.

Differs from the ticket: the claim asks that the model agree with the Python reference and the Rust crate on the part's vectors. The model is compared with the vector files and, on fresh sets, with the reference run beside it; the crate is not called by the runner. The crate is held to the same vector files by its own tests, run by hand above, and ran 4,799 fresh sets through a test of its own that compares held atoms only, not traces or records. The proofs are up to a bound and over stated constants, never for every rule set. The ticket's verification text says to wire new checks into a named CI job; its fourth task forbids that here, and the fourth task was followed. The shipped sets' cases and the fresh sets go beyond what the ticket asks.

Remains: a CI run on the pushed branch, and the owner's word on what closes a claim that only a hand-run check supports; whether to keep the spike, at the cost the finding's section 8 gives; a named case and a sentence for a pair key that is undecided and holds an atom, if wanted, which would change the contract and the vectors and so needs a ticket; and [E57-T01](E57-T01-patterns-decision.md), which this depends on, is not closed here.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
