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
