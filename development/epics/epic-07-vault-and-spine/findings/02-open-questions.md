# Finding 02 · Questions 10, 14, 18, 24 and 25, and reading 42, are due in F4

- **Kind** Fact from the plan's open questions and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E07-T02, E07-T04, E07-T06, E07-T07, RULE-07-01 and CLAIM-07-03.

## What was checked

- Questions 10, 14, 18, 24 and 25 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner).
- [docs/decisions.md](../../../../docs/decisions.md), the entries of 2026-12-06 and 2026-12-07.
- The [decide crate contract](../../../../docs/contracts/decide.md#open-questions), "Open questions", on reading 42, and check 7 of [foundation 6.1](../../../../docs/foundation.md#61-the-spine-three-turns).

## What was found

| Question | Default, and where it is taken |
|---|---|
| 25, durable writes on macOS | `sync_durable` on `store/log.db-wal` after each `commit` and before the receipt, with CER unchanged. Taken at F4.2a ([E07-T02](../tickets/E07-T02-vault-writes.md)). Its cost per batch is measured on a Mac in [E20-T01](../../epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md). |
| 14, secret-screen scope | Keys, tokens and passwords only, in six declared classes, on every stream a capture seals. Per-class counts kept, leftovers counted, no fingerprint of any secret. Personal-data classes come later as a new screen version. Taken at F4.3 ([E07-T04](../tickets/E07-T04-secret-screen.md)). |
| 10, term normaliser v1 | The text view, then UAX #29 words, then std's lowercase, with no NFC. The normaliser version and std's Unicode version are part of the index identity. Taken at F4.5 ([E07-T06](../tickets/E07-T06-thin-recall.md)). |
| 18, a `cites` parameter | Add `cites?`, a decimal string, refused above 16 with `why_not: cites-above-16`. The cap itself was taken on 2026-12-06 with the codes-and-walks readings; F4.5 adds the parameter ([E07-T06](../tickets/E07-T06-thin-recall.md)). |
| Reading 42, a place at the core | Open. The decide set abstains `unknown-place` (L7-unknown-place-core), and spine check 7 expects that abstention. Foundation 5.10 and F4.5's deliverables list it among `pneuma-recall`'s refusals. F4.5 settles whether the tool refuses it before searching, and with which code; either way it returns no hit ([E07-T06](../tickets/E07-T06-thin-recall.md)). |
| 24, signing between checkpoints | Accept the unsigned tail. The verifier reports its length, never as a finding, and each finished idle-pass run writes a checkpoint (F10.1). Taken at F4.6 ([E07-T07](../tickets/E07-T07-thin-verify.md)). |

## Consequence

None of the five defaults is in `docs/decisions.md` yet; for question 18 only the cap of 16 is. Reading 42 has no default: F4.5 records its choice in decide.md and the spine test, and a refusal changes spine check 7 with it. Each ticket records its default there, or the owner's other choice, as RULE-07-01 requires. Question 25's alternative, an option in CER for the full-flush pragma, needs a CER change and a new pinned commit, so only the owner can choose it. Question 14 bounds CLAIM-07-03: the claim covers the six classes, not secrets in other formats, which design 11 says the screen can miss.
