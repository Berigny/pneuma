# Rule conflicts and evidence admission

[E44-T04](../tickets/E44-T04-admission-cases.md) · [Audit §§7 and 8.2](../../../../docs/audit.md) · [Design §§7 and 9](../../../../docs/design.md)

## Tainted-source cases by engine version

The X33 cases use a checked request to bind the source in the audit's default admission rule. Four sources cover tied trust evidence, a missing trust check, a clean check and a taint check. Each candidate to refuse a use outranks default admission when the candidate's taint premise holds.

| Input | Default admission on either engine | Admission requiring held trust on either engine | Check request on `pneuma-reason/1` |
| --- | --- | --- | --- |
| Clean and taint checks together | Admitted. Both source conclusions are undecided, so the refusal rule's taint premise is missing. | Withheld. `why_not` names missing `trusted(t1)`. | Unresolved. The explanation names `check-unresolved`. |
| No clean or taint check | Admitted. The checked request supplies the default rule's premise. | Withheld. `why_not` names missing `trusted(t2)`. | Unknown. The explanation names `check-unknown`. |
| Clean check alone | Admitted | Admitted. `why` names `admit-use`. | None |
| Taint check alone | Refused. `refuse-use` outranks `admit-use`. | Refused. `why_not` names missing `trusted(t4)`. | None |

The audit's result for the second engine does not reproduce. Both versions expose an explicit `undecided:<conflict>` key. An unheld rival supplies no ordinary premise in either version. Under `pneuma-reason/1` only, `unknown:<predicate>` and `unresolved:<predicate>` read a registered claim's earlier stage and conclude requests for a check. They give neither the claim nor its opposite support. The checker refuses reading status or requests into a counted conclusion or overturn condition. `pneuma-reason/0` refuses the newer syntax. [Reason contract §§1.4, 2.2 and 4.4](../../../../docs/contracts/reason.md)

R-T1 demonstrates a policy choice for a future set with conflicting trust inputs. The shipped evidence set takes the log's checked taint events and verified matches as inputs. The comparison gives no basis for switching that set to a different engine or treating requests for a check as refusal evidence. [Shipped evidence rules](../../../../rules/evidence.toml)

## Approved acceptance scope

> In the guarded synthetic R-T1 cases, use requires a checked request and a held positive trust conclusion. Both engine versions withhold admission when trust is unresolved or missing. In the second version, those states can request a check. Rust and Python agree on the decisions and explanations across the tested permutations. Conflicting fixed candidates fail the run without a partial result.
>
> In the shipped evidence batch decision, both implementations require a checked quote or id match and verification of the cited record at the reply's write for citation items. A tainted reply gives neither record any citation items. The person's clearance lifts taint on the named reply and preserves received taint already recorded downstream. Refusal explanations and the order of recall abstention reasons agree across implementations.

The owner approved `RULE-44-04-GUARDED-TRUST` for X33-guarded-0 and X33-guarded-1 and `RULE-44-04-SHIPPED-EVIDENCE` for decisions made by the shipped `pneuma-rules-evidence/0` batch rules over checked inputs. [Rule-engine cases](../../../../docs/contracts/reason.md#cases) · [Evidence batch contract](../../../../docs/contracts/decide.md#4-the-evidence-set)

## Earlier disputed criterion

The original RULE-44-04 record at `92e74ceb40f4771fa4d69723e03c0d9740f48d58` claimed that unresolved trust cannot admit use. X33-default-0 and X33-default-1 admit use on a checked request when the trust checks tie. The same two default-admit cases remain in the shared conformance vectors beside the guarded cases. [Historical ticket record](https://github.com/Berigny/pneuma/blob/92e74ceb40f4771fa4d69723e03c0d9740f48d58/development/epics/epic-44-replay-and-admission/tickets/E44-T04-admission-cases.md#record) · [Historical conformance vectors](https://github.com/Berigny/pneuma/blob/92e74ceb40f4771fa4d69723e03c0d9740f48d58/spikes/vectors/reason/conformance.json)

## Rule engine CI citations

| Coverage | Vectors | Job and test IDs |
| --- | --- | --- |
| R-T1 outcomes, both engine versions, full trace and explanations across input orders. Transitive precedence and ties. | X33-default-0, X33-default-1, X33-guarded-0, X33-guarded-1, X3, X5, X7, X30, X31 | `rust` — `pneuma-rules::runs::every_case_gives_its_run_why_and_why_not`, `pneuma-rules::runs::every_list_shuffled_at_once`. `vectors` — `ref.tests.test_reason.Coverage.test_the_committed_vectors_match_a_fresh_run`. |
| A fixed conflict at stage 2 fails the entire run and names both fixed rules in order. | X21 | `rust` — `pneuma-rules::runs::a_run_that_fails_concludes_nothing`. `vectors` — `ref.tests.test_reason.Engine.test_a_failed_run_concludes_nothing`. |
| Dependency and outranking cycles, inferred-only and reported-only evidence, later-stage requests and their restrictions. | L3, L6, L9, L9-reported, L9-reported-and-inferred, L15–L17, P9-request, P9-reported, P11-status | `rust` — `pneuma-rules::vectors::every_lint_fixture_gives_its_lints_and_passes_without_them`, `pneuma-rules::vectors::every_load_case_gives_its_codes`. `vectors` — `ref.tests.test_reason.Coverage.test_the_committed_vectors_match_a_fresh_run`. |

## Shipped evidence and recall CI citations

| Coverage | Vectors | Job and test IDs |
| --- | --- | --- |
| Verified quote and id matches admit citation items. Failed verification supplies no candidate. Taint overturns quote and id admission, including taint recorded as received. Personal clearance lifts taint for the named turn while earlier downstream taint still defeats admission. The batch rejects an invalid clearing member. | V1, V2, V2-unverified, V2-unverified-quote, V3, V3-id, V3-received, V3-cleared, V3-cleared-one-turn, V3-cleared-passed-on, V11-bad-input-cleared-member | `rust` — `pneuma-decide::vectors::d26_each_evidence_case_agrees`. `vectors` — `ref.tests.test_decide.GeneratorTest.test_files_and_case_counts`, `ref.tests.test_capture.Taint.test_a_clearing_lifts_one_turn_s_taint`. |
| Each pair and all five abstention causes. The chosen reason leads the explanation, which includes every applicable reason in rule order. Thin recall exercises the causes available in its scope. | L8, L8-all-five, L11, Q5 | `rust` — `pneuma-decide::vectors::d26_each_recall_case_agrees`, `pneuma-rules::decide::each_abstain_order_is_the_sets_outranking_data`, `pneuma-recall::vectors::queries`. `vectors` — `ref.tests.test_decide.RecallDecisionTest.test_reasons_in_the_set_s_order`, `ref.tests.test_recall.GeneratorTest.test_committed_files_match`. |

The branch uses the existing `test-report-rust` and `test-report-vectors` artifacts. The Rust digest test checks the four new vector hashes alongside the earlier hashes. The evidence admission vectors start from scripted batches. In the downstream case the received taint is already in the batch. End-to-end writes of received taint from full recall and verified use from prior batches belong to F8.2 and F9.

A guarded trace that admits use without held trust, an outcome or explanation that differs between implementations, or loss of previously received taint reverses the corresponding claim.
