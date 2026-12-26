# E59-T09 · Read what a witnessed reply confirms, under a predicate revision

## Record

```record
trace = "ticket-walk/0"
subject = "task:stated-facts"
context = "epic-59"
goal = "E52-T07, E60-T02 and E60-T03. The rerun derived 22 facts from 4,416 turns and served none, so nothing after the reader was measured. Give the reader a predicate revision that covers the scripted replies and measure what follows."
commit = "c855a644d2c5f8fa918f8891f950d47df8894efc"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-09"
says = "A predicate revision reads what a witnessed reply confirms, and a closed list holds the questions the script asks. A listed question gets checked facts or nothing, and an unlisted one gets the ordinary answer unchanged. No fact rests on a tainted, withdrawn or erased record. Report recall against the vault and the plain window, rare recall by age, false answers, stale and closed disclosures, silence by cause and cost, with the shipped decay, with the lasting list, and with a replacing statement taken at its word."
artifacts = [
  { path = "spikes/assistant-eval/src/harness/stated.rs", sha256 = "f1d8797be0d48fbfeb4e2f96b070373138ca5649c38f4e5b1cbacef45c3df91e" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "0abe8577f55daf8dcc90a77112b4e6c7a9209fc8315d7f63a18eac9317119fc6" },
  { path = "spikes/assistant-eval/tests/stated.rs", sha256 = "5a69e9abaa4b3665cde49ef903d15d03f0c48ddbe04c06f143cd1e41a3eef578" },
  { path = "spikes/assistant-eval/stated_report.py", sha256 = "670c66fd78dc93caa3a77f8f1ebfd869e41c51a49f495506c6e9c54f5b83421f" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/09-stated-facts.md", sha256 = "77e563b2d999326630c3796f97c0c10e7f9e8de89afe12736870169fd1246013" }
]
captured = [
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::stated::a_listed_question_gets_checked_facts_or_nothing", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::stated::the_readers_report_their_lists_and_what_they_read", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::stated::the_same_seed_gives_the_same_bytes_and_leaves_the_ordinary_lines_alone", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::lib::harness::stated::tests::the_lists_can_be_used_together", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::lib::harness::stated::tests::each_added_predicate_has_two_questions_and_no_question_twice", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::lib::harness::stated::tests::the_script_asks_only_listed_questions_about_its_facts", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::lib::harness::stated::tests::two_plain_statements_that_differ_are_left_undecided", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" },
  { run = "51784035947", job = "vectors", test = "pneuma-assistant-eval::lib::harness::stated::tests::a_replacing_statement_ends_what_came_before_it_and_nothing_else", report = "7c5f8b285fe1f807cb7b801411dc1c194c79cafcdb6e5956f5571e4f66e0b901" }
]
checks = [
  { command = "cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib --test stated", by = "local" },
  { command = "python3 -I spikes/assistant-eval/stated_report.py DIR", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T05](E59-T05-question-to-place.md), [E59-T08](E59-T08-sources-decision.md).

**Origin** [E52-T07's rerun](../../epic-52-lasting-facts/findings/02-rerun.md) found that the fact reader had nothing to read: the scripted replies use wordings outside the six predicates, so the time, retention and brief prototypes ran over an empty set. The [source decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact) says a wider wording needs a new predicate revision. The owner asked for this ticket and one experiment on 2026-12-25 ([decision](../../../../docs/decisions.md#read-what-a-witnessed-reply-confirms)). Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml) and [synthesis](../findings/SYNTHESIS.md).

## Tasks

1. Write `lasting-facts-predicates/1` in the assistant-eval spike. Keep the six earlier predicates as they are and add one for each thing the scripted assistant confirms. Write the lasting list and the dated list over it. Leave `lasting-facts-predicates/0` and every fact made under it alone.
2. Write a closed list of the questions the script asks, each matched whole. A question on the list gets checked facts of its predicate or nothing. A question off the list gets the ordinary answer.
3. Read only turns the hook captured. A paste or a card is no witnessed reply. Check every fact again at each probe with E52-T02's check, so a tainted, withdrawn or erased record gives none.
4. Run three readers at the same log cuts as the vault and the window: the shipped decay with E52-T03's rules as they are, the same kept under the lasting list, and the same again with a statement that says it replaces what came before taken at its word. Keep that last reading in plain code in the trial. It goes past E52-T03 and is the owner's to accept or refuse.
5. Report against the first run's cohorts and say plainly what the lists were fitted to.

## Acceptance criteria

- [x] RULE-59-09. A predicate revision reads what a witnessed reply confirms, and a closed list holds the questions the script asks. A listed question gets checked facts or nothing, and an unlisted one gets the ordinary answer unchanged. No fact rests on a tainted, withdrawn or erased record. Report recall against the vault and the plain window, rare recall by age, false answers, stale and closed disclosures, silence by cause and cost, with the shipped decay, with the lasting list, and with a replacing statement taken at its word.

## Verification

```sh
hence query explain ready-stated-facts development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --lib --test stated
python3 -I spikes/assistant-eval/stated_report.py DIR
```

Use the [ticket procedure](../../../INITIATION.md). Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

Hence explained readiness at `442d78c` from E59-T05, E59-T08 and the owner's approval of the fact sources. [Finding 09](../findings/09-stated-facts.md) records the four local runs. With lists written from the script, checked facts found 499 of 1,046 with the shipped decay, 690 kept under the lasting list, and 817 with a replacing statement taken at its word, against 351 for the vault and 618 for the window. On the 270 listed questions that should get silence they gave no false answer. The 40 false answers and 24 tainted items that remain are on the 94 questions outside the list. No reader disclosed a closed fact. These are local measurements and support nothing.

[CI run 51784035947](https://github.com/Berigny/pneuma/actions/runs/51784035947) on main at `c855a64` passed the `vectors` job with the eight named cases. Its macOS job was cancelled before a runner took it, so the run's overall conclusion is failure. The Linux and Windows jobs passed, and the macOS job had passed the same code at `fa92414`. The four full runs are not part of CI.

The lists cover the script because they were written from it, so the result is a ceiling for one scripted person. It says nothing about reading free text or understanding a question. The owner answered the finding's three questions on 2026-12-25 ([decision](../../../../docs/decisions.md#sources-replacement-and-lasting-for-checked-facts)), and E59-T10 measures those answers. The 55 probes left undecided were not traced. Reopen if a listed question gets a fact that rests on a tainted, withdrawn or erased record, an unlisted question's answer changes, the same seed gives different bytes, or a rerun's totals differ from the finding's.
