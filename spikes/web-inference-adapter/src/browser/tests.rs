use super::{finish, worker_command, AttemptDir, Scenario};
use crate::ProviderError;
use std::{
    fs, io,
    path::Path,
    process::Command,
    thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "requires Node, locked playwright-core and installed Chromium"]
fn browser_worker_forced_timeout_disposes_chromium_and_profile(
) -> Result<(), Box<dyn std::error::Error>> {
    let evidence = AttemptDir::create(&std::env::temp_dir())?;
    let scratch = AttemptDir::create(&evidence.0)?;
    let profile_parent = scratch.0.clone();
    let marker = evidence.0.join("started-pid");
    let fixture =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/stalled_browser_worker.cjs");

    let mut child = worker_command(&fixture, Scenario::Stall, 1, false, &scratch)
        .env("PNEUMA_TEST_BROWSER_PID", &marker)
        .spawn()?;
    let cancellation = child.stdin.take();
    let start = Instant::now();
    let outcome = finish(child, scratch, Duration::from_secs(8));
    drop(cancellation);

    assert!(
        matches!(outcome, Err(ProviderError::Transient(ref reason)) if reason == "browser worker did not finish"),
        "{outcome:?}"
    );
    let pid = fs::read_to_string(marker)?.parse::<u32>()?;
    assert!(pid > 0);
    assert!(!profile_parent.try_exists()?);
    let deadline = Instant::now() + Duration::from_secs(2);
    while browser_alive(pid)? {
        assert!(
            Instant::now() < deadline,
            "the stalled worker's Chromium is still alive"
        );
        thread::sleep(Duration::from_millis(30));
    }
    eprintln!(
        "forced worker disposal and profile removal in {} ms",
        start.elapsed().as_millis()
    );
    Ok(())
}

#[cfg(windows)]
fn browser_alive(pid: u32) -> io::Result<bool> {
    let output = Command::new("tasklist.exe")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            "could not inspect the test browser process",
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).contains(&format!("\",\"{pid}\",")))
}

#[cfg(unix)]
fn browser_alive(pid: u32) -> io::Result<bool> {
    let output = Command::new("ps")
        .args(["-o", "stat=", "-p", &pid.to_string()])
        .output()?;
    let state = String::from_utf8_lossy(&output.stdout);
    let state = state.trim();
    Ok(!state.is_empty() && !state.starts_with('Z'))
}
