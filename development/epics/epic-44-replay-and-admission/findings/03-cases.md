# First audit · Seventeen examples

These are the first report's section 8.2 examples. The walk inputs use the lattice and R1 to R11 in [codes and walks](../../../../docs/spikes/codes-and-walks.md). Blocks 0 through 6 and 12 are open. A refusal index starts at zero. The last column names a `test_` method of `FirstAudit` in [the case checks](../../../../tools/tests/test_audit_cases.py). Each movement verdict matches the report.

| Case | Input or fixture | Observed and expected disposition | Check |
|---|---|---|---|
| W-T1 | table-5, constraint absent | Stopped at arrival, code `5`, Collapsed | walks |
| W-T2 | table-5-2, adaptation absent | Stopped at constraint, code `10`, Collapsed | walks |
| W-T3 | table-one-citation | Lawful, one loop | walks |
| W-T4 | table-two-citations | Lawful, two loops | walks |
| W-T5 | table-outward-hops | Lawful, core to 1 to 12 | walks |
| W-T6 | table-3-to-0-early | Refused at 8, R6 down-before-full-round | walks |
| W-T7 | 41 31 37 53 883 | Refused at 4, R9 closed | walks |
| W-T8 | self-loop-node | Refused at 1, R11 self-loop | walks |
| W-T9 | 5 1741 | Refused at 1, R11 not-in-dictionary | walks |
| W-T10 | 7-to-4-after-full-round | Refused at 16, R6 no-such-move | walks |
| W-T11 | Full core round then 5 2 3 13 | Lawful restart | walks |
| W-T12 | inward-before-full-round | Refused at 8, R7 inward-before-full-round | walks |
| W-T13 | inward-after-full-round | Lawful return to the core | walks |
| G-T1 | 6 intact, 6 linked, 4 constraint, 2 adaptation, outbound only | Current Durable 1/1. The report's Established 4/9 requires the E44-T05 candidate cap. | counting |
| D-T1 | Block 1 against 12 and 3 | Shared depth zero for both. Experimental mode overlap favours 12. E46 owns ranking. | experimental_overlap |
| P-T1 | Four sessions with five reads per side and no uses | Each 6:5 vote accepts zero. The report's insufficient-data result is an E46 candidate. | empty_votes |
| R-T1 | X33 with a checked request and tied trust | Both versions admit under the default and withhold under the positive guard. The proposed split by engine fails. | guarded_trust |

The Rust walk checks are `t9_every_vector_gives_its_verdict` for the named vectors and `audit_walks_with_different_prefixes` for the three distinct sequences. A closed pair after a different prefix or a refusal at index 0 would give a different record. The reference also compares both lawful orders of the full core and Text rounds. Their products match while the steps differ. The lattice code at 16, 17 and 20 citations stays the same 194-bit decimal string. See `test_citation_limit_and_order`, the Rust `round_trip` tests and the [vectors](../../../../spikes/vectors/round-trip.json).

The [grade history](02-counting.md) and [guarded admission comparison](01-admission.md) give the named Rust cases and their limits. For D-T1, `both_shared_depths_agree_on_every_ordered_pair_of_paths` checks the two deployed depth calculations. Neither the overlap experiment nor the zero-vote example chooses a category policy. The [third report's table](../../epic-58-memory-checks/findings/04-audit.md) has its own identifiers and coverage.
