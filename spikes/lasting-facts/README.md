# Lasting facts

The prototypes of [Epic 52](../../development/epics/epic-52-lasting-facts/README.md), outside the shipped rules. No shipped crate uses anything here. The crate is its own workspace with its own lock file and reads the workspace's crates by path. It writes no record and changes no stored byte. Every word in its tests is made up.

| File | What it is |
|---|---|
| `src/prompt_pairs.rs` | [E52-T08](../../development/epics/epic-52-lasting-facts/tickets/E52-T08-prompt-pairs.md): prompts found by their own words and returned with their replies |
| `tests/prompt_pairs.rs` | Its tests, run by CI's `vectors` job |

```sh
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked --test prompt_pairs
```

## Prompt pairs

Shipped recall indexes replies, notes, decisions and supersessions. It never finds a fact that only the person's prompt holds. In [E47-T03's first run](../../development/epics/epic-47-assistant-eval/findings/01-first-run.md) that was 190 of 695 misses.

`PromptIndex` sits beside the shipped exact index and is built from the same log, one item at a time. It holds each of the person's prompts under the prompt's own id, with the same keyed term ids. It also reads the `prompt` field that each reply already carries, the other way round, so a prompt leads to its replies.

`pair_recall` looks a query up in both indexes and groups what it reaches by prompt. Each group gives one answer:

- **The reply that leads.** The version holding most of the query's words, then recall's own order (tier, then id). The shipped recall set still decides whether it is a hit and why a query abstains.
- **Its prompt**, attached, or the reason it is held back: `erased`, `withdrawn` or `unverified`, and, when prompts are graded, `collapsed`, `rolled-off` or `faded`.
- **Its siblings**: the reply's other versions, where recall would serve them.

A prompt with no reply to serve comes alone, with a label. An ungraded one comes after the replies, a graded one by its own tier:

| Label | When |
|---|---|
| `no-captured-reply` | No reply was captured |
| `reply-not-linked` | A reply of the same turn was captured but names no prompt, as when the prompt was delivered late |
| `reply-removed` | Every reply that names it is erased or withdrawn |
| `reply-not-served` | Graded only: a reply names it, and recall serves none for its grade or age |

The reply keeps its own grade, score and taint label. The prompt takes none of them.

### Graded prompts

`PromptIndex::new` grades no prompt, as the fold grades none. `PromptIndex::graded` grades each as a reply is graded ([decision](../../docs/decisions.md#prompts-are-graded-as-replies-are)), with `pneuma-grade`'s own levels, grades, windows and fade ticks. E52-T07 measures both.

| Count | Items a prompt can have |
|---|---|
| Intact | The six checks; provenance needs all five labels |
| Linked | Its turn id, which no other prompt shares; a reply that names it; the turn before that reply |
| Constraint | The transcript's copy, given to `PromptIndex::transcript`, equal in bytes to the prompt before the screen |
| Adaptation | The project's capture switched on; the person's next prompt |

A prompt with no transcript copy is Collapsed, so it finds nothing and is held back from its reply. In a chat's first, middle and last turn, a prompt with its copy has the same counts as its reply.

### Readings taken here

1. **Whose words.** Only a prompt whose origin is `person` is found by its words. An automated one is attached to its reply and marked, never found. A card or a paste never adds a prompt, even when its text quotes one.
2. **Removed records support nothing.** When the only version holding a word is withdrawn, erased or fails its check, no other version answers for it. A reply reached only through its prompt's words needs the prompt to pass its check too.
3. **A removed reply does not remove the prompt.** The person took back the reply, not their own words, so the prompt stands alone.
4. **Age.** An ungraded prompt goes with its reply: when recall skips every reply for its grade or age, the prompt is skipped as well. With no reply, nothing ages it. A graded prompt ages by its own grade, whether or not its reply is served.
5. **Scope.** A link holds inside one read scope. A turn that names another scope's prompt is returned with no prompt.
6. **Limit.** The limit counts answers, not versions.
7. **The transcript's copy** is compared by the vault's keyed hash of the exact bytes. Capture compares a reply's display copy after a normalisation, which a stored hash cannot do.

### What the product would need

These are for the owner's decision after [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) measures the effect.

- **A way to withdraw a prompt.** Capture refuses the person's withdrawal of a prompt with `record`. The vault accepts one written past capture, but the fold refuses it with `unknown-record` and can then read no later item. No shipped path writes one today. Recall must not serve prompts until the person can take one back. The test `a_withdrawn_prompt_finds_nothing_until_restored_and_the_fold_refuses_the_act` shows both refusals.
- **A rule for prompts that stand alone.** The recall set takes graded records only, so plain code decides these here. The product needs a version of the set that covers them, including how they age.
- **Use facts that name prompts.** `pair_recall` returns no use fact, so a later reply that quotes a served prompt credits nothing.
- **A logged witness for a prompt.** The fold takes no witness event for one, so the prototype is given each transcript copy and logs nothing. A graded index therefore cannot be rebuilt from the log alone. An ungraded one can.
- **Grade events for prompts**, under a new rule version, and acts that may name one. Until then a prompt gains nothing from the person copying, opening or attaching it.

One limit on siblings: only the version carried forward gains the next prompt. The others stay Collapsed until the person uses them, so most answers show no sibling.

The effect on recall is not measured here. That is E52-T07's work.
