# Evidence for Epic 47

The second audit (2026-12-21, sections 7 and 8) proposes a three-year synthetic persona and reports results from its own prototype: rare facts 0% for the current design against 100% with lasting facts, paraphrase 0% against 75%, and about 732 tokens a turn. Those numbers are the audit's model, not a run of this repository, so this epic measures them.

The [proposal](../../../../docs/proposed-assistant-eval.md) fixes the method: retrieval is scored against a key from the generator's own fact table, with no model in the loop, so every run replays from its seed. A stage that asks a model to answer from the returned records is optional, run by hand outside the `no-network` job and reported apart, with the reader and its prompt fixed for every arm. The audit's fourth arm, a client's built-in memory, belongs to that hand-run stage only.

Design section 5 predicts the first finding: an established record takes a fade tick every seventh period and leaves recall after three, 80 to 84 days after its write, unless use renews it.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A result cannot be reproduced from its seed and revision, a key was derived from the system under test, or a baseline was given less of the person's history than the vault. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

A report answers each question of the [proposal](../../../../docs/proposed-assistant-eval.md) with numbers for the vault and each baseline, at a named revision, from a seed anyone can rerun. Every confirmed gap has its smallest synthetic case. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
