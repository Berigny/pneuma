# E44-T05 · Measure promotion and decay before choosing a rule

## Record

```record
trace = "ticket-walk/0"
subject = "task:counting-replay"
context = "epic-44"
goal = "Audit §§5.1–5.2, 6, 8.2 case G-T1 and design §12 items 1 and 2. Measure promotion and decay before choosing a rule."
commit = "a13f4524d4d8be0face5ca29965700dc3d0f28ee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-44-05"
says = "CI reproduces the current and candidate grade histories and boundary cases from synthetic fixtures. The comparison distinguishes outbound evidence from independent uptake and does not change the shipped rules."
artifacts = [
  { path = "crates/pneuma-grade/tests/counting_replay.rs", sha256 = "8fa0084427cc2a5669d3a883d10fbec0d25fd9cc8d7f6d6ff59b11a34381113c" },
  { path = "docs/contracts/grades.md", sha256 = "5a95233f4d53c90db7e373906a5401d320c932bbb574d85d2f178940d13a3fa3" },
  { path = "development/epics/epic-44-replay-and-admission/findings/02-counting.md", sha256 = "ee27da8ff637a555c2c60944f4bb2565ff5262d2c4d1900abc9eb581e2bca260" }
]
captured = [
  { run = "51477913622", job = "rust", test = "pneuma-grade::counting_replay::distributions_keep_grade_and_recall_state_separate", report = "686fe238c6dd62a7c404ac540dd25ebfe6385f5f6584b6950ca076248392c887" },
  { run = "51477913622", job = "rust", test = "pneuma-grade::counting_replay::later_uptake_counts_once_per_joined_family_and_ignores_unsupported_sources", report = "686fe238c6dd62a7c404ac540dd25ebfe6385f5f6584b6950ca076248392c887" },
  { run = "51477913622", job = "rust", test = "pneuma-grade::counting_replay::one_four_and_seven_day_buckets_apply_rolloff_expiry_and_two_to_four_ticks_at_boundaries", report = "686fe238c6dd62a7c404ac540dd25ebfe6385f5f6584b6950ca076248392c887" },
  { run = "51477913622", job = "rust", test = "pneuma-grade::counting_replay::three_outbound_quotes_can_promote_at_write_and_the_candidate_preserves_counts", report = "686fe238c6dd62a7c404ac540dd25ebfe6385f5f6584b6950ca076248392c887" }
]
```

## Summary

**Role** engineer. **Depends on** E44-T03.

**Origin** Audit §§5.1–5.2, 6, 8.2 case G-T1 and design §12 items 1 and 2. Read the [contract](../epic-44.contract.yaml), [claim register](../claim-register.yaml) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Reproduce the three-outbound-citations and next-prompt case against current rules. Compare baseline with a cap until later verified use or a qualifying personal act. Vary session family, witness, inbound reuse, first/middle/last turn and model-written note. Keep multiplicities intact.
2. Report grade distributions on write, after a period and after 30 days. Test both sides of period boundaries and compare the 1, 4 and 7 day settings with 2, 3 and 4 ticks. Keep real-world calibration with E33-T02.
3. Present exact fractions, display scores, affected records and a retain-or-change recommendation. A changed rule needs an owner decision, a new version, distinct vectors and replay of old logs before freeze.

## Acceptance criteria

- [x] RULE-44-05. CI reproduces the current and candidate grade histories and boundary cases from synthetic fixtures. The comparison distinguishes outbound evidence from independent uptake and does not change the shipped rules.

## Verification

```sh
hence query explain ready-counting-replay development/epics/epic-44-replay-and-admission/epic-44-replay-and-admission.spl
cargo test --locked -p pneuma-grade --test counting_replay
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

The synthetic replay compares the shipped grade calculations with a candidate cap at level 2 before the first qualifying later use or personal act. The eleven cases cover outbound quotes, joined families, witnesses, id-only and verified inbound use, first and last turns and a model-written note. The boundary cases cover 1-, 4- and 7-day buckets with 2, 3 and 4 fade ticks. The finding records exact products, display scores and distributions. [Finding 02](../findings/02-counting.md)

The candidate runs only in the integration test. The test supplies counted items and grade histories, while E44-T03 covers log replay. The recommendation is to retain the shipped rules pending calibration in E33-T02. A changed rule needs an owner decision and its own version and replay evidence.

The Rust job at `a13f452` passed all four named tests in debug and release. The macOS job was cancelled before starting. No real-chat calibration ran. The pinned examples would need review if the treatment of a counted item or a period boundary changed. Hence 0.7.0 was used through WSL. [Rust job](https://github.com/Berigny/pneuma/actions/runs/51477913622/job/159083071594) · [Test report](https://github.com/Berigny/pneuma/actions/runs/51477913622/artifacts/17724282638)
