# What the next trial has to show

The [layout comparison](../../epic-59-order-and-fact-axes/findings/07-axes-measure.md) found 817 of 1,046 answers through checked facts, including 82 of 200 old rare probes. Every layout returned the same offsets. On the 1,316 placed questions the four-axis median lookup was 1.7 µs versus 1.4 µs for sorted columns. Median builds took 16.4 and 20.8 µs. The largest table held 318 rows. The [dated comparison](../../epic-59-order-and-fact-axes/findings/07-dated-layouts.md) held at most two per day. Keep these panels as historical evidence. Larger synthetic workloads can establish a crossover but cannot establish how common those questions will be.

The [three earlier trials](../../epic-63-long-lived-retrieval/findings/99-finalise.md) found 14 of 16 eligible answers after one clarification, at most 6 of 12 distinct old facts with independent support and 20 of 26 fresh answers under strict withholding. Those are separate comparisons. Preserve the distinction between hits, correct identities, complete answers and safe silence. Report every gain, loss, stale answer and prohibited source. A person's own witnessed statement can only support an explicitly attributed claim in this experiment.

## Decision rule

Require the same evidence, source checks, ordered answers and scope for every competing reader. Report the cost to build and to query, the number of queries per unchanged cut, memory and latency distributions. Test broad and absent requests as well as selective ones. Keep the simpler reader unless the complete path wins on a representative mix after charging for rebuilds and verification. Record which input distributions remain synthetic or unmeasured. Never use latency assertions as CI correctness tests.

The research targets remain above 80% correct answers on new histories, above 60% distinct rare recovery, under 5% false responses, no stale or blocked disclosures and at least 70% context savings where measured. A miss is a reportable outcome. No change to stored bytes, grades, rules or shipped tools is authorised by a measurement.
