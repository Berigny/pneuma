# E70-T04 · A disposable field directory

`View(turns).lookup(question)` and `scan(turns, question)` return ordered ID tuples for inspection. A supported question excludes a live turn only when the existing parser identifies a different canonical field. Scope and name play no role in exclusion. All same-field reports remain, including denials, doubts, corrections and reports with incomplete or competing qualifiers. Prior questions and unparsed text remain as possible objections. An unsupported question preserves the whole cut. Every unavailable turn contributes its ID as a gap marker. The code reads only gap metadata.

The view copies IDs and ordered field offsets into an immutable snapshot. It retains no source text or answer verdict. Each query parses its own question and selects the requested field and unclassified offsets in input order. A changed cut requires a new view. Malformed input raises `ValueError` so it cannot look like an empty selection. The caller still checks support and decides whether any literal can be released. [Protocol](../../../../spikes/blind-recall/selective-chat.md)

## Local measurement

Python 3.13.11 on Windows. The authored fixture has 12,000 rows, four parsed fields and 1,440 unclassified rows, including gaps. The selective questions kept 1,920, 1,920 and 1,440 rows. Each dense question kept 9,120. All measured result tuples matched the public direct scan exactly.

The median of five builds was **360.177 ms** for a plain tuple of already classified rows and **377.082 ms** for the view. Both builds include validation and the same wording parser. Lookup times below are median batch elapsed milliseconds from three rounds with rotated reader order. The 24-query batches repeat the same three questions eight times on the unchanged cut. They time both prebuilt readers directly.

| Profile | Direct scan, 3 queries | Classified scan, 3 queries | View, 3 queries | Classified scan, 24 queries | View, 24 queries |
|---|---:|---:|---:|---:|---:|
| Selective | 949.877 | 1.869 | 0.414 | 12.613 | 2.783 |
| Dense | 1,011.723 | 3.034 | 1.893 | 17.699 | 12.990 |

Reusing parsing accounted for most of the reduction from the direct scan. The directory saved another 9.830 ms and 4.709 ms per 24 selective and dense requests, respectively. Charging the measured builds leaves the classified scan ahead on both 24-request batches. Lookups materialise every retained ID, so dense queries retain much of the scan's work. The fixture measures one fixed synthetic distribution. It leaves parser correctness outside the closed grammar, frequency of reuse, source verification, final decisions and complete chat latency unmeasured.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_read_partition.py' -v
python3 -I -B -c "import sys; sys.path.insert(0, 'spikes/blind-recall'); import test_read_partition; test_read_partition.benchmark()"
```

A caller may collect the parses during the build for immediate use at the same cut. The immutable directory holds no reference to that collection. Later decisions never reuse it.

Nine focused tests passed. They cover the five report kinds across scopes, competing uses of a name, earlier questions, unreadable gaps, unsupported questions, malformed input, rebuild after edits and exact ordered parity. A parser call count verifies fresh classification on rebuild and only question parsing on revisits. The benchmark runs separately from test discovery.
