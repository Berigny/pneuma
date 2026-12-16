# E07-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E07-T08](E07-T08-three-turns-spine.md).

## Tasks

1. Check each RULE-07 condition against the vault and screen crate contracts, the spine and the ticket Results.
2. Run the spine on a fresh checkout at the checked revision, on MemLog and SqliteLog.
3. Check that questions 10, 14, 18, 24 and 25 each have an entry in `docs/decisions.md`, and that question 28 still stands at its default (`docs/decisions.md`, 2026-12-08), or that the owner's choice of the batch marker is recorded and RULE-07-09 dropped.
4. Review CLAIM-07-01 to CLAIM-07-03 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [x] RULE-07-01 to RULE-07-09. The three-turns spine passes checks 1-12 on MemLog and SqliteLog.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-07-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-07-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-07-closure-ready` does not hold, `hence query why-not epic-07-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-07.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 08, 09, 14, 15 and 20 each assert `epic-07-handoff-accepted` once this ticket is accepted.

An overturn condition shown in review is recorded here and asserted in the plan. The reviewer records the remediation fact only after rechecking the fix, and keeps the original finding.

## Result

Open. The F4 milestone review is recorded. The owner decided its two "must" findings and four "should" findings on 2026-12-14, and those six are fixed and rechecked on the E07-T99 branch after the review's other fixes (PR #15). The ticket is not done until CI passes on the fixes and the owner's Mac step has run.

1. CI on GitHub Actions is green at the last two revisions before the review: run 49217772565 at `fee28c3`, E07-T08's merge, and run 49220780038 at `3c0bc8c`, the checked revision, 10 of 10 jobs each. The review's fixes came after them. On a fresh checkout at `3c0bc8c`, built from nothing with rustc 1.100.1, `cargo test --locked -p pneuma-synth --test spine` passed 24 of 24 tests, checks 1 to 12 on `MemLog` and `SqliteLog`, in a debug build and again with `--release`.
2. Each RULE-07 condition against the evidence:
   - RULE-07-01. Each step closed on a CI run that passed, with its record pinned there: E07-T01 on 49027788723 at `a67028a`, E07-T02 on 49110570853 at `9f0cdef`, E07-T03 on 49130201003 at `ed34927`, E07-T04 on 48991871242 at `07f1352` and again on 49051907812 at `accdef1`, E07-T05 and E07-T06 on 49178351610 at `94049c6`, E07-T07 on 49187578098 at `5bb76d4`, and E07-T08 on 49217772565 at `fee28c3`. Each generator's `--check` passes in CI's `vectors` job, and here all 16 pass under `tools/check_vectors.py`. Each crate's local cargo-mutants run missed none, and the `mutants` workflow passed over each step's pull request: runs 48988262609, 49025596910, 49106901050, 49128725302, 49173576216, 49173828107, 49176523568 and 49215731732. Over the review's fixes, run locally, so supporting nothing by itself: cargo-mutants over their diff in the six crates (`--in-diff`, from `3c0bc8c` to `11877f7`) tested 53 mutants: 39 caught, 10 unviable, 3 missed and 1 timeout. The misses were test gaps: a paste's and a card's Debug form (K15) and the key store's path resolution walking past any error (K06), now killed by `357a98c` and `911e18f`. The timeout was an endless loop whose exclusion named the function K08 replaced; `f5daa7d` names the new one. A second run over those functions' mutants caught all 11 it tested. The questions due in F4 are in `docs/decisions.md`: question 25 under 2026-12-13's "Defaults taken" ("Durable writes on macOS"); question 14 under 2026-12-12's "Defaults taken" ("Secret-screen scope"), filed there by `021e26a` from inside the owner's list of that day (K24); questions 10 and 18 under 2026-12-14's "Defaults taken" ("Term normaliser v1" and "A `cites` parameter"); and question 24 under 2026-12-14's "Readings of the thin verifier" ("Signing between checkpoints"). Question 28 stands at its default: 2026-12-08's "Defaults taken" and "One time for two batches", and 2026-12-14's "Distinct batch times" for F4.4; no batch marker is chosen, so RULE-07-09 stays. Reading 42 is settled by E07-T06. Every step's readings are in `docs/decisions.md`, F4.1's since `11877f7` (K25).
   - RULE-07-02. E07-T01's record: the cipher's and formats' vectors V1 to V38 pass and round-trip, the Python reference opening what it seals; `short-key` and `long-key` refuse keys of 31 and 33 bytes; custody keeps at most two generations, the previous key opens its file during a change, and no KEK sits under a backup path. The review found a refused key store made its folder first (K06) and a stray copy of a live blob dropped its key (K03); both are fixed.
   - RULE-07-03. E07-T02's record: the counting seam shows `sync_durable` last before every receipt of a SQLite vault, fault points at each batch step lose nothing on both logs, and retries succeed only on identical bytes. The review found that receipts read back by `Written::Already` and `lookup` were never synced after a stop between `commit` and the sync (K04, "should"), as vault reading 23 said, though foundation 3.3 asks for the sync "before any receipt is returned". The owner chose the foundation's reading: fixed in `8ae166b`, the vault syncs once before returning receipts past the seq it has synced through, and the fault test counts those syncs.
   - RULE-07-04. E07-T03's record: a second delivery of a turn and of its prompt returns the original receipts, makes no blob file and leaves the log head unchanged, and both crash cases pass, on both logs; E07-T05's: re-ingesting through capture does the same; spine check 5 on both logs. It holds.
   - RULE-07-05. E07-T04's record: the six classes' vectors and properties pass, and hashes and citations are kept with zero leftovers; E07-T05's: each stream is screened before it is sealed; spine check 12: B's planted tool tokens are redacted, counted with zero leftovers and absent from the index. Not held at the checked revision. A private-key block after a header with no footer of its kind was sealed as it was (K08, fixed in `4e50010` with vectors S55 and S56). And the commonest forms of the six classes, such as a password in a JSON object, an upper-case env name, an indented PEM block or one inside a JSON string, and a provider key past 64 bytes, were sealed with zero leftovers (K10, "must"). The owner chose screen v2 under question 14: fixed in `ca7db67` and `bb1208b`, with vectors S57 to S78 and capture vector W12, each failing against screen v1. It holds with those fixes, pending CI.
   - RULE-07-06. E07-T03's record: an edited object row in a copy of `log.db` fails only its own hit, and an edited entry fails the open-time check; E07-T07's: each edit of an export, of its `pneuma.json` and of the vault it came from gives exactly its finding; E07-T08's: spine checks 9 and 10 on both logs. It holds. The review tightened the verifier: a blob erased after `as_of` is listed as erased (K17), and an export is read only up to its manifest's size (K22). Against it stood K01 ("must"): a committed record whose object row is gone had its blob and data key removed by the next start-up's sweep, so the blob was lost for good. Fixed in `deada4c` as the owner chose: the sweep decides what is held from the log's entries and does not run while the open-time check finds damage, and with the row back the blob verifies.
   - RULE-07-07. E07-T06's record: use facts never hold query words, and unknown terms leave the index byte-identical; spine check 7 on both logs. It holds; the byte-identity holds by recall's signature, which takes the index by shared reference (K19).
   - RULE-07-08. E07-T08's record: checks 1 to 12 pass on both logs, each outcome equal to the Python reference's, in the `rust` job in debug and release and in the `macos` job, CI run 49217772565; and again at `3c0bc8c` on the fresh checkout (item 1). It holds.
   - RULE-07-09. E07-T02's record: under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`; E07-T05's: two captures under a clock that repeats are two write batches to `pneuma-state`. Question 28 is at its default. It holds.
