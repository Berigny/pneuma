# E08-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E08-T05](E08-T05-erase-one-and-gate-b.md), [E08-T06](E08-T06-recovery-key.md), [E08-T07](E08-T07-erasure-survives-restore.md) and [E08-T08](E08-T08-withdrawal.md).

## Tasks

1. Check each RULE-08 condition against the vault crate contract, the canary, the scenario and the ticket Results.
2. Re-run the canary, `erase-one` and the restore on a fresh checkout at the checked revision.
3. Check gate B's entry in `docs/decisions.md`, and the entries for questions 4, 7, 20 and 26.
4. Review CLAIM-08-01 to CLAIM-08-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [x] RULE-08-01 to RULE-08-08. Erasure leaves only listed traces, exports verify offline, a restore works from the recovery secret alone, and gate B is recorded in docs/decisions.md.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.
- [x] RULE-08-07. Gate B's result, holds or amended, is recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-08-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-08-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-b-recorded` is asserted at [E08-T05](E08-T05-erase-one-and-gate-b.md). If `epic-08-closure-ready` does not hold, `hence query why-not epic-08-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-08.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 09, 16, 17 and 22 each assert `epic-08-handoff-accepted` once this ticket is accepted.

If gate B was amended rather than held, CLAIM-08-01 clears only after the owner's amendment is recorded and the reviewer rechecks it. The original finding stays.

## Result

Open. The F5 milestone review is recorded, with no "must" finding and five "should" findings, which the owner decided on 2026-12-16 (item 7). Its nit fixes and the five "should" fixes are on the E08-T99 branch. The ticket is not done until CI passes on them and the owner's Mac step has run.

1. CI on GitHub Actions passed 10 of 10 jobs at E08-T07's merge `570d87f`, run 49741934003, the last run before the checked revision; the checked revision `979e0da` changes only E08-T07's record, and its run 49745636636 had not finished when this was written. On a fresh checkout at `979e0da` (`git worktree add --detach`), built from nothing into an empty target folder with rustc 1.100.1, in a debug build:
   - `cargo test --locked -p pneuma-vault --test canary --test recovery --test restore` passed 3 of 3, 6 of 6 and 8 of 8: the canary on both logs, the restore from the recovery secret alone after two erasures, and the erasure re-applied across a restore;
   - `cargo test --locked -p pneuma-synth --test erase_one --test restore_after_erase --test erasures` passed 2 of 2, 3 of 3 and 2 of 2: `erase-one` on `MemLog` and `SqliteLog`, `restore-after-erase`, and gate B;
   - `cargo test --locked -p pneuma-vault --test erasure --test anchor_file` passed 16 of 16 and 11 of 11, and `cargo test --locked -p pneuma-verify --test erasure --test withdrawal --test export` 2 of 2, 1 of 1 and 8 of 8.
