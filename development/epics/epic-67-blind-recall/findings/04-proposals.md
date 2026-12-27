# Finding 04 · Candidate turns from ordinary questions

On nine authored answerable probes, lexical ranking found all designated supporting IDs in the top twenty on 5/9. Adding a local character vector raised that count to 8/9. On a separate controlled-vector challenge, fusion displaced the sole supporting turn from the top twenty. All counts here describe candidate retrieval before context packing or evidence checks.

## Reader

The [proposal module](../../../../spikes/blind-recall/proposals.py) accepts the frozen question, turn list and optional `(query_vector, {turn_id: turn_vector})`. It ranks Unicode-normalised word overlap with length-adjusted lexical scoring (BM25), using distinct question terms and a short stop-word list. The vector route ranks positive cosine scores separately. When both routes contribute, each adds `1 / (10 + rank)` per candidate. Ties use the opaque turn ID. The caller can pass vectors built by any compatible local encoder.

The reader excludes empty, blocked and ambiguous duplicate IDs before ranking. An unusable question yields no candidates. An absent or invalid query vector leaves the lexical order in place. Missing vectors, dimension mismatches, zero directions, nonfinite values and other invalid rows contribute no vector ranks. An ID absent from the live inputs gains no standing from a supplied vector. The module returns up to twenty IDs. The downstream checker still needs the full visible cut to decide identity, contradiction and support.

## Authored comparison

The vector experiment used signed counts in 128 buckets from normalised character trigrams. It used only the question and the live turn text. It joins across spaces, so `waterfront` and `water front` can share features. The tests form both candidate lists before consulting the authored support IDs. The measurement uses nine answerable probes, one ambiguous query and two negatives. Two answerable probes each require two source IDs. The ambiguous query and its clarified form reuse one history.

| Panel | Answerable probes | All required IDs in top twenty, lexical / hybrid | Required IDs found, lexical / hybrid | Candidate tokens, lexical / hybrid |
|---|---:|---:|---:|---:|
| Short, 8 queries over 2–4 turns | 5 | 4/5 / 5/5 | 5/6 / 6/6 | 109 / 149 |
| Long, 4 queries over 105–106 turns | 4 | 1/4 / 3/4 | 2/5 / 4/5 | 636 / 854 |
| Total | 9 | 5/9 / 8/9 | 7/11 / 10/11 | 745 / 1,003 |

Candidate tokens cover all twelve queries and include each proposed turn's opaque ID and text. The tokenizer counts Unicode words and punctuation as the frozen interface specifies. These are potential context costs before packing. The long panel adds 218 candidate tokens with fusion.

- The hybrid route found the split waterfront spelling in two histories and the joined nightshift spelling in a long history. The short waterfront query still had an unrelated turn ranked first. Neither route found the long unfamiliar-wording source behind 104 competing turns.
- Both routes proposed the two Aven Pike records for the unresolved question. An externally supplied Reed Team clarification moved the Reed source from second to first in the lexical list and to first in the hybrid list. Both still proposed the Fern namesake. The ordering establishes no identity.
- Both routes retained all required IDs for the two-topic question on short and long histories. The first candidate alone contained only one of the two needed sources.
- Lexical ranking emitted no IDs on the two negatives. Hybrid ranking emitted two unrelated live turns for one negative and stayed empty on the other. Both returned zero blocked IDs. These are proposals, so the panel gives no false-answer rate.
- A separate supplied-vector challenge returned the sole supporting turn first lexically and omitted it from the hybrid top twenty. The deliberately adverse vectors boosted twenty overlapping distractors in reverse lexical order. This tests what the interface permits and gives no prevalence estimate.

## Local cost

Medians of 31 warm Python 3.13.11 calls on Windows, in microseconds. The hybrid column includes scoring already supplied vectors and their normalisation at query time. Sketch preparation measures the separate cost of making all turn and question vectors from text on each call. The timed run follows the focused tests. No timing threshold is asserted.

| Query | Turns | Lexical | Hybrid | Sketch preparation |
|---|---:|---:|---:|---:|
| Short two topics | 3 | 81.3 | 762.2 | 218.1 |
| Old split word | 105 | 1,489.5 | 26,299.8 | 7,555.8 |
| Long two topics | 106 | 1,544.6 | 24,210.3 | 6,986.6 |

The sketch exercises the vector seam without a model. Authored spellings, repeated distractors and small denominators limit generalisation. Model quality, model runtime, sealed histories, packed-context savings and final answer accuracy remain unmeasured. No independent authors' histories or keys enter this comparison.

## Reproduce locally

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_proposals.py' -v
python3 -I -B -c "import sys; sys.path.insert(0, 'spikes/blind-recall'); from test_proposals import measure; measure()"
```

The seven local case names are listed by the first command. The authored panel, namesake and adverse fusion comparisons are in the [test module](../../../../spikes/blind-recall/test_proposals.py).
