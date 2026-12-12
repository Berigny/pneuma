# Finding 02 · Records from the start, and a baseline for past code

- **Kind** Plan, 2026-12-12. The owner asked how to build code as records with the upper ontology from now on, and how to treat past code, then asked for it as tickets.

## Going forward

1. **Make strict establishment possible ([E42-T03](../tickets/E42-T03-ci-capture.md)).** A check counts as captured when GitHub's own record of a CI run, which no model can write, shows the named job passed at the record's commit. No new store is needed.
2. **Make records block a merge ([E42-T04](../tickets/E42-T04-rust-and-ci.md)).** CI runs the records and the plans on the Rust engine.
3. **Open every ticket with its record ([E42-T09](../tickets/E42-T09-records-at-open.md)).** Its claims start unknown and rise as evidence arrives. Changes to pneuma itself walk the transformative path: the proposed change, the decision that rules on it, its integration into code and tests, and its observed operation on main.
4. **Run the records through the real subject walk.** `plan_walk` hand-rolls what E34-T08 and E34-T09 are meant to build. Running the project's tickets through them tests Epic 34 ([E42-T05](../tickets/E42-T05-ticket-kind.md)).
5. **Keep the project's records in pneuma** once the vault and ingester exist (Epic 07).

Claims sit at the level of a contract rule or case id, not a function or file.

## Past code

- Only Epics 01 to 06 have built code. Later epics are plans, and their tickets open with records.
- A baseline record per finished epic ([E42-T08](../tickets/E42-T08-baseline-built-code.md)), pinned at the commit its CI run passed, can be strictly established in hindsight from that run.
- Where a Result names no run or artifact, the claim stays unknown. Nothing is rewritten, and old code gets a record when it is next changed.

## Prerequisites

Records must pin to a commit and to a section of a file ([E42-T07](../tickets/E42-T07-commit-section-pins.md)). Otherwise:
- every past record would read as changed;
- any edit to `docs/design.md` would flag every record that pins it.

## Order

1. E42-T07: commit and section pins.
2. E42-T03: captured checks.
3. E42-T09: the rule that records start when a ticket opens.
4. E42-T04: the Rust engine in CI.
5. E42-T08: the baseline for built code.
6. E42-T06: records for the remaining completed tickets.
7. E42-T05: the ticket kind, after Epic 34.
