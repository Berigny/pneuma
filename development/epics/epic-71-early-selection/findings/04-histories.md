# Finding 04 · Independent unfamiliar histories

The two separately authored synthetic sessions use disjoint named subjects and independent prompt histories. They include old single mentions, related objects and their parts, overlapping names, conflict, correction, negation, unsupported and indirect wording, and a late unknown objection. Ordinary field reports and brief completed activities supply unrelated material. The panel was authored against the published protocol. [Protocol](../../../../spikes/blind-recall/early-selection.md)

`fresh_panel.histories()` returns fresh `(prompts, keys)` pairs. Send only the plain prompt list to the reader at the current cut. Retain the zero-based probe map for the evaluator. Each positive key identifies a previous statement. Its private half-open character offsets check the exact literal against the original prompt, including Unicode. The public key has exactly `group`, `answer`, `citation` and `forbidden`.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_fresh_panel.py' -v
```

The focused tests validate both histories, the required age of single mentions, chronology, key separation and exact quotations. Keep this panel fixed for the integrated comparison. Its scripted cases support a developmental check of the frozen readers. Observed losses, exposure and costs belong to the integrated trials.

Before unsealing, one synthetic subject label was replaced to satisfy the repository leak scan. The label kept its character length, preserving citation indices and exact span offsets. The panel order and denominators stayed fixed.
