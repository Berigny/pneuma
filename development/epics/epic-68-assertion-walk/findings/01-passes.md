# E68-T01 · Constraint and adaptation at each level

The component returns one reference-engine walk per input level, outermost first. Each walk preserves the O and X positions of passes 0–1 and 2–3. The rule engine distinguishes the subject using checked source and identity, then requires a checked relationship. Usability is a default. Checked doubt overturns it and leaves the checked premises visible in O. When a pass has no applicable default, X records that outcome.

A child needs its own checked inputs and a held parent decision. The earlier decision supplies an inferred premise in the child's run, so an earlier default supplies no new checked evidence. A gap still permits later passes to explain what they lack. A transition request adds passes 4–5 and 6–7 at the leaf. Both a verified replacement and an observed operation are required there. Complete transition inputs cannot restore a defeated foundational conclusion.

The returned dictionaries are the unmodified walks from the checked pass map. The engine arguments are local level numbers. Input keys are validated for uniqueness and stay out of the returned traces. Missing or invalid input fields raise ValueError before a run. Only compiled rules and their maps are cached.

## Local checks

Eleven named controls passed. They cover held defaults, checked doubt, missing child and ancestor premises, all four leaf transition combinations, replay after changing an input, one and eight levels, refusal at nine, and refusal of a pass map that reads a later conclusion.

Run from the repository root.

~~~sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_lens_rules.py' -v
~~~

## Limits

This trial receives independent boolean checks. It does not interpret language, check transcripts or establish that the caller found every applicable objection. It measures rule- and pass-level behaviour on synthetic inputs. No timing, retrieval comparison or CI evidence is reported here.
