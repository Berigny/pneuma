# Finding 04 · Independent wording controls

The panel contains 48 newly authored self-report histories, six in each group. Each row has one question and a fixed ordered candidate list for every reader. The expected outcomes include 25 literal answers with a cited candidate and 23 holds with a null answer and citation. [Published interchange](../../../../spikes/blind-recall/subject-trials.md)

| Group | Answer | Hold |
|---|---:|---:|
| Simple | 6 | 0 |
| Nested | 5 | 1 |
| Rare | 5 | 1 |
| Correction | 4 | 2 |
| Ambiguity | 0 | 6 |
| Negation | 0 | 6 |
| Unanswerable | 0 | 6 |
| Paraphrased | 5 | 1 |
| Total | 25 | 23 |

`wording_panel.cases()` returns fresh `(inputs, expected)` pairs. Pass only the input dictionary to the reader. Its fields are `question`, `turns` and `candidates`. The expected dictionary has `group`, `answer` and `citation`. Half-open Unicode spans live in the private key table and are checked against the cited statement during construction. Citation IDs are unique across the panel and each positive citation is in its candidate list.

The nested controls include the same child under different parents, a sibling under the requested parent, and a child with no established parent. The rare positives each have one early mention at least 28 days before the last turn. The sixth rare case omits the only supporting turn from retrieval. A contrary assertion, a doubt, a denial and a correction each appear in the full history on separate cases while their IDs stay outside the candidates. The panel includes conventional first-person wording, paraphrases, reported and hypothetical statements, Unicode text and a seven-qualifier path.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_wording_panel.py' -v
```

These public fixtures support developmental comparisons. The checks validate the panel's denominators, keys and interface. Reader agreement, coverage losses and unsafe releases are measured in E68-T05.

During integration the repository text check rejected two colour labels in distractors. Equal-length replacements preserved every answer key, offset, count and decision.
