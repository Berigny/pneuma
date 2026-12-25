//! Local exercise of native messaging over redirected binary pipes.
use pneuma_browser_capture::{read, write};
use std::io::{stdin, stdout, Result};

fn main() -> Result<()> {
    let mut input = stdin().lock();
    #[expect(
        clippy::disallowed_methods,
        reason = "the binary pipe carries only checked native messages"
    )]
    let mut output = stdout().lock();
    while let Some(frame) = read(&mut input)? {
        // Echo the checked envelope byte for byte. No logging of contents.
        write(&mut output, &frame)?;
    }
    Ok(())
}
