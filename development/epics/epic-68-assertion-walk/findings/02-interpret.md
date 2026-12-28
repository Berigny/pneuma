# E68-T02 · Proposals from ordinary wording

`ask(text)` returns `(path, field)` or `None`. `read(text)` returns `path`, `field`, `kind`, `value`, `old` and `span`, or `None`. Each reads only its own raw string. For “Which colour is my badge for Loom in Moor?” the result is `(('moor', 'loom'), 'badge colour')`. A matching self-report gives the same path and field plus its proposed kind and literal value. [Interface](../../../../spikes/blind-recall/subject-trials.md)

The grammar accepts direct and indirect first-person questions, explicit `for` subjects and `in`, `within` or `at` contexts. Postfix context chains read from inner to outer, and comma-delimited prefix clauses read outermost first. The proposal writes the path broadest first, with at most seven entries. An absent qualifier leaves the path shorter. Scope labels use NFC, lowercase and collapsed whitespace, preserving diacritics, punctuation and distinct similar spellings. `color` maps to `colour` in fields.

`read` distinguishes direct assertions, corrections with a named old and new value, explicit negatives, doubt with or without a value, and explicit first-person confirmations. The new value and the old value preserve their literal spelling. A value span is a half-open Python string slice on the original source, including when earlier text has decomposed or non-BMP characters. A bare doubt has `value=None` and `span=None`. An explicit confirmation proposes the kind for checking. Freshness and authority require separate evidence. [Implementation](../../../../spikes/blind-recall/phrasing.py)

## Authored controls

The 12 tests made 40 question calls and 67 source calls. Questions gave 23 proposals and 17 declines. Sources gave 10 assertions, four corrections, five denials, seven doubts and four confirmations, with 37 declines. Tests included the published example, paraphrases, the seven-entry depth limit, omitted parents, similar names, exact Unicode spans, unsupported time qualifiers, denial of speech, reported speech and ambiguous alternatives. The counts describe the authored controls. [Tests](../../../../spikes/blind-recall/test_phrasing.py)

Date-qualified wording is declined because the interchange carries no time selector. The grammar also declines clauses outside its shapes, quoted or relayed reports, conflicting scope constructions and alternative values. Its fixed phrase rules can miss valid reports or objections. Each unsupported source remains a possible gap for the checker. Speaker identity, parent support, temporal validity, contradictory evidence and release are downstream checks. No independent panel or sealed inputs informed these controls.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_phrasing.py' -v
```

The focused run passed all 12 tests on Python 3.13.11. The component uses only the standard library and the trial interface targets Python 3.11 and later.
