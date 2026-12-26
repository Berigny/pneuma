use std::{
    io,
    process::{Child, Command},
};

#[cfg(windows)]
pub(super) fn command() -> Command {
    use std::os::windows::process::CommandExt;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let mut command = Command::new("powershell.exe");
    command
        .creation_flags(CREATE_NO_WINDOW)
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/browser/supervisor.ps1"
        ));
    command
}

#[cfg(windows)]
pub(super) fn stop(child: &mut Child) -> io::Result<()> {
    // The supervisor's last handle to its job closes on process termination.
    child.kill()
}

#[cfg(unix)]
pub(super) fn command() -> Command {
    use std::os::unix::process::CommandExt;
    let mut command = Command::new("/bin/sh");
    command
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/browser/supervisor.sh"
        ))
        .process_group(0);
    command
}

#[cfg(unix)]
pub(super) fn stop(child: &mut Child) -> io::Result<()> {
    // The unreaped supervisor owns this group ID, so it cannot be reused
    // between the liveness check and the signal.
    let status = Command::new("/bin/kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .status()?;
    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("could not stop browser group"))
    }
}
