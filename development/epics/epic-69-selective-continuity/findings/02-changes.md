# Finding 02 · Check corrections before release

`live_chain.select(rows, candidates)` returns one candidate ID for the sole settled literal or `None`. The caller supplies the complete checked live rows for one subject and relation. The candidate list limits which source can be returned. A disagreement, denial, doubt or malformed correction outside that list can still force silence. [Component](../../../../spikes/blind-recall/live_chain.py)

The reader follows explicit old-to-new links using exact literal equality. Each predecessor must have a live positive report, either directly or through an anchored replacement chain. Missing links, cycles and distinct remaining values withhold. Explicit links can settle separate alternatives when they reach the same value. Exact repeat deliveries are idempotent. A conflicting reuse of a record ID withholds. Once the value is settled, candidate order chooses the citation among eligible reports of that value.

A checked confirmation counts as a current statement even when a correction elsewhere names its literal as an old value. A contrary confirmation therefore withholds. A named denial of the winner, an unqualified denial or explicit doubt withholds. A denial alone supplies no replacement or positive support. A denial of an already replaced literal leaves an otherwise checked winner available.

## Local checks

Ten named tests exercise 102 decisions, with 21 citation returns and 81 withheld. These totals include paired row orderings and invalid-input controls. Reversing rows left the tested decisions unchanged. Reordering candidates changed the chosen citation only where both cited the same settled literal. An out-of-list disagreement, competing correction, denial or doubt each blocked a shortlisted winner. Missing and misbound links withheld. A shortlist containing only replaced reports withheld even when the full cut held a valid winner. [Synthetic cases](../../../../spikes/blind-recall/test_live_chain.py)

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_live_chain.py' -v
```

The tuple supplies neither source proof nor time bounds. A cycle returning to an old literal therefore withholds even if a separately witnessed change back could be valid. The caller owns scope, wording, source verification, loss boundaries and quotation. The test counts describe authored controls. Integrated release behaviour and product authority are outside this finding.
