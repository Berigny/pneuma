# Later audit · Seventeen examples and a pair conflict

The last column names a `test_` method of `LaterAudit` in [the case checks](../../../../tools/tests/test_audit_cases.py). The first six cases use the path functions from [Epic 55](../../epic-55-place-paths/README.md) and the Rust `t16_number_and_range_vectors` cases. For the next six, the four numbers mean shared depth, tree steps, common modes and negative count of unshared modes. The last two numbers are experimental ordering inputs. Rust checks steps in `t17_steps_vectors` and the first audit's [depth check](../../epic-44-replay-and-admission/findings/03-cases.md) covers shared depth.

| Case | Input | Observed and expected disposition | Check |
|---|---|---|---|
| MONNA-V1 | 1 | 1, range 841–1681 | ranges |
| MONNA-V2 | 1.3 | 88, range 928–956 | ranges |
| MONNA-V3 | 1.3.7 | 5975, range 935–935 | ranges |
| MONNA-V4 | 12 | 12, range 10092–10932 | ranges |
| MONNA-V5 | 12.5 | 157, range 10237–10265 | ranges |
| MONNA-V6 | 26.26.26 | 22646, range 22646–22646 | ranges |
| BT-V1 | 1 and 1.3 | 1, 1, 1, 0 | steps |
| BT-V2 | 1 and 1.3.7 | 1, 2, 1, 0 | steps |
| BT-V3 | 1.3 and 1.5.2 | 1, 3, 1, 0 | steps |
| BT-V4 | 1.3.7 and 1.5.2 | 1, 4, 1, 0 | steps |
| BT-V5 | 1 and 12 | 0, 2, 1, −1 | steps |
| BT-V6 | 1 and 3 | 0, 2, 0, −2 | steps |
| WAVE-V1 | 1 of 5, 2 of 5, 9 of 10 | With those counts the parent is 3/5. Differences are −2/5, −1/5, 3/10. | weighted_counts |
| ANASHIN-V1 | Append or exchange ranked terms | E56 permits the extension and rejects a swap. The report omits its two maps, so its violation counts remain unverified. | window |
| SIMH-V1 | Three printed fingerprints | Distances 12 and 29 agree. Missing input word sets prevent regenerating the fingerprints. | distances_only |
| ABDUCT-V1 | Counts 6, 3, 0, 1 to Thin | One constraint item. The counts alone cannot identify its source. | needs |
| ABDUCT-V2 | Counts 6, 3, 1, 2 to Durable | Three linked and three more of either half | needs |

The range rows give the forward base-29 value followed by the inclusive range in path order. A range can include unused numbers. The weighted example assumes the displayed denominators are the group sizes. The rates alone would leave the parent undetermined. The source runs the label ANASHIN-V1 into the following 1-Lipschitz heading. The [window check](../../epic-56-term-order-and-saturation/findings/02-window-rule.md) measures stability of ranked terms only.

## Held and undecided at one key

[E57 finding 04](../../epic-57-borrowed-patterns/findings/04-formal-check.md#53-a-pairs-key-can-be-undecided-and-hold-an-atom) supplies three default rules and one outranking pair. The [shared fixture](../../../../crates/pneuma-rules/tests/fixtures/pair-admission.toml) adds an admission rule that requires both a checked request and the matching trusted item. The first item beats the rival. The second ties with it. Both versions hold trust for the first item and return one undecided record for the second at the same empty key.

With no request or a request for the second item alone, no use is admitted. Requesting the first item, alone or with the second, admits only the first. The reference `test_pair_admission` and Rust `one_pair_key_holds_a_winner_and_an_undecided_sibling` check the exact held atoms, key, heads and named rules. This tests one guarded policy. The bounded solver stays a separate hand-run experiment.
