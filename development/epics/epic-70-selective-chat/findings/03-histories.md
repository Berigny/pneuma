# Finding 03 · Extended synthetic histories

Two separately authored sessions use different synthetic settings and literals. Each mixes short first-person field reports, closed completed activities and earlier questions. All earlier questions use the canonical form until the terminal indirect probe. The stage session also repeats an identical canonical question on either side of its final unknown objection, before it introduces the indirect wording.

| Session | Prompts | Probes | Cited answers | Holds | Single-mention positives | Intervening prompts for each old positive |
|---|---:|---:|---:|---:|---:|---:|
| Workshop | 154 | 20 | 15 | 5 | 4 | 138 |
| Stage | 153 | 21 | 15 | 6 | 4 | 136 |

Each session has a same-field objection more than 100 prompts before its disputed probe, near siblings, a query missing a place, and a correction followed by a fresh confirmation. The correction key cites that confirmation so its source quote carries the current literal alone. Identical badge-detail questions bracket a binding to `colour` in one session and `code` in the other. The binding chooses the field. The cited answer still comes from its original scoped statement.

`long_panel.histories()` returns two fresh `(prompts, keys)` pairs. Send only the plain prompt list to the trial. Keys use zero-based probe and prior-prompt positions. Private half-open character offsets check the exact Unicode slice of each cited statement. The public key contains `group`, `answer`, `citation` and `forbidden`.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_long_panel.py' -v
```

The tests check the fixtures, chronology, key separation and source offsets. The two sessions share one author and use fixed public controls. Reader agreement, exposed literals, context cost and latency need the integrated trials. [Selective chat protocol](../../../../spikes/blind-recall/selective-chat.md)
