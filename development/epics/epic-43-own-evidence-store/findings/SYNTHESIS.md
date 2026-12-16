# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · The copy, and where CER's code meets the app's rules](01-copy-and-rules.md) | Open: three choices for the owner | E43-T01 copies the crates and keeps every byte; E43-T02 retires what is left of CER. |

## Resolution order

1. Copy the four crates, their tests and vectors, and switch the workspace to them. [E43-T01](../tickets/E43-T01-copy-crates.md)
2. Retire CER from CI, tools and docs, and remove the secret. [E43-T02](../tickets/E43-T02-retire-cer.md)
3. Review the claims and hand off. [E43-T99](../tickets/E43-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Whether the copied crates stay off the pure list with the lints they leave out named in their manifests, or a later ticket brings them up to the app's rules | The owner | An entry in `docs/decisions.md` that cites finding 01 |
| Whether `scan/kept.toml` is how the scan passes CER's vectors that are not UTF-8, not JSON or named for `epoch` | The owner | An entry in `docs/decisions.md`, or a change to the scan contract's reading 52 |
| What to do with mutants CER's tests miss in the copied crates, once the pull request's `mutants` run shows them: new tests in a later ticket, or exclusions with reasons | The owner | The run's report, and an entry in `docs/decisions.md` |
| Whether the `PAT11` secret is deleted once CI passes without it | The owner | E43-T02's Result |
