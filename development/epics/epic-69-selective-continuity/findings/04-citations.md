# E69-T04 · Choosing a citation after loss

The original 51 questions and 153 replay decisions used a single candidate for fresh confirmation. [Review of the comparison](03-probe.md) found a second case. A shortlist could include both a pre-loss source and a fresh confirmation of the same literal. When the earlier ID came first at 8fae4d5, both protected arms withheld. With the fresh ID first, both returned the new confirmation.

Apply the boundary check to all possible citations. Pass that eligible list and the complete surviving evidence to the live correction check. This preserves objections even when their sources cannot be cited. A stale source by itself still cannot be released.

The two protected arms returned the fresh ID on all 32 local combinations of four loss types, two boundary conditions and both candidate orders. Every later applicable loss withheld again. An ordinary repetition, contrary report, doubt or denial could not be bypassed. All 153 original decisions reproduced. Testing eligibility per candidate repeats the boundary scan. No performance improvement is claimed.

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_continuity_trial.py' -v
```
