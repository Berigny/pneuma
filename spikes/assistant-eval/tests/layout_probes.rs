//! E59-T07. Exercise both statement policies, ordinary order, and the
//! two views of the same budget on seeded input without any archived answers.
#![cfg(feature = "layout-measure")]

use pneuma_assistant_eval::harness::{run, run_with, Prototype, Settings};
use pneuma_assistant_eval::{generate, Params};

#[test]
fn layout_probes_preserve_the_original_run_and_each_source_policy() {
    let params = Params {
        seed: 47,
        periods: 24,
        turns: 6,
        probe_every: 8,
        ..Params::default()
    };
    let person = generate(&params);
    let settings = Settings {
        trace: true,
        ..Settings::default()
    };
    let dir = tempfile::tempdir().expect("temporary folder");
    let base = run(&person, &params, &settings, dir.path()).expect("ordinary run");
    let dir = tempfile::tempdir().expect("temporary folder");
    let arms = [
        Prototype::StatedReplace,
        Prototype::Paired,
        Prototype::PairedHeld,
        Prototype::Order,
        Prototype::Brief,
    ];
    let measured = run_with(&person, &params, &settings, dir.path(), &arms).expect("measured run");
    assert!(measured.text.starts_with(&base.text));
    let probes = base.of("trace").len();
    assert!(probes > 0);
    for arm in arms {
        let returned = measured
            .of("result")
            .into_iter()
            .filter(|r| r.str("arm") == arm.name())
            .count();
        assert_eq!(returned, probes);
    }
}
