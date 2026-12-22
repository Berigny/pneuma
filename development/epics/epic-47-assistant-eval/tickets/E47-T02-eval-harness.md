# E47-T02 · Run the probes against the vault and three baselines

## Record

```record
trace = "ticket-walk/0"
subject = "task:eval-harness"
context = "epic-47"
goal = "Proposal sections 4 and 5, second audit section 7.1. Run the probes against the vault and three baselines."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-47-02"
says = "Each probe runs against the vault, a plain similarity store, a recent window and a running profile, each given the same turns. The harness writes only ids, hashes and counts, and the same seed and revision give the same output."
artifacts = [
  { path = "spikes/assistant-eval/src/harness.rs" },
  { path = "spikes/assistant-eval/tests/harness.rs" },
  { path = ".github/workflows/ci.yml" }
]
```

## Summary

**Role** engineer. **Depends on** [E47-T01](E47-T01-synthetic-person.md).

**Origin** Proposal sections 4 and 5, second audit section 7.1. Read the [contract](../epic-47.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Drive each turn through the vault's real write path with the supplied clock, and through the idle pass where it exists.
2. Build the baselines: the same replies in a similarity store with the same similarity model and a fixed top k; the newest turns within a fixed token budget; and a profile rewritten after each chat by a fixed script over the generator's fact table, labelled an upper bound on freshness.
3. Score each probe with the proposal's measures and one-sided 95% bounds. Count the text handed to the model in bytes and in a fixed integer token estimate. Keep the hand-run reader stage out of CI and report it apart.

## Acceptance criteria

- [ ] RULE-47-02. Each probe runs against the vault, a plain similarity store, a recent window and a running profile, each given the same turns. The harness writes only ids, hashes and counts, and the same seed and revision give the same output.

## Verification

```sh
hence query explain ready-eval-harness development/epics/epic-47-assistant-eval/epic-47-assistant-eval.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test harness
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

Implemented on 2026-12-22, not yet closed: no CI run has passed on it, so the record stays unpinned.

**What was built.** The harness is `spikes/assistant-eval/src/harness.rs`, with the command `assistant-eval-harness` and its tests `tests/harness.rs`, documented in the spike's [README](../../../../spikes/assistant-eval/README.md#the-harness). It reads one generated person and gives every arm the same turns, period by period, before any probe after them. The vault arm drives the vault's real write path through the workspace's own crates, by path from the spike's manifest, on a log in memory in a throwaway folder: a project setting, then each turn by the path the generator names (hook: prompt, a tainted turn's page as a `web-fetch` tool use, the reply by the stop hook and its display copy; paste: the whole turn; card: the reply, after the chat's capture mode, then its shown hash), one capturer kept across the run, every reading from a clock the harness supplies from the person's times. After each chat the person withdraws the turn records of a retracted fact and erases those of an erased one, then the idle pass writes the events due at the head. Each probe runs through `recall`'s exact half at the probe's time and writes its use fact. The similarity store holds every turn under the similarity crate's test model and returns the top k (default 5, the similarity half's own limit) with no floor; the recent window returns the newest turns within 1024 estimated tokens; the running profile lists the facts the generator's table holds true after the probe's chat, and the header labels it the upper bound on freshness. Each answer is scored against the key: recall of the key, precision, stale values (and stale with the needed fact missing), correct and false abstention, retracted or erased facts returned, tainted turns returned, by kind, wording, simulated year and, for rare facts, age after 3, 12 and 60 months; each count with its one-sided 95% Clopper-Pearson bounds, computed exactly in integers, in hundredths of a percent. Text handed to the model is counted in bytes and in a fixed estimate, a quarter of the bytes rounded up. The output, `pneuma-assistant-eval-run/0`, holds only ids, hashes, counts and fixed names. CI's `vectors` job runs the tests in a new step, "The eval harness's tests".

**Design choices.** The spike depends on `pneuma-capture`, `pneuma-decide`, `pneuma-log`, `pneuma-match`, `pneuma-profile`, `pneuma-recall`, `pneuma-similar`, `pneuma-state`, `pneuma-store` and `pneuma-vault` by path, as the thin MCP spike does, and on `tempfile`; its lock file was started from the workspace's, so every shared crate is at the workspace's version, and `--locked` holds. No crate under `crates/` changed. It does not depend on `pneuma-synth`, which nothing may depend on; the text source over blobs is repeated, as the thin MCP spike repeats it. Every path runs under one client, since thin recall reads its caller's client only. The vault writes through a durability seam that never syncs, which changes no byte (a run with syncs gave the same bytes). Every seed and key the vault and capturer draw on is made from the person's seed, so two runs in different folders give the same bytes. The display copy is delivered on every hook turn because the stop hook alone gives a reply no witness, which grades it Collapsed; the Claude Code plugin delivers both. Use facts are written because the real caller writes them. The baselines keep everything they are given: the proposal gives them no grades, decay or taint, and the harness gives them no withdrawal or erasure either.

**Exceptions.** Not driven, because they do not exist yet: the similarity half of recall (the vault returns no inferred neighbours) and the idle pass beyond its due events; the header lists both under `vault_missing`, so a run's vault results are partial. Taint reaches the vault on the hook path only, since a paste or a card carries no tool use. Pasted turns stay out of the vault's recall, since no other path captures the same text. The prompt records of an erased fact's turns are not erased: recall never serves them, and the harness erases the turn records it maps. Two of the proposal's measures are not the harness's: the same hits under a second model waits for a second similarity model, and recall time and index size per simulated year belong to a timed run (E47-T04), since times would make the output differ between runs. The hand-run reader stage is not built and not in CI.

**Checks run locally by an agent, which support nothing until CI passes.** `cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked` (8 harness tests and 14 person tests passed; the harness tests take about 7 seconds in a debug build); `cargo clippy --all-targets --locked -- -D warnings` and `cargo fmt --check` on the spike; `pneuma-scan` leak, primes and deletes clean; `cargo test --locked -p pneuma-scan` passed. The default parameters, seed 47, ran in about 6 seconds in a release build, twice, to the same 413486 bytes, sha256 `71ff1e33fb1ddadfb83c2b6f6b981afd9351bda505a93ba9a8a77cf049bc787c`; five simulated years ran in about 62 seconds. The bounds were compared with exact rational Clopper-Pearson bounds worked in Python for eight cases, including the capture-card eval's 60 of 60 (95.1%) and 52 of 60 (77.2% to 93.2%).

**What would reverse it.** A run whose bytes depend on the folder, the machine's clock or the order of a hash map; an output line holding a word of a turn; or a baseline given less of the person's history than the vault.
