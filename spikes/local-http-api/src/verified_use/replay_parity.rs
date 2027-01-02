//! The reusable projection only proposes IDs. Rebuild it from scratch at
//! each cut as the control. No source check or plaintext crosses a read.
use super::*;

fn search() -> RecallRequest {
    RecallRequest {
        query: "southern".into(),
        limit: 6,
    }
}

fn control(
    c: &Capturer<'_, SqliteLog>,
    cache: &mut foundation::Cache,
    id: &RecordId,
    expected: bool,
    changed: bool,
) -> Vec<u8> {
    let head = session_read::checked_head(c.vault()).expect("clean history");
    let counts = factors(c, id);
    let mut full = foundation::Cache::default();
    let rebuilt = full
        .read(c, search(), true, true)
        .expect("fresh projection");
    assert_eq!(
        rebuilt.records.iter().any(|r| r.id == id.as_str()),
        expected
    );
    let reference = serde_json::to_vec(&rebuilt).expect("full response");
    #[cfg(feature = "trial-lookup")]
    {
        let mut map = foundation::Cache::reference();
        let original = map.read(c, search(), true, true).expect("reference map");
        assert_eq!(
            serde_json::to_vec(&original).expect("map response"),
            reference
        );
    }
    for first in [true, false] {
        let (result, timing) = cache.read_timed(c, search());
        let result = result.expect("reusable projection");
        assert_eq!(timing.projection_build_us.is_some(), first && changed);
        assert_eq!(serde_json::to_vec(&result).expect("result"), reference);
        assert!(result.receipt.is_none());
        assert_eq!(session_read::checked_head(c.vault()).expect("head"), head);
        assert_eq!(factors(c, id), counts);
    }
    reference
}

#[tokio::test]
async fn warmed_and_rebuilt_reads_agree_across_taint_clearance_erasure_and_restore() {
    let dir = TempDir::new().expect("fixture");
    let bridge = start(&dir);
    bridge.identity().expect("bootstrap");
    bridge.shutdown().expect("close");
    let source = seed(&dir);
    let (id, before) = in_vault(&dir, |c| {
        // A session can only flag a reply it observed before the restart.
        let id = citation(c, &source, "one", "1", QUOTE);
        let mut cached = foundation::Cache::default();
        control(c, &mut cached, &id, true, true);
        flag(c, "one", &id);
        control(c, &mut cached, &id, false, true);
        clear(c, &id, 1);
        let current = control(c, &mut cached, &id, true, true);
        clear(c, &id, 1);
        assert_eq!(control(c, &mut cached, &id, true, false), current);
        (id, current)
    });
    let vault = dir.path().join("vault");
    let keys = dir.path().join("keys");
    let witness = |name: &str| {
        let file = dir.path().join(name);
        restore::save_position(&vault, &keys, &file).expect("closed fixture");
        restore::read_position(&file).expect("witness")
    };
    let initial = witness("before-loss");
    let restored = CaptureBridge::start_restored(vault.clone(), keys.clone(), initial.clone())
        .expect("current witness");
    let cold = restored
        .search(search())
        .await
        .expect("first restored read");
    assert_eq!(serde_json::to_vec(&cold).expect("cold bytes"), before);
    restored.shutdown().expect("close for loss");

    erase_source(&dir, &id);
    let after = in_vault(&dir, |c| {
        control(c, &mut foundation::Cache::default(), &id, false, true)
    });
    assert_ne!(before, after);
    assert!(CaptureBridge::start_restored(vault.clone(), keys.clone(), initial).is_err());
    let restored =
        CaptureBridge::start_restored(vault.clone(), keys.clone(), witness("after-loss"))
            .expect("new witness");
    for _ in 0..2 {
        let got = restored.search(search()).await.expect("restored response");
        assert_eq!(serde_json::to_vec(&got).expect("restored bytes"), after);
    }
    restored.shutdown().expect("close");
}
