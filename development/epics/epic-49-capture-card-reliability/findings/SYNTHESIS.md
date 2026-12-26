# Evidence for Epic 49

E19-T04's eval in headless Claude Code gave 52 single writes in 60 turns, 86.7%, one-sided lower bound 77.2%. The eight misses were six turns that called `capture_answer` more than once (five with the same text) and two that put the answer only in the call. No miss came from contention between writers.

The second audit (2026-12-21, section 3.1) splits the misses into omission 7.3%, retries 4.5% and contention 1.5%. Those buckets are illustrative, not the recorded ones. Its first remedy, a single writer, is already the design's one ingester (E23) and E09-T08's contention work. Claude Desktop's failure was two probe processes not sharing session ids; the probe was fixed at `b26440d` and the Desktop rerun is E19-T04's.

Folding exact repeats alone would have given 57 of 60, 95.0%, whose lower bound is still well below 95%. So the fold helps but cannot carry the target alone.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A fold merges two different answers, drops a turn's only capture, or the post-turn check writes a capture the person did not see. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check the original and completed-reply measures and the correction case in [E49-T04](../tickets/E49-T04-host-rerun.md). Record host coverage and apply the 95% target to the measure selected in E49-T01. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.

## Retests

**Retest of 2026-12-26 (E49-T02).** The sixty scripted turns were run again in headless Claude Code 2.1.357 and the hash-only logs kept as a [recorded run](../../../../spikes/clients/card/README.md#the-recorded-run-of-2026-12-26). Every turn was one write before any fold: 60 of 60, lower bound 95.1%, no repeat. The finding above stands for the client it measured. This run adds that the newer client repeated nothing, so the fold changed nothing, and that all 60 turns had text after the call, which the pre-call rate does not compare.
