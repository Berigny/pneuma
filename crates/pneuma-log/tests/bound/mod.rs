//! A time bound on a test binary (Epic 43, E43-T01). A mutant that stops a
//! loop from advancing hangs every test that meets the loop, and
//! cargo-mutants could then only time the whole run out, which fails it.
//! Each test binary of this crate starts this bound in its first test, the
//! one whose name sorts first, since tests start in the order of their
//! names. If the binary is still running when the bound passes, it ends
//! with a failure, so such a mutant is caught (docs/contracts/ci.md,
//! section 4).

use std::process;
use std::thread;
use std::time::Duration;

/// Many times longer than any of this crate's test binaries takes.
pub const BOUND: Duration = Duration::from_secs(120);

/// Ends this process with a failure once the bound has passed.
#[allow(
    clippy::disallowed_methods,
    reason = "a test bound: the library itself has no thread, clock or process"
)]
pub fn start() {
    thread::spawn(|| {
        thread::sleep(BOUND);
        eprintln!(
            "this test binary ran past its bound of {} seconds",
            BOUND.as_secs()
        );
        process::exit(1);
    });
}
