# E66-T01 · Measure prior context in a scripted chat

## Record

```record
trace = "ticket-walk/0"
subject = "task:chat"
context = "epic-66"
goal = "Owner request for a synthetic chat with selected prior context. Measure prior context in a scripted chat."
commit = "a1acbbdf5161fb1512a0e628e906dd6a5c5430fa"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-66-01"
says = "Compare normal recall with verification once per source per immutable read. Require equal decisions and citations. Count vault checks and measure complete chat turns, separating API time. Exercise missing and conflicting evidence."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "b7bf8151a13c2a0ce076b9d0690150ed23a0b8d81a29f30c20900df1eb52bb25" },
  { path = "spikes/assistant-eval/src/harness/chat.rs", sha256 = "8b91e7739ee0c41d4fc2682d09ae972cd6e1d5c6f489a6512184189c7c063f0b" },
  { path = "spikes/assistant-eval/src/bin/turn-recall.rs", sha256 = "35f70c5d46ff61de79a5048b7d34c202e0485eab6ced1fcab6ec79e2f2f91f97" },
  { path = "spikes/turn-chat/trial.mjs", sha256 = "15c228d8cc81bbc61708898a54a17ec82893c31e74802212b5c564976bef6e76" },
  { path = "spikes/turn-chat/trial.test.mjs", sha256 = "7e1ab274489d754b3184537750634481c61af19aa3c466bf735541b08acdeb63" },
  { path = "spikes/turn-chat/viewer.mjs", sha256 = "38413f351411efae738e7917654c6caf4046840736e8a6424fec0e731d6af3c0" },
  { path = "spikes/turn-chat/app.js", sha256 = "d6bfedab80c06418a7f71458bab9cebc91b5971663da4383f6058d6bf6174db8" },
  { path = "spikes/turn-chat/style.css", sha256 = "6c53d640afa03d942d6b2d627acc44208b2355577a7fe9035d9dd0419bb3add0" },
  { path = "spikes/turn-chat/README.md", sha256 = "50f6de06738cbe1a852c1b8355e06529b978e366ceeabdaeefb2a80b34de03dd" },
  { path = ".github/workflows/turn-chat.yml", sha256 = "9de0a536fefc0b234b6cb19dcaac152d09434a26d69a1f5c9e0fd8c652c96def" },
  { path = "development/epics/epic-66-turn-recall/findings/01-chat.md", sha256 = "ebd63b287a66dc24be12595811e1880794f4d74ab8581945150b1e4648e124db" }
]
captured = [
  { run = "52067644061", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::failures_propagate_and_a_new_read_rechecks_the_same_id", report = "5c13615500d669e10d03d11ecc5ee8354ab332d5b779db8a4a49bf0af8f1e6b0" },
  { run = "52067644061", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::same_ordered_hits_and_citations_with_fewer_checks_only_on_overlap", report = "5c13615500d669e10d03d11ecc5ee8354ab332d5b779db8a4a49bf0af8f1e6b0" },
  { run = "52067644061", job = "vectors", test = "pneuma-assistant-eval::lib::harness::chat::tests::matched_script_captures_the_same_pairs_and_withholds_missing_or_disputed_tags", report = "5c13615500d669e10d03d11ecc5ee8354ab332d5b779db8a4a49bf0af8f1e6b0" }
]
checks = [
  { command = "node --test spikes/turn-chat/trial.test.mjs", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [scope and limits](../findings/SYNTHESIS.md), [contract](../epic-66.contract.yaml) and [claim register](../claim-register.yaml).

## Tasks

Run offline with a throwaway vault. Test the manual provider path with a bounded script only. Keep keys away from the browser, the ledger and logs. Distinguish retrieval, message delivery, provider answers and capture.

## Acceptance criteria

- [x] RULE-66-01. Compare normal recall with verification once per source per immutable read. Require equal decisions and citations. Count vault checks and measure complete chat turns, separating API time. Exercise missing and conflicting evidence.

## Verification

```sh
hence query explain ready-chat development/epics/epic-66-turn-recall/epic-66-turn-recall.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat
```

## Result

The [chat comparison](../findings/01-chat.md) reduced retrieval checks from 27 to 20. The four-topic turn improved more consistently than a complete chat. The provider run is a separate observation.

[CI run 52067644061](https://github.com/Berigny/pneuma/actions/runs/52067644061) passed on main at a1acbbd. Each named case passed twice in the vectors job. The [separate API trial](https://github.com/Berigny/pneuma/actions/runs/52067675659) passed all ten turns in both arms on that revision. Total API time differed by more than the entire retrieval time. The offline measurement and manual run remain separate from the named CI results.
