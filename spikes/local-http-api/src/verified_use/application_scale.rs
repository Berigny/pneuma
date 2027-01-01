//! Synthetic application benchmark. This deliberately uses the real
//! capture path and counts persisted profile records, including metadata.
//! Gate C uses a different generated workload and its own 200-event batches.

use super::*;
use std::time::Instant;

#[tokio::test]
#[ignore = "creates a large throwaway on-disk vault"]
async fn durable_application_read() {
    let root = TempDir::new().expect("temporary");
    let mut turns = 0;
    let mut sources = Vec::new();
    let mut times = Vec::new();
    for size in [8_000, 50_000] {
        let count = in_vault(&root, |c| {
            while c.vault().facts().items().len() < size {
                let session = format!("fixture{}", turns / 100);
                let turn = format!("turn-{}", turns % 100 + 1);
                let mut record = request(
                    &session,
                    &turn,
                    &format!("Inspect item{turns} in group{}.", turns % 100),
                );
                record.prompt = format!("Check fixture {turns}");
                let now = Instant::now();
                let saved = record_turn_inner(c, record, &[]).expect("write");
                times.push(now.elapsed().as_micros());
                assert_eq!(saved.written, "new");
                sources.push(saved.reply_id.expect("captured"));
                turns += 1;
                if turns % 500 == 0 {
                    eprintln!(
                        "progress turns={turns} rows={}",
                        c.vault().facts().items().len()
                    );
                }
            }
            c.vault().facts().items().len()
        });
        let now = Instant::now();
        let bridge = start(&root);
        let reopen = now.elapsed().as_millis();
        let mut samples = Vec::new();
        let mut cold = 0;
        for i in 0..=200 {
            let n = (i * 7919) % turns;
            let req = RecallRequest {
                query: format!("item{n}"),
                limit: 6,
            };
            let now = Instant::now();
            let result = bridge.search(req).await.expect("lookup");
            let us = now.elapsed().as_micros();
            if i == 0 {
                cold = us;
            } else {
                samples.push(us);
            }
            assert_eq!(result.records.len(), 1);
            assert_eq!(result.records[0].id, sources[n]);
            assert!(result.receipt.is_none());
        }
        let mut broad = Vec::new();
        for _ in 0..200 {
            let now = Instant::now();
            let hits = bridge
                .search(RecallRequest {
                    query: "Inspect".into(),
                    limit: 6,
                })
                .await
                .expect("common");
            broad.push(now.elapsed().as_micros());
            assert_eq!(hits.records.len(), 6);
            assert_eq!(
                hits.records.iter().map(|r| &r.id).collect::<Vec<_>>(),
                sources.iter().rev().take(6).collect::<Vec<_>>()
            );
        }
        bridge.shutdown().expect("close");
        times.sort_unstable();
        samples.sort_unstable();
        broad.sort_unstable();
        eprintln!("application requested={size} rows={count} turns={turns} capture_p95_us={} reopen_ms={reopen} cold_us={cold} warm_p95_us={} common_p95_us={}", times[(times.len()*95).div_ceil(100)-1],samples[189],broad[189]);
    }
}
