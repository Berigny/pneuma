//! A planted secret appears in no error, event or report.
//!
//! The crate's only outputs are `Hit`, `Redacted`, the counts map and the
//! `Pattern`/`Class` names. This test builds all of them from an input that
//! contains a synthetic secret and searches each output for the secret bytes.

#![allow(clippy::unwrap_used)]

use pneuma_screen::{leftovers, redact, scan, scan_without, Class, Pattern};

#[test]
fn planted_secret_appears_in_no_output() {
    // A synthetic secret value that is long enough to be a secret-assign hit.
    let secret = b"PLANTED_SECRET_VALUE_12345";
    let input = format!(
        "Here is password={} and some other text.\nAlso password={} again.",
        std::str::from_utf8(secret).unwrap(),
        std::str::from_utf8(secret).unwrap()
    )
    .into_bytes();

    let hits = scan(&input);
    let red = redact(&input);
    let left = leftovers(&input);
    let without = scan_without(&input, Pattern::Bearer);

    let mut outputs: Vec<Vec<u8>> = Vec::new();
    outputs.push(format!("{:?}", hits).into_bytes());
    outputs.push(format!("{:?}", red).into_bytes());
    outputs.push(format!("{:?}", left).into_bytes());
    outputs.push(format!("{:?}", without).into_bytes());
    outputs.push(red.bytes.clone());
    for c in Class::ALL {
        outputs.push(c.name().as_bytes().to_vec());
    }
    for p in Pattern::ALL {
        outputs.push(p.name().as_bytes().to_vec());
    }

    for out in outputs {
        assert!(
            !out.windows(secret.len()).any(|w| w == secret),
            "planted secret found in output"
        );
    }
}
