# E52-T08 · Return a prompt with its reply

## Record

```record
trace = "ticket-walk/0"
subject = "task:prompt-pairs"
context = "epic-52"
goal = "E47-T03's finding that recall never serves the person's own words. Return a prompt with its reply."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-08"
says = "A query term found in a prompt returns the turn that names that prompt, with the prompt attached, as one answer, and other versions of the reply as siblings under it. A prompt with no captured reply is returned alone and labelled. Neither takes the other's grade or taint label, and nothing is indexed under a record that is not its own text."
artifacts = [
  { path = "spikes/lasting-facts/README.md" },
  { path = "spikes/lasting-facts/src/prompt_pairs.rs" },
  { path = "spikes/lasting-facts/tests/prompt_pairs.rs" }
]
```

## Summary

**Role** engineer. **Depends on** [E52-T01](E52-T01-facts-proposal.md).

**Origin** [Finding 01](../findings/01-proposal.md), section 3, and the owner's direction that a prompt and its reply need a direct relationship. In E47-T03's first run, 190 of the 695 misses (27%) were facts found only in the person's own words. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Build a candidate index under `spikes/lasting-facts/`, outside `pneuma-recall`, that also holds each `Prompt` record's redacted text under the prompt's own id. Create the spike if E52-T02 has not.
2. Follow the link the turn already holds, its `prompt` field, from a prompt to the turns that name it. Return each turn with its prompt as one answer. Write no new link and change no stored byte.
3. Test:
   - a term only in the prompt, only in the reply, and in both, which gives one answer;
   - two versions of a reply to one prompt;
   - a prompt whose reply was not captured;
   - a tainted turn, a withdrawn or erased prompt, and a withdrawn or erased reply;
   - a card and a paste, which have no prompt and are returned without one;
   - a prompt in another read scope, which is never returned.
4. Keep a prompt relayed by a model out of the index: only a `Prompt` record written from the client's own data is the person's words.

## Acceptance criteria

- [ ] RULE-52-08. A query term found in a prompt returns the turn that names that prompt, with the prompt attached, as one answer, and other versions of the reply as siblings under it. A prompt with no captured reply is returned alone and labelled. Neither takes the other's grade or taint label, and nothing is indexed under a record that is not its own text.

## Verification

```sh
hence query explain ready-prompt-pairs development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test prompt_pairs
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Built (2026-12-23), not yet closed.** The prototype is `spikes/lasting-facts/`, and its [README](../../../../spikes/lasting-facts/README.md) gives the behaviour, six readings and what the product would need. Nothing under `crates/` changed. CI's `vectors` job runs the tests.

**What was checked.** Twenty tests cover every case of task 3 and task 4, each written through the capturer into a vault, except the few batches thin capture has no event for. By hand, each of 23 behaviours was broken in turn, and a test failed for each.

**What was found.**

- The person cannot withdraw a prompt. Capture refuses it, and the fold refuses one written to the vault and then reads no later item. Shipped recall must not serve prompts until this works.
- The recall set takes graded records only, so plain code decides whether a prompt that stands alone is served.
- Most replies have one version recall would serve, since only the version carried forward gains the next prompt.

**Not run.** The effect on the Epic 47 measures, which is [E52-T07](E52-T07-prototype-rerun.md)'s.

**What would reverse it.** An answer that rests on a withdrawn, erased, unverified or out-of-scope record; a prompt shown with its reply's grade or label; or an index that differs when rebuilt from the log.
