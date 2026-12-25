# E60-T08 · Read what a witnessed reply confirms, under a predicate revision

## Record

```record
trace = "ticket-walk/0"
subject = "task:stated-facts"
context = "epic-60"
goal = "E52-T07, E60-T02 and E60-T03. The rerun derived 22 facts from 4,416 turns and served none, so nothing after the reader was measured. Give the reader a predicate revision that covers the scripted replies and measure what follows."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-08"
says = "A predicate revision reads what a witnessed reply confirms, and a closed list holds the questions the script asks. A listed question gets checked facts or nothing, and an unlisted one gets the ordinary answer unchanged. No fact rests on a tainted, withdrawn or erased record. Report recall against the vault and the plain window, rare recall by age, false answers, stale and closed disclosures, silence by cause and cost, with the shipped decay, with the lasting list, and with a replacing statement taken at its word."
artifacts = [
  { path = "spikes/assistant-eval/src/harness/stated.rs" },
  { path = "spikes/assistant-eval/src/harness/trials.rs" },
  { path = "spikes/assistant-eval/tests/stated.rs" },
  { path = "spikes/assistant-eval/stated_report.py" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/08-stated-facts.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T02](E60-T02-retention-replay.md), [E60-T03](E60-T03-corroboration.md).

**Origin** [E52-T07's rerun](../../epic-52-lasting-facts/findings/02-rerun.md) found that the fact reader had nothing to read: the scripted replies use wordings outside the six predicates, so the time, retention and brief prototypes ran over an empty set. The [source decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact) says a wider wording needs a new predicate revision. The owner asked for this ticket and one experiment on 2026-12-25 ([decision](../../../../docs/decisions.md#read-what-a-witnessed-reply-confirms)). Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Write `lasting-facts-predicates/1` in the assistant-eval spike. Keep the six earlier predicates as they are and add one for each thing the scripted assistant confirms. Write the lasting list and the dated list over it. Leave `lasting-facts-predicates/0` and every fact made under it alone.
2. Write a closed list of the questions the script asks, each matched whole. A question on the list gets checked facts of its predicate or nothing. A question off the list gets the ordinary answer.
3. Read only turns the hook captured. A paste or a card is no witnessed reply. Check every fact again at each probe with E52-T02's check, so a tainted, withdrawn or erased record gives none.
4. Run three readers at the same log cuts as the vault and the window: the shipped decay with E52-T03's rules as they are, the same kept under the lasting list, and the same again with a statement that says it replaces what came before taken at its word. Keep that last reading in plain code in the trial. It goes past E52-T03 and is the owner's to accept or refuse.
5. Report against the first run's cohorts and say plainly what the lists were fitted to.

## Acceptance criteria

- [ ] RULE-60-08. A predicate revision reads what a witnessed reply confirms, and a closed list holds the questions the script asks. A listed question gets checked facts or nothing, and an unlisted one gets the ordinary answer unchanged. No fact rests on a tainted, withdrawn or erased record. Report recall against the vault and the plain window, rare recall by age, false answers, stale and closed disclosures, silence by cause and cost, with the shipped decay, with the lasting list, and with a replacing statement taken at its word.

## Verification

```sh
hence query explain ready-stated-facts development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib --test stated
python3 -I spikes/assistant-eval/stated_report.py DIR
```

Use the [ticket procedure](../../../INITIATION.md). Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result
