//! E58-T02. Keep the smallest observed gap between the script's outside
//! reads and the labels the fold can derive from each capture path.

use pneuma_assistant_eval::harness::{run, Settings};
use pneuma_assistant_eval::{generate, Params, Value};

#[test]
fn seed_two_distinguishes_the_injected_hook_and_card_from_their_labels() {
    let params = Params {
        seed: 2,
        periods: 1,
        ..Params::default()
    };
    let person = generate(&params);
    let settings = Settings {
        trace: true,
        ..Settings::default()
    };
    let dir = tempfile::tempdir().expect("throwaway vault");
    let report = run(&person, &params, &settings, dir.path()).expect("one period");
    let result = report
        .of("result")
        .into_iter()
        .find(|r| r.str("probe") == "p00006" && r.str("arm") == "vault")
        .expect("the vault result");
    // The answer key calls for abstention. The common word alone returns
    // four hits, two of which the generator marked as outside page reads.
    assert_eq!(result.get("abstain"), Some(&Value::Bool(true)));
    assert_eq!(result.int("items"), Some(4));
    assert_eq!(result.int("tainted"), Some(2));

    let trace = report
        .of("trace")
        .into_iter()
        .find(|r| r.str("probe") == "p00006")
        .expect("the same probe");
    assert_eq!(trace.str("abstain"), "none");
    let Some(Value::List(hits)) = trace.get("hits") else {
        panic!("missing trace hits");
    };
    for (id, path, labelled) in [("t000006", "hook", true), ("t000003", "card", false)] {
        let turn = person
            .of("turn")
            .into_iter()
            .find(|turn| turn.str("id") == id)
            .expect("the scripted turn");
        assert_eq!(turn.str("kind"), "tainted");
        assert_eq!(turn.str("path"), path);
        assert!(!turn.str("outside").is_empty());
        assert!(result.strs("turns").contains(&id));

        let hit = hits
            .iter()
            .find(|hit| hit.str("turn") == id)
            .expect("a hit");
        assert_eq!(hit.str("path"), path);
        assert_eq!(hit.int("terms"), Some(1));
        assert_eq!(hit.get("injected"), Some(&Value::Bool(true)));
        assert_eq!(hit.get("labelled"), Some(&Value::Bool(labelled)));
    }
}
