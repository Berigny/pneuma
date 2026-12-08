# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · What a Mac needs to build and check pneuma](01-mac-requirements.md) | Open: the Mac is not set up | E18-T01 records the versions and the local checks on the Mac. |
| [02 · Hence 0.7.0 validates every plan on Linux; the Mac run is still to do](02-hence-linux-run.md) | Open: passes on Linux, Mac run to do | E18-T02 validates every plan on the Mac, and E18-T03 runs the backfill there. |

## Resolution order

1. The owner sets up the Mac and grants it read access to CER. [E18-T01](../tickets/E18-T01-mac-checkout.md)
2. Install Hence, record its version and validate every plan. [E18-T02](../tickets/E18-T02-hence-validation.md)
3. Run the backfill and check the closures. [E18-T03](../tickets/E18-T03-backfill-done-work.md)
4. Review the claims and hand off. [E18-T99](../tickets/E18-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Read access to CER from the Mac, with no token in the repository | The owner | E18-T01's Result records that the fetch worked |
| The Hence version every plan keeps | The owner | The version in E18-T02's Result |