3. The F4 milestone review is recorded in [finding 04](../findings/04-milestone-review.md), at `3c0bc8c`. It found 25: 2 "must", 10 "should" and 13 nits. The owner decided K01 and K10, the "must", and K02, K04, K11 and K18 on 2026-12-14 (`docs/decisions.md`), and each is fixed and rechecked with a test that fails at `5784add`: `deada4c`, `5a904b3`, `8ae166b`, `12e04dd`, `54607e4` and `ca7db67`, with the follow-ups `d09c40a`, `bb1208b` and `3afbd52` that cargo-mutants called for, with their crate contracts' readings. Fifteen others are fixed, each with its test, which fails on the code at `3c0bc8c`, or, for the four changes to text only, by reading: K03, K06, K08, K09, K12, K13, K14 (the screen's part), K15, K16, K17, K20, K21, K22, K24 and K25, in `36950ac` to `f5daa7d` on the E07-T99 branch. K05, K07, K19 and K23 are recorded with their reasons; K23 goes to Epic 15. The first fixes are pushed as PR #15; CI on GitHub has not run on the decisions' fixes. Each was rechecked by its test failing at `5784add` and passing after, as the table says. After them, at `3afbd52`, and again after the records' commit that follows it, these pass: `cargo fmt --check`, clippy with `-D warnings`, `cargo test --workspace --locked` in a debug and a release build, the reference's 524 tests, `check_vectors.py` (16 generators), the `development/tools` tests, `spl_lint.py`, `plan_walk.py --no-hence --offline --strict`, `hand_mutants.py --check` with the six new screen mutants killed, and `pneuma-scan leak`, `deletes`, `primes`, `purity`, `deps` and `commits`. Run locally, so supporting nothing by itself: cargo-mutants over the decisions' diff in the four crates they change (`--in-diff`, from `5784add` to `d09c40a`) tested 200 mutants: 132 caught, 31 unviable, 30 missed and 7 timeouts. The misses were test gaps: the capturer's guard on an event's own write after a refused close (removed by `d09c40a`), 27 in the screen's JSON decoder (now vectors S70 to S78 and two unit tests, `bb1208b`, which also removes one equivalent arm) and two in init's check of `blobs/` (a new test, `3afbd52`). The timeouts were endless loops in the decoder, now excluded with their reason. Run again over the functions that missed, all are caught: 56 of 56 over `hex_digit`, `unit_at` and `escape_at`, and none missed over `json_strings`, `holds_records` and `on_event`. The pinned records of E07-T01 to E07-T08 whose files the fixes change show as changed since their commits, as `plan_walk.py` reports; they are pinned again when the fixes land.
4. The claims, recorded in the [claim register](../claim-register.yaml):
   - CLAIM-07-01 is supported by findings 01, 02 and 04, and no overturn condition is shown: the spine passes checks 1 to 12 on both logs in CI and on a fresh checkout.
   - CLAIM-07-02 was not supported as stated at the checked revision. Its overturn condition as written is not shown: no fault point loses a batch, and no re-delivery writes a second record. But K01, K02 and K04 were three ways to lose a committed batch that its text rules out. The owner decided each, and each is fixed and rechecked, with K11's refused closing prompt; the claim waits for CI on those fixes.
   - CLAIM-07-03's overturn condition is shown: at `3c0bc8c` a planted private key survived screening (K08). K08's fix is rechecked, so the remediation can be recorded. K10 showed the condition again under the plain reading of "the six classes"; the owner chose screen v2, and its fix is rechecked. `secret-screen-unproven` and its remediation are asserted in the plan by the owner's Hence step after CI, with this Result as their evidence; the reviewer here does not edit the plan.
