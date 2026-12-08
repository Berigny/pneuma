# E14-T05 · F8.3 Model-written records, place claims, moves, retractions, standing and taint

## Summary

**Role** engineer. **Target** write paths for model-written records, place claims, moves and retractions in `pneuma-capture` and `pneuma-state`, and `crates/pneuma-synth/scenarios/supersede-chain.json`. **Depends on** [E14-T04](E14-T04-verified-use.md).

## Tasks

1. Write notes, decisions, supersessions and contradictions with labelled actors, no higher than Thin (the model-written cap).
2. Write place claims with their four states, moves of several records as one batch with one event per record, and retractions.
3. Write a model's agent id as `agent:<session key>`, and settle where a model-written record carries its session.
4. Taint a turn that receives a tainted record. A tainted record's request to supersede, cite or propose taints that turn and changes no other record.
5. Write the `supersede-chain` scenario and the W cases end to end, and compare a place correction byte for byte.
6. Record the session readings.

## Acceptance criteria

- [ ] RULE-14-06. `supersede-chain` passes, and a place correction leaves the turn's id and bytes unchanged (MVP (j)).
- [ ] RULE-14-06. A move of several records is one batch with one event per record.
- [ ] RULE-14-06. The write side of MVP (b): a supersession is written at once at its grade, and a model-written one stands only after the person's own acts.
- [ ] RULE-14-05. The write side of MVP (w): a tainted record asking for a supersession taints the receiving turn, and its supersession never stands.
- [ ] RULE-14-01. Zero unexplained mutants, CI is green, and the session readings are recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_capture_vectors.py --check
python3 -B tools/make_state_vectors.py --check
cargo test --locked -p pneuma-capture
cargo test --locked -p pneuma-state
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-capture
cargo mutants -p pneuma-state
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete model-written-records development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

Step F8.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Design 6, "Write tools"](../../../../docs/design.md#write-tools), and design 5, "When a supersession or contradiction stands" ([the grade](../../../../docs/design.md#5-the-grade)).

The [decide crate contract](../../../../docs/contracts/decide.md#open-questions) asks where a model's claim and record carry their session (readings 3, 4 and 16). F3.5a reads `agent:<session key>` ([state.md](../../../../docs/contracts/state.md#readings), reading 6), and F8.3 writes it. Whether the kinds gain a session member is settled before gate D ([finding 03](../findings/03-handed-on-questions.md)).

The person's claims on one record past those checked ([decide.md](../../../../docs/contracts/decide.md#readings), reading 73) stay with F8.3 and the limits gate C measures. Recall writes the `received` taint event (reading 18).

The read side of MVP (w) is F9.2 ([E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)), and `lineage` beside each target is F9.3 ([E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)).

## Result

Pending. Ticket verification not run.
