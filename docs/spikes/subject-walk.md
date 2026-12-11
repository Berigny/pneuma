# Synthetic subject walk

Run from the repository root with Python 3.11 or later.

```sh
python -B tools/spike_subject_walk.py
```

The script uses the existing reference rule engine and
[`spikes/subject-walk.toml`](../../spikes/subject-walk.toml). All evidence is
scripted. A job with a 30-second limit timed out. A controlled rerun made
progress and finished in 42 seconds. The policy permits a job-specific
60-second override. A later comparable run recorded a stall.

| Case | Walk and expected result |
|---|---|
| Describe the timeout at sequence 10 | S1 ends at node 3 with the checked rerun established. |
| Consider the override at sequence 10 | S2 reaches node 7. The override is warranted at node 5, the result keeps that strength through a fixed reporting rule at node 6, and adoption is unknown at node 7. |
| Revisit the override at sequence 11 | The checked stall defeats the recommendation. Reporting loses its premise. The earlier checked rerun remains established. |

Replay reads the saved proposal and fact snapshot again and checks the entire
result. The spike exercises the order of the node markers and how existing
rule traces carry support across nodes. It uses in-memory synthetic
snapshots. The Phase 3 implementation adds the vault schema, actual
ingestion and offline export verification described in the
[contract](../contracts/subject-walk.md).