2. Each RULE-08 condition against the evidence:
   - RULE-08-01. Each step closed on a CI run that passed, with its record pinned there: E08-T01 on 49295210411 at `9d34e0d`, E08-T02 on 49598875291 at `13f6404`, E08-T03 on 49665446059 at `33872ac`, E08-T04 on 49497136649 at `6faa862`, E08-T05 on 49693632861 at `92773f8`, E08-T06 on 49665446059 at `33872ac` (its own merge `5e2c0f4` found no macOS runner), E08-T07 on 49741934003 at `570d87f`, and E08-T08 on 49731146466 at `01dcf7f`. Each generator's `--check` passes in each run's `vectors` job. The `mutants` workflow passed over each step's pull request: runs 49292752232 (E08-T01), 49593379956 (E08-T02), 49661670035 (E08-T03), 49491837847 (E08-T04), 49690811098 (E08-T05), 49655161892 (E08-T06), 49738339306 (E08-T07) and 49728430700 (E08-T08). Each step's readings are in `docs/decisions.md`: "Readings of key-file rotation" and "Readings of the checkpoint, anchor file and export" (2026-12-14), "Readings of the erasure steps" (2026-12-15), and on 2026-12-16 "Readings of the erasure canary", "Readings of the recovery key", "Gate B: erasure replay holds", "Defaults taken: question 4's verifier part", "Readings of erase-one and gate B", "Readings of erasure across a restore" and "Readings of withdrawal". It holds.
   - RULE-08-02. E08-T01's record: a crash at each rotation step leaves a vault that opens, at most two generations, two key files and two recovery copies exist, and the previous key opens its file until the change ends. E08-T02's: a crash after each erasure step leaves a vault that verifies, and a retry finishes it. The review read each step's order (finding 03): step 1 writes `keys` without the data key before the change, the new key file and its copy precede the put, and a stale `keys.next` is overwritten at step 2. It holds.
   - RULE-08-03. E08-T03's canary on both logs, again with the anchor file listing tombstones at E08-T07's run, and on the fresh checkout (item 1); E08-T07's restore test after re-application. It holds for every file. The review found one trace outside the files: a capturer kept across an erasure still joins a later copy of the text to the erased record from its memory (L03, "should", for the owner).
   - RULE-08-04. E08-T02's and E08-T03's records: the result and the tombstone name the paste, and recall finds the paste and never the erased record. It holds as vault reading 71 reads it: through the fold's own grades a matched paste is Collapsed and skipped, so recall's test sets the paste's grade; that reading is the owner's.
   - RULE-08-05. E08-T04's record: the anchor file is checked after growth and at equal size, with each mismatch, and an export verifies in a fresh process; E08-T07's: the checks hold with tombstones listed. The review found the fresh process was never run over an export made after an erasure (L07), and `72fbc91` adds it. It holds.
   - RULE-08-06. E08-T06's record: a restore from the secret alone opens every surviving blob and neither erased one, no rotation reads the secret, the layout vectors R1 to R15 match, and the `msrv` and `deny` jobs passed in run 49665446059. It holds as written. The review found the secret restores reading but not the store key, so a restored vault cannot write a checkpoint or a new anchor file (L02, "should", for the owner).
   - RULE-08-07. Gate B is recorded in `docs/decisions.md` (2026-12-16) as holding, so no amendment to design 5 and 6 is written; E08-T05's record cites the seeded-erasure tests in run 49693632861. The byte re-checks ran in 57 of the 61 sessions; `819f371` names the other four (L08). State reading 56, the fold's acceptance of a prompt's erasure, is open for the owner. It holds.
   - RULE-08-08. E08-T07's record: each listed erasure a restored log lacks is re-applied before any read, with one `erasure-reapplied` event each, at each step of a stop too, and a restore with no later anchor reads and says it is unchecked. It holds. The new event is checked by nothing past the profile (L04, "should", for the owner), and a listed tombstone the restored log can never hold keeps it `Behind` at every open (L11).
3. The F5 milestone review is recorded in [finding 03](../findings/03-milestone-review.md), at `979e0da`. It found 16: no "must", 5 "should" and 11 nits. The "should" findings need the owner's choice, each with a recommended one: L01, a restore undoes the person's withdrawals made after the backup; L02, the store key is not recoverable from the secret; L03, a capturer kept across an erasure joins new copies to the erased record; L04, `erasure-reapplied` is unchecked; L05, a withdrawal leaves its matching copies served. Five nits are fixed and rechecked on the E08-T99 branch: L07 in `72fbc91`, L09 in `89f8b4b`, L08 in `819f371`, L10 in `0bb5839`, and L15 in this ticket's first criterion, which now names RULE-08-08. The fixes change tests and contract text only. After them these pass: `cargo fmt --check`, clippy with `-D warnings` over the workspace, the tests of `pneuma-verify`, `pneuma-recall` and `pneuma-synth`, `spl_lint.py`, `plan_walk.py --no-hence --offline --strict`, and `pneuma-scan leak` and `commits`.
4. The questions due in F5 are in `docs/decisions.md`: questions 20 and 26 on 2026-12-15 under "Readings of the erasure steps", question 7 on 2026-12-16 under "Readings of the recovery key", and question 4's verifier part on 2026-12-16 under "Defaults taken: question 4's verifier part", its fold part on 2026-12-07. Gate B's entry is "Gate B: erasure replay holds" (2026-12-16).
5. The claims, recorded in the [claim register](../claim-register.yaml):
   - CLAIM-08-01 is supported by findings 01 to 03, and no overturn condition is shown: replay after seeded erasures gives the written grades, and the byte re-checks name erased records, in CI and on a fresh checkout.
   - CLAIM-08-02 is supported for the vault's files, and its overturn condition is not shown: no file holds the canary text, salt or a key, and every hit lies in a listed class, after an erasure and after one re-applied across a restore. L03 is a trace in a capturer's memory, which the condition does not name.
   - CLAIM-08-03 is supported, and its overturn condition is not shown: the restore opens every surviving blob and no erased one, and no rotation reads the secret. L02 limits what the restore gives back.