5. The Hence step on the owner's Mac is pending, as Verification says, after CI passes on the fixes and the owner's decisions, with the asserts the claims above allow.

Checked revision: `3c0bc8caedee5ab7edd48d49cc92e7d9df5df20f` for the review and the fresh-checkout spine; the fixes and the owner's decisions are on the E07-T99 branch past it.

**Closed on 2026-12-14.** The review's fixes and the owner's decisions were merged in `e86bbd6` from [pull request #15](https://github.com/Berigny/pneuma/pull/15). Its CI runs 49273367211 and 49273375077 and its `mutants` run 49273375313 at `be94523` passed, and CI run 49275724031 at `e86bbd6` passed 10 of 10 jobs. The Hence step ran on the owner's Mac at `e86bbd6` with Hence 0.7.0. It asserted `contract-rules-hold`, `review-evidence-recorded` and `claim-07-01-reviewed` to `claim-07-03-reviewed`; then `secret-screen-unproven`, which K08 and K10 showed; then `claim-07-03-remediation-verified`, after the recheck of their fixes. It asserted neither `spine-unproven` nor `single-writer-unproven`, since neither overturn condition as written was shown. Completing `finalise` passed `hence plan validate --strict`, and `hence query explain epic-07-closure-ready` derives the closure, with CLAIM-07-03 cleared by its remediation. The pinned records of E07-T01 to E07-T08 cite files the fixes changed, so `plan_walk` reports them as changed since their pins; their Results stand as written. Each successor plan asserts `epic-07-handoff-accepted` as its first ticket starts ([backfill.md](../../../backfill.md)).

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `e86bbd6`, the ticket's merge, and citing the jobs of CI run 49275724031 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-07"
goal = "Epic 07 closes on its milestone review, with the three-turns spine passing checks 1 to 12 on both logs."
commit = "e86bbd6d0b9f56206884086ec987d1a3b7d360d8"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-01-to-09-spine"
says = "The three-turns spine passes checks 1-12 on MemLog and SqliteLog."
artifacts = [{ path = "crates/pneuma-synth/tests/spine.rs", sha256 = "149531dd641cd72a1786b137a104ca8284da3f77dc35eda33bae1265e762c075" }, { path = "crates/pneuma-synth/scenarios/three-turns.json", sha256 = "d2730edeba13346d4a582c9e87cc8746e146816f4396ce1c5709827d970507d4" }, { path = "docs/contracts/synth.md", section = "6. The spine", sha256 = "6ffa983ccbb9649ac74fb34edbb8e6964bcaaadebae39761692bc2d952459755" }]
checks = [{ command = "cargo test --locked -p pneuma-synth --test spine", by = "local" }, { command = "cargo test --locked --release -p pneuma-synth --test spine", by = "local" }]
captured = [{ run = "49275724031", job = "rust" }, { run = "49275724031", job = "macos" }]

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-07-vault-and-spine/findings/04-milestone-review.md", sha256 = "e1ff66e26b984aca29171a670abd4916fd6b96a664cadfd312b6fe77b3a712f6" }, { path = "development/epics/epic-07-vault-and-spine/claim-register.yaml", sha256 = "30258dd52b1caf71af39bbce120a07153a3b843f2982f04a0dfcc2708eb6f330" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\" --agent reviewer", by = "local" }, { command = "hence plan validate \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\" --strict", by = "local" }, { command = "hence query explain epic-07-closure-ready \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\"", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl", sha256 = "db16077343b3473c5b25dd17f2286f5377491aa819f3c68df848d60ffa944166" }, { path = "development/epics/epic-07-vault-and-spine/epic-07.contract.yaml", sha256 = "547f590db30131b020ba4e2b402c9829cc2bb0424e086161b509973804e85868" }]
checks = [{ command = "hence --version", by = "local" }, { command = "HENCE_AGENT=reviewer hence task complete finalise \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\" --agent reviewer", by = "local" }, { command = "hence plan validate \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\" --strict", by = "local" }, { command = "hence query explain epic-07-closure-ready \"development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl\"", by = "local" }]
captured = []
```
