# E14-T05 · F8.3 Model-written records, place claims, moves, retractions, standing and taint

## Record

```record
trace = "ticket-walk/0"
subject = "task:model-written-records"
context = "epic-14"
goal = "F8.3 and the capture review. Write model records and check that a tainted record cannot gain standing through a paraphrase in another session."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-14-06"
says = "The place correction in `supersede-chain` preserves the turn's id and bytes (MVP (j)), and moving several records writes one batch with one event per record."
artifacts = [
  { path = "crates/pneuma-capture/tests/capture.rs" },
  { path = "crates/pneuma-synth/scenarios/supersede-chain.json" }
]

[[claim]]
id = "rule-14-06-standing"
says = "A supersession is written at once at its grade, and a model-written supersession stands only after the person's own acts (write side of MVP (b))."
artifacts = [
  { path = "crates/pneuma-state/tests/written.rs" },
  { path = "crates/pneuma-synth/scenarios/supersede-chain.json" }
]

[[claim]]
id = "rule-14-05-receipt"
says = "A second, initially untainted session receives a tainted record and paraphrases it into a proposed supersession. The receiving turn and proposal are tainted, the proposal is refused for taint, and the clean record stays in force with its grade and links unchanged (write side of MVP (w))."
artifacts = [
  { path = "crates/pneuma-capture/tests/capture.rs" },
  { path = "crates/pneuma-synth/scenarios/supersede-chain.json" }
]

[[claim]]
id = "rule-14-01"
says = "The vector checks and CI pass, there are zero unexplained mutants, and the session readings are recorded in `docs/decisions.md`."
artifacts = [
  { path = "docs/decisions.md" }
]
```

## Summary

**Role** engineer. **Target** write paths for model-written records, place claims, moves and retractions in `pneuma-capture` and `pneuma-state`, and `crates/pneuma-synth/scenarios/supersede-chain.json`. **Depends on** [E14-T04](E14-T04-verified-use.md).

## Tasks

1. Write notes, decisions, supersessions and contradictions with labelled actors, no higher than Thin (the model-written cap).
2. Write place claims with their four states, moves of several records as one batch with one event per record, and retractions.
3. Write a model's agent id as `agent:<session key>`, and settle where a model-written record carries its session.
4. Taint a turn that receives a tainted record. A tainted record's request to supersede, cite or propose taints that turn and changes no other record.
5. Extend the scripted `supersede-chain` scenario with a tainted source from one session and an initially untainted receiving session in the same scope. Script the `received` taint event defined in the decide contract, which full recall will write. In the receiving session, paraphrase the tainted text into a model-written replacement for a clean current record. Check the receiving turn and the proposal for taint and check the clean record's standing, grade and links. Give the tainted proposal the same supporting acts as the clean comparison and check that the refusal names taint.
6. Run the W cases end to end, compare a place correction byte for byte and record the session readings.

## Acceptance criteria

- [ ] RULE-14-06. The place correction in `supersede-chain` preserves the turn's id and bytes (MVP (j)), and moving several records writes one batch with one event per record.
- [ ] RULE-14-06-STANDING. A supersession is written at once at its grade, and a model-written supersession stands only after the person's own acts (write side of MVP (b)).
- [ ] RULE-14-05-RECEIPT. A second, initially untainted session receives a tainted record and paraphrases it into a proposed supersession. The receiving turn and proposal are tainted, the proposal is refused for taint, and the clean record stays in force with its grade and links unchanged (write side of MVP (w)).
- [ ] RULE-14-01. The vector checks and CI pass, there are zero unexplained mutants, and the session readings are recorded in `docs/decisions.md`.

## Verification

```sh
hence query explain ready-model-written-records development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl
```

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

Record the revision, the results and the CI run on GitHub Actions in the Result. Pin the record and cite the CI jobs under `captured` using [the ticket procedure](../../../INITIATION.md). Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete model-written-records development/epics/epic-14-capture-and-verified-use/epic-14-capture-and-verified-use.spl --agent engineer`.

## Notes

The review of [Defeating Prompt Injections by Design](https://agent-comms.anuna.io/papers/llm-agents/defeating-prompt-injections-by-design/) prompted the paraphrase case. It exercises Pneuma's rule that taint follows a recorded receipt into another session.

Step F8.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Design 6, "Write tools"](../../../../docs/design.md#write-tools), and design 5, "When a supersession or contradiction stands" ([the grade](../../../../docs/design.md#5-the-grade)).

The [decide crate contract](../../../../docs/contracts/decide.md#open-questions) asks where a model's claim and record carry their session (readings 3, 4 and 16). F3.5a reads `agent:<session key>` ([state.md](../../../../docs/contracts/state.md#readings), reading 6), and F8.3 writes it. Whether the kinds gain a session member is settled before gate D ([finding 03](../findings/03-handed-on-questions.md)).

The person's claims on one record past those checked ([decide.md](../../../../docs/contracts/decide.md#readings), reading 73) stay with F8.3 and the limits gate C measures. Recall writes the `received` taint event (reading 18).

The read side of MVP (w) is F9.2 ([E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)), and `lineage` beside each target is F9.3 ([E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)).

## Result

Pending. Ticket verification not run.