6. The Hence step on the owner's Mac is pending, as Verification says, after CI passes on the fixes and the owner has seen the "should" findings. No overturn condition was shown, so the review supports asserting `contract-rules-hold`, `review-evidence-recorded` and `claim-08-01-reviewed` to `claim-08-03-reviewed`, and none of `erasure-replay-unproven`, `erasure-trace-unproven` or `recovery-restore-unproven`.
7. The owner decided the five "should" findings on 2026-12-16: "Take all five" (`docs/decisions.md`, `dc55438`). Each is fixed in its own commit on the E08-T99 branch, with a test that fails at the commit before it (finding 03 gives each recheck):
   - L04 in `4b9f6de`: an `erasure-reapplied` event's subject must be an `erasure` record in the fold's reference table (state reading 60), and the verifier refuses one whose tombstone is not in its batch (verify reading 21); `f95dd12` checks that the event a restore writes passes, as cargo-mutants called for.
   - L03 in `c3f9e26`: a resumed capturer forgets erased records in its copy index and every memory that could name one (capture reading 57); `44bed6a` checks that it keeps the live ones, as cargo-mutants called for.
   - L05 in `0dfd06a`: `Capturer::on_act` lists a withdrawal's served matching copies, and withdraws none (capture reading 58, W45).
   - L02 in `d07d289`: the key file becomes `pneuma-keys/1`, which seals the store key's seed, so a vault restored from the secret signs its checkpoints; `/0` files are still read (vault reading 80, V40-V44).
   - L01 in `3f5552f`: the anchor file becomes `pneuma-anchor/2`, which lists the person's withdrawals and restores, and a restored vault writes each its log lacks again; a `pneuma-anchor/1` file gives `ActsAgain::Unlisted` (vault reading 81, A43-A53).

   With these, RULE-08-03's trace in a capturer's memory (L03), RULE-08-06's restore that could not sign (L02) and RULE-08-08's unchecked event (L04) are closed, and no claim's overturn condition is shown. On the branch at `f95dd12`, an agent ran these, which support nothing until CI runs them: fmt and workspace clippy with `-D warnings`; the workspace tests in debug and release; the spike's tests; the Python reference suite, 602 tests; `check_vectors.py`, 16 generators; every `pneuma-scan` check and the commit scan of the branch; `spl_lint.py` and `plan_walk.py --no-hence --offline --strict`, 39 plans; and `cargo mutants --in-diff` over the fixes, as finding 03 says. The nits L06, L11 and L12 stay with the owner.

Checked revision: `979e0dade6e4ab1d0623885ebabc4a83a5ab5fd9` for the review and the fresh-checkout runs; the fixes are on the E08-T99 branch past it.

## Closed

