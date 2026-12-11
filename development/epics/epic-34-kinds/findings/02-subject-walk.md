# Subject walks need replayable assertion support

The checked outcome belongs to an assertion about the subject of the turn.
A placement code answers a different query. Its node 3 marks an exit, and
reusing it for Manifestation would change the result for “exactly at”.

The existing rule engine can evaluate the first subject rule set. The
[synthetic spike](../../../../docs/spikes/subject-walk.md) checks a descriptive
walk, a recommended transition and defeat by a later checked observation. It
also checks that a fixed reporting rule preserves earlier default support.

The saved proposal, the facts at the read sequence and the rule set must
reproduce the trace. [E34-T05](../tickets/E34-T05-subject-replay.md) verifies
the actual exported evidence. [E34-T99](../tickets/E34-T99-finalise.md) checks
the result and its revision through the turn path.
