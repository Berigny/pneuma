# E65-T04 · Keep erased corrections from restoring a stale current answer

## Record

```record
trace = "ticket-walk/0"
subject = "task:continuity"
context = "epic-65"
goal = "Owner follow-up to Epic 64. Keep erased corrections from restoring a stale current answer."
commit = "8d5af616c785d5e189c3a3eb8a5dde4045424ee1"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-65-04"
says = "Compare the earlier guard with a conservative reader under loss of part or all of a correction. Verify historical cuts, current silence, positive recovery and collateral losses on matched unrelated changes, including replay."
artifacts = [
  { path = "spikes/assistant-eval/tests/correction_scope.rs", sha256 = "80dc3c2a2c23eb908ab6d85ead184dc57cccc2aa52551fb0f377a1894db8896c" },
  { path = ".github/workflows/ci.yml", sha256 = "d3b8068a7786cf37d59cac679a8087413aaac0d7f9c2ee95a6d0680b389febaa" },
  { path = "spikes/assistant-eval/tests/correction_scope/continuity.rs", sha256 = "35213009c148bb183cc10ee65c0638f1f678618466f54a6e756139039ff078f6" },
  { path = "development/epics/epic-65-retrieval-continuity/findings/04-continuity.md", sha256 = "f6a95b6aef212f9206a6a4330d7b9e1387a334349b71c6c229f8eb382921c444" }
]
captured = [
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::fresh_confirmation_and_explicit_change_back_survive_other_read_scope_loss", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::loss_of_newer_disagreement_revives_a_separate_sessions_older_report", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::fresh_undated_home_and_work_confirmations_are_attributed_after_loss", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::partial_correction_and_predecessor_loss_do_not_revive_the_old_answer", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::late_roster_reply_cannot_revive_a_pre_loss_prompt_on_replay", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::prompt_only_refusal_and_capture_gaps_break_confirmation_on_replay", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::loss_of_newer_roster_conflict_requires_a_fresh_binding", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::equal_surviving_cuts_cannot_distinguish_stale_recapture_from_real_change_back", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::roster_conflicts_veto_through_the_completion_cut", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::replay_and_later_loss_end_the_specific_confirmation", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" },
  { run = "52036532417", job = "vectors", test = "pneuma-assistant-eval::correction_scope::continuity::reconfirmation::unbound_stale_and_conflicting_confirmations_stay_silent", report = "d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-65.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Test both erasure orders, surviving single sides, cross-session recapture, corroboration, new direct current confirmation, actual change back, independent disagreement and distinct subjects. Do not retain erased bytes, hashes derived from them or hidden subject links. Separate dated reports from authority for current use. Admit uncertainty explicitly when histories become indistinguishable.

## Acceptance criteria

- [x] RULE-65-04. Compare the earlier guard with a conservative reader under loss of part or all of a correction. Verify historical cuts, current silence, positive recovery and collateral losses on matched unrelated changes, including replay.

## Verification

```sh
hence query explain ready-continuity development/epics/epic-65-retrieval-continuity/epic-65-retrieval-continuity.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test correction_scope
```

## Result

The [comparison](../findings/04-continuity.md) withheld all 12 stale returns after in-scope loss, at the cost of 12 useful answers. A fresh scoped confirmation could support attribution in that exchange. Automatic recovery remains unsafe in indistinguishable histories.

[CI run 52036532417](https://github.com/Berigny/pneuma/actions/runs/52036532417) passed on main at 8d5af61. The cases exercise the loss of corrections, disagreements, indistinguishable histories and the limits of a new confirmation under replay.