**Closed on 2026-12-17.** The review's nit fixes and the owner's five decided fixes (L01 to L05, "Take all five", recorded in `docs/decisions.md`) were merged in `57715cf` from [pull request #37](https://github.com/Berigny/pneuma/pull/37), whose CI and mutants runs at `da02de5` passed 29 of 29 checks, and CI run 49820988352 at `57715cf` passed 10 of 10 jobs; the record is pinned at that commit. The Hence step ran on the owner's Mac at `57715cf` with Hence 0.7.0. It asserted `gate-b-recorded`, `contract-rules-hold`, `review-evidence-recorded` and `claim-08-01-reviewed` to `claim-08-03-reviewed`; no overturn condition was shown, so none of the three unproven facts was asserted. `finalise` is complete, the plan validates strictly, and `epic-08-closure-ready` derives. The rules claim and the gate B claim cite CI jobs whole; the review and handoff claims rest on the reviewer's Hence step, which an agent ran, so they stay defeasibly warranted.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-08"
goal = "Check the epic's rules against the evidence, re-run the canary, erase-one and the restores on a fresh checkout, record the milestone review and each claim's disposition, and hand off."
commit = "57715cfffe3d8208c78b145c9c0c6e536fdb4578"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-08-01-to-08"
says = "RULE-08-01 to RULE-08-08 hold: erasure leaves only listed traces, exports verify offline, a restore works from the recovery secret alone, and gate B is recorded in docs/decisions.md."
artifacts = [{ path = "development/epics/epic-08-erasure-and-recovery/epic-08.contract.yaml", sha256 = "996d524ad9d93456df4d5d1e5353a498b14180dffc1c5db0106ed8fa672a1e3b" }, { path = "crates/pneuma-vault/tests/canary.rs", sha256 = "0b487d31ec104db44999d1fc86a87013b7ed6730503802852e9e3d38f96368f2" }, { path = "crates/pneuma-vault/tests/recovery.rs", sha256 = "e24ee32f8498d58ad7aae9e656da501f31236629e501b74c2ff4bf992f6724a8" }, { path = "crates/pneuma-vault/tests/restore.rs", sha256 = "f90a210415b4fb9141c0b0af5ebe0e08cc2fe59f7fda468366dddb42c666b276" }, { path = "crates/pneuma-synth/tests/erase_one.rs", sha256 = "f23f4a7d1830005c1b63507d1dc10bf74851c2bc6f9aea3ee0dc719b8446c188" }, { path = "crates/pneuma-synth/tests/erasures.rs", sha256 = "1bd22e0ca1ae100ded9ed0225303388b5e470ea27ba015ef819757d52303e624" }, { path = "crates/pneuma-verify/tests/erasure.rs", sha256 = "e9fa6b9b1b6306105ee7f17d4ee159228b9b8153aaaabd20ef591fc94df2d5cf" }]
checks = [{ command = "cargo test --locked --workspace", by = "local" }, { command = "cargo test --locked --release --workspace", by = "local" }]
captured = [
  { run = "49820988352", job = "rust" },
  { run = "49820988352", job = "macos" },
  { run = "49820988352", job = "vectors" },
  { run = "49820988352", job = "no-network" },
  { run = "49820988352", job = "scan" },
]

[[claim]]
id = "review-evidence-recorded"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-08-erasure-and-recovery/findings/03-milestone-review.md", sha256 = "4bb95c86fa676aa9f71829de759c8a200205c4d70dd9e136345ef2f877117ec6" }, { path = "development/epics/epic-08-erasure-and-recovery/claim-register.yaml", sha256 = "ea5083ab7000cfe9c619d07ae56ecd6b7c187e9395ab92b16087546e5fa58f0a" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl\" --agent reviewer", by = "local" }, { command = "hence query require epic-08-closure-ready \"development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-08-erasure-and-recovery/findings/03-milestone-review.md", sha256 = "4bb95c86fa676aa9f71829de759c8a200205c4d70dd9e136345ef2f877117ec6" }, { path = "development/epics/epic-08-erasure-and-recovery/findings/SYNTHESIS.md", sha256 = "e7c6f697ae2f1ea9d9d11f2253f32f3d1c1f0ff465c7967b843ddfb7398d5e8c" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl\" --agent reviewer", by = "local" }, { command = "hence query require epic-08-closure-ready \"development/epics/epic-08-erasure-and-recovery/epic-08-erasure-and-recovery.spl\"", by = "local" }]
captured = []

[[claim]]
id = "rule-08-07-gate-b"
says = "Gate B's result, holds or amended, is recorded."
artifacts = [{ path = "docs/decisions.md", section = "Gate B: erasure replay holds", sha256 = "ef31dd4d9a0584e1fb0d800281b7c1c153e90474fe68dbdf5b64782465945839" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test erasures", by = "local" }]
captured = [
  { run = "49820988352", job = "rust" },
]
```
