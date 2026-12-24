# Review · Snapshot opened in pieces

Reviewed `f3b4632` against the four pinned engineering records. The online strict plan walk verified the pinned jobs and named cases. The record for E54-T04 uses the successful Linux scale job at `ed47ad1`, where the macOS job did not start. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [Rust report](https://github.com/Berigny/pneuma/actions/runs/51460743861/artifacts/17719015438)

| Rule | Review |
|---|---|
| RULE-54-01 | The captured index line breaks the text form down by record lines, rows and posting ids at 50,000 records. The load line supplies the saved-file size, memory held and peak added. |
| RULE-54-02 | The owner approved the new index snapshot format and stale-format rebuild. The current allowance is 256,000,000 bytes added at peak. |
| RULE-54-03 | The validated reference and Rust vectors agree on the saved bytes. The pinned tests refuse other formats, rebuild and compare the loaded index with the rebuilt one, including recall on a small vault. |
| RULE-54-04 | The named cases refuse missing, moved, repeated, cut-off and other-snapshot pieces and verify the position and final-piece binding. No partial index is returned after a refusal. |
| RULE-54-04-PEAK | Five loads at 50,000 records give 0.856649 s p95 and 104,345,600 bytes peak added. The same Rust report checks the open-time binding and fallback. |

The scale job at `ed47ad1` captures timings on the full-size vault. The pinned recall comparison used 40 records. The on-demand `snapshot-recall` job checks full recall replies on a 50,000-record vault, including a probe with no matching scope. The finalisation ticket cites that job's report. A result difference, an old or damaged snapshot accepted as valid, or a missing full-size measurement blocks the handoff.

The handoff supplies the checked snapshot path to E15-T01 and the load time and peak figures to E47-T04. The receiving reviewers accept their handoffs separately.

The first full-size comparison at `b6e3f58` matched the canonical index bytes and 200 replies, covering 1,622 hits, 78 abstentions and a separate empty-scope abstention. Its snapshot load was 1.114145 s p95 and the peak added was 90,357,760 bytes. Timed recall missed at 68.121 ms p95 against 50 ms. The scale job failed, so these figures remain observations. [Run 51478012445](https://github.com/Berigny/pneuma/actions/runs/51478012445/job/159083413198) · [Timings artifact](https://github.com/Berigny/pneuma/actions/runs/51478012445/artifacts/17725521311)

Run 51480975361 on the same revision matched the replies again. Snapshot load was 1.092627 s p95 with 94,310,400 bytes added at peak, and timed recall missed at 60.124 ms p95. The separate review test captures equality without running the timed workload. [Second scale job](https://github.com/Berigny/pneuma/actions/runs/51480975361/job/159093188069) · [Second timings artifact](https://github.com/Berigny/pneuma/actions/runs/51480975361/artifacts/17725837162)
