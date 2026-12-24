# E52-T08 · Return a prompt with its reply

## Record

```record
trace = "ticket-walk/0"
subject = "task:prompt-pairs"
context = "epic-52"
goal = "E47-T03's finding that recall never serves the person's own words. Return a prompt with its reply."
commit = "71c65bef9a25cae31cdba18a6c8545920a76285e"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-08"
says = "A query term found in a prompt returns the turn that names that prompt, with the prompt attached, as one answer, and other versions of the reply as siblings under it. A prompt with no captured reply is returned alone and labelled. Neither takes the other's grade or taint label, and nothing is indexed under a record that is not its own text. Where prompts are graded, each is graded from its own evidence on the reply's scale, with the transcript's copy as its witness."
artifacts = [
  { path = "spikes/lasting-facts/README.md", sha256 = "c560aa71e5fbd2876b7517a48d347e2eb3f6a1298828abf4717089c199d08da9" },
  { path = "spikes/lasting-facts/src/prompt_pairs.rs", sha256 = "d3e951d95541846c8e33593d225a86b1054cf9723aa4bd72988bd75e699f6256" },
  { path = "spikes/lasting-facts/tests/prompt_pairs.rs", sha256 = "cd16a353d6ffb51efe833569c06973873cb4e658b9d1ac64af9f982ab7021b87" }
]
captured = [
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_term_only_in_the_prompt_returns_its_reply_with_the_prompt", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_term_only_in_the_reply_returns_the_reply_with_its_prompt", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_term_in_both_and_a_term_in_each_give_one_answer", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::versions_of_one_reply_are_one_answer_with_the_others_as_siblings", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_prompt_with_no_captured_reply_is_returned_alone_and_labelled", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_tainted_reply_keeps_its_label_and_the_prompt_takes_none", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_reply_takes_nothing_from_its_prompts_grade", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_prompt_with_its_transcript_copy_scores_as_its_reply_does", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_prompt_with_no_transcript_copy_is_collapsed_and_never_served", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" },
  { run = "51524839614", job = "vectors", test = "pneuma-lasting-facts::prompt_pairs::a_witness_alone_does_not_lift_a_prompt", report = "d2a77b84e7286a222416007200ec1ab177a1ec33d97693c2cefff3867dbd80b7" }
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
5. Grade prompts as replies are graded, behind a switch, so that E52-T07 can measure it on and off ([decision](../../../../docs/decisions.md#prompts-are-graded-as-replies-are)). The transcript's copy of a prompt is its witness. Test each count against the reply's own in the fold.

## Acceptance criteria

- [x] RULE-52-08. A query term found in a prompt returns the turn that names that prompt, with the prompt attached, as one answer, and other versions of the reply as siblings under it. A prompt with no captured reply is returned alone and labelled. Neither takes the other's grade or taint label, and nothing is indexed under a record that is not its own text. Where prompts are graded, each is graded from its own evidence on the reply's scale, with the transcript's copy as its witness.

## Verification

```sh
hence query explain ready-prompt-pairs development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test prompt_pairs
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `71c65be`.** Main's CI run [51524839614](https://github.com/Berigny/pneuma/actions/runs/51524839614) passed every job at that commit. The record cites ten of the `vectors` job's prompt-pair tests from its test report, each with result `ok`: three for a term found in the prompt, in the reply and in both, one for versions as siblings, one for a prompt with no captured reply, two for grades and taint labels kept apart, and three for grading from the prompt's own evidence. The run holds 38 prompt-pair tests in all; eight of them are Epic 58's fact-support cases and are not this ticket's.

What the closing does not change: every finding below stands. Graded prompts still cannot be replayed from the log alone, the person still cannot withdraw a prompt, and the effect on the Epic 47 measures is still not run. Whether shipped recall serves prompts is decided after [E52-T07](E52-T07-prototype-rerun.md).

**Built (2026-12-23), not yet closed.** The prototype is `spikes/lasting-facts/`, and its [README](../../../../spikes/lasting-facts/README.md) gives the behaviour, the readings taken and what the product would need. Nothing under `crates/` changed. CI's `vectors` job runs the tests.

**What was checked.** Thirty tests cover every case of tasks 3 to 5, each written through the capturer into a vault, except the few batches thin capture has no event for. For a chat's first, middle and last turn, a graded prompt's counts equal its own reply's in the fold: scores 60, 120 and 48, as in design section 5. By hand, each of 23 behaviours was broken in turn before grading and a test failed for each. Then each of 23 grading behaviours was broken: a test failed for 22, and the last changes nothing, since a chat's setting is held under the chat's own key.

**What was found.**

- The person cannot withdraw a prompt. Capture refuses it, and the fold refuses one written to the vault and then reads no later item. Shipped recall must not serve prompts until this works.
- The recall set takes graded records only, so plain code decides whether a prompt that stands alone is served.
- With grading on, a prompt with no transcript copy is Collapsed: it finds nothing and is held back from its reply. A client that gives no transcript gains nothing from this index.
- A session's first prompt is Thin at best and rolls off within four days, as a first reply does. Grading alone keeps no fact for years; that is [E52-T04](E52-T04-lasting-class.md)'s.
- **Grading cannot yet be replayed from the log alone.** The fold has no witness event for a prompt, so the prototype is given each transcript copy and logs nothing. A rebuild needs the copies given again. Ungraded, a rebuild from the log gives the same answers. The shipped version must log the witness.
- Most replies have one version recall would serve, since only the version carried forward gains the next prompt.

**Not run.** The effect on the Epic 47 measures, which is [E52-T07](E52-T07-prototype-rerun.md)'s.

**What would reverse it.** An answer that rests on a withdrawn, erased, unverified or out-of-scope record; a prompt shown with its reply's grade or label; an ungraded index that differs when rebuilt from the log; or a graded prompt whose counts differ from its reply's on the same evidence.
