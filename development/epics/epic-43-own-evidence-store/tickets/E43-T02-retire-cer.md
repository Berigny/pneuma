# E43-T02 · Retire CER from CI, tools and docs

## Summary

**Role** engineer. **Target** the workflows, the Python reference's CER modes, the remaining tests and comments that name CER, and the docs that name CER as a live dependency. **Depends on** [E43-T01](E43-T01-copy-crates.md).

## Tasks

1. Remove the git URL rewrite that carries the `PAT11` secret from `.github/workflows/ci.yml` and `.github/workflows/mutants.yml`, with `CARGO_NET_GIT_FETCH_WITH_CLI`, and remove `.github/workflows/cer-access.yml`.
2. Run the Python reference's `--cer` modes (`tools/ref/run.py`, `tools/ref/cerlog.py`, `tools/make_profile_vectors.py`) on the kept copy under `evidence/`, or remove them with their docs. `evidence-cli` was not copied, so a mode that builds it goes.
3. Rewrite [the CI contract](../../../../docs/contracts/ci.md), section 11, as the history it now is, and update the other contracts' mentions of CER as a live dependency: the profile contract's generator and readings, verify, synth, decide and state, and foundation sections 2 to 4 and the step table, each saying the store is the app's own and CER is where it came from.
4. Replace AGENTS.md's "CER" section with one that says the store is the app's own, copied from CER at `015d60cd`, and changes only through this app's tickets, and update `INITIATION.md` and Epic 18's entry, which ask for read access to CER's repository.
5. Update the tests' and `clippy.toml` comments that name CER's checkout or the pin, and any scan or test that still expects CER.
6. Run CI with the secret absent, and record whether the owner deletes it.

## Acceptance criteria

- [ ] RULE-43-05. No workflow sets the git rewrite or names `PAT11`, `cer-access.yml` is gone, and a CI run passes every job with the secret absent.
- [ ] RULE-43-05. The Python reference's CER modes run on the kept copy or are removed with their docs, and the reference's tests pass.
- [ ] RULE-43-05. No document names CER as a live dependency: the CI contract's section 11, the other contracts, the foundation, AGENTS.md, `INITIATION.md` and Epic 18 name CER only as where the store came from.
- [ ] RULE-43-05. No test, scan or comment expects CER's checkout, its repository or the pin.

## Verification

From the repository root:

```sh
! grep -rn "PAT11\|CER_CENTR\|GIT_CONFIG_KEY_0" .github
test ! -e .github/workflows/cer-access.yml
python3 -B -m unittest discover -s tools/ref/tests -t tools
python3 -B tools/check_vectors.py
cargo test --workspace --locked
cargo run --locked -p pneuma-scan -- leak
python3 -I development/tools/plan_walk.py --no-hence --offline --strict development/epics/*/*.spl
```

Then a push whose CI run passes with the secret removed from the run's environment, cited under `captured`, and `HENCE_AGENT=engineer hence task complete retire-cer development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --agent engineer`.

## Notes

Past Results and readings that record how a check was run against CER stay as they were (AGENTS.md, "Tickets"); this ticket changes what describes the build as it is now.

The owner may delete the secret once the run passes. The Result records the decision, with no value of the secret.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:retire-cer"
context = "epic-43"
goal = "No CI job, test, tool, scan or document reads CER's repository or needs its token, and CER is named only as where the store came from."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-05-workflows"
says = "No workflow sets the git rewrite or names PAT11, cer-access.yml is gone, and a CI run passes every job with the secret absent."
artifacts = [{ path = ".github/workflows/ci.yml" },
             { path = ".github/workflows/mutants.yml" }]
checks = [{ command = "grep -rn PAT11 .github", by = "local" }]
captured = []

[[claim]]
id = "rule-43-05-python-reference"
says = "The Python reference's CER modes run on the kept copy or are removed with their docs, and the reference's tests pass."
artifacts = [{ path = "tools/ref/run.py" },
             { path = "tools/make_profile_vectors.py" }]
checks = [{ command = "python3 -B -m unittest discover -s tools/ref/tests -t tools", by = "local" }]
captured = []

[[claim]]
id = "rule-43-05-docs"
says = "No document names CER as a live dependency: the CI contract's section 11, the other contracts, the foundation, AGENTS.md, INITIATION.md and Epic 18 name CER only as where the store came from."
artifacts = [{ path = "docs/contracts/ci.md" },
             { path = "AGENTS.md" },
             { path = "docs/foundation.md" }]
checks = [{ command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []

[[claim]]
id = "rule-43-05-tests"
says = "No test, scan or comment expects CER's checkout, its repository or the pin."
artifacts = [{ path = "crates/pneuma-profile/tests/common/mod.rs" },
             { path = "crates/pneuma-scan/src/deps.rs" }]
checks = [{ command = "cargo test --workspace --locked", by = "local" }]
captured = []
```
