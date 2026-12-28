# E71-T01 · Checked field separation

`separate(wanted, offered)` checks two canonical field phrases. `explain` returns `separate`, `basis` and the reference rule engine’s `traces`. The closed vocabulary names objects and attributes. A separate table records the direct, symmetric relations that can support an exclusion. A known pair of field names alone supplies no such relation. [Implementation](../../../../spikes/blind-recall/relations.py)

| Relationship | Authored control | Result in both directions |
| --- | --- | --- |
| Object and named attachment | `badge colour` and `tag holder` | Separate |
| Independently named objects | `badge colour` and `cap colour` | Separate |
| Independent attributes | `paper weight` and `paper colour`, `mug capacity` and `mug colour` | Separate |
| Distinct components | `bicycle frame colour` and `bicycle bell tone` | Separate |
| Possible aliases | `badge colour` and `tag colour`, `badge holder` and `tag holder` | Retain |
| Uncertain attribute | `badge colour` and `cap appearance` | Retain |
| Incomplete link | `badge colour` and `holder` | Retain |

The constraint pass records the vocabulary and the explicit relationship when present. In the `cap appearance` control, the object relation supplies a default and the uncertainty about the offered attribute overturns it in the adaptation pass. Appearance, hue, shade, finish and pigmentation remain visible. Missing links leave a gap. Two links through a shared neighbour supply no third link. In particular, `tag holder` separates from both badge colour and tag colour while the two colour fields remain possible aliases. Likewise, separate weight and thickness links to paper colour do not establish their independence from each other.

Same-field denials, doubts and corrections remain visible in the authored controls. When the holder itself is requested, the badge colour may be excluded and a holder denial stays. The caller supplies the actual scope, eligibility, assertion kind and value checks before applying a positive exclusion. Scope and live authority lie outside this two-phrase interface. The vocabulary is limited to the reviewed pairs and can retain genuinely unrelated wording. The 14 focused tests, including the badge code and holder control, cover these cases and inspect held, overturned and missing-constraint traces. [Tests](../../../../spikes/blind-recall/test_relations.py)

## Reproduce

~~~sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_relations.py' -v
~~~
