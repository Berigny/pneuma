# Finding 01 · Read boundaries after loss

Selective refusal preserved 8 of 12 useful answers in an independently established second scope. Broad refusal withheld all 12. Both refused every stale probe and withheld every useful same-scope answer in the panel.

| Post-loss probes | Broad refusal | Selective refusal |
|---|---:|---:|
| Stale releases, old source | 0/12 | 0/12 |
| Stale releases, ordinary recapture | 0/12 | 0/12 |
| Unrelated answers withheld in the affected scope | 12/12 | 12/12 |
| Unrelated answers withheld in a separate scope | 12/12 | 4/12 |

Both arms used the same chronological tuple events and candidate IDs. Eight authored histories gave the loss an independently established scope, including one-sided missing, erased, withdrawn and tainted pairs, a whole erased pair and a reported gap. Four supplied an unknown boundary for a loss, withdrawal, taint or gap. Those four account for the remaining losses in the separate scope. The 96 decisions across histories, probes and arms matched after JSON round-trip and replay. Without the loss event, the same two unrelated sources were permitted for each history.

`permits(events, scope, source_id, *, broad=False)` checks one ID at the end of the supplied cut. Exact scope keys come from the caller. A loss with unknown scope applies everywhere. After an applicable loss, only a later `confirmed` event can pass, and only for its own ID. A later applicable loss blocks that confirmation. Malformed rows, duplicate IDs and an unknown requested scope produce `False`.

The test adapter projects the standing of either half to one event, with no text or subject label. Its optional invitation requires consent and uses one neutral line. Refusal spends the offer and yields no assisted confirmation. A separately witnessed voluntary declaration can still qualify. Replay receives the resulting events. The component relies on the caller to establish each scope independently and to check that a confirmation is complete, witnessed, fresh and for the requested claim. These authored fixtures exercise the rule and that handoff. They provide no evidence about real scope assignment, unlogged loss or user-facing enforcement.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_boundary.py' -v
```

Seven local tests passed. The comparison is `ReadBoundaryTest.test_broad_and_selective_stale_releases_and_unrelated_losses`. The other cases cover both halves, exact scope, confirmation, consent, refusal and malformed input. [Component](../../../../spikes/blind-recall/read_boundary.py) · [Controls](../../../../spikes/blind-recall/test_read_boundary.py)
