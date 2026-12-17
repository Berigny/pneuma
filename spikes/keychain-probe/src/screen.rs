//! The show-once screen, a prototype: the text the person sees when the
//! vault is made, with the recovery key read from the keychain, shown the
//! first time it is asked for and never again.
//!
//! "Once" is kept in the keychain beside the key: the screen first adds
//! the item that marks the key shown, which Keychain Services refuses when
//! it is there already, and shows the key only when that add succeeded. So
//! two screens can never both show it, and a screen cut short after the
//! mark shows nothing rather than showing the key a second time. The
//! screen writes to the terminal it is given, never to a file or a log.
//! The screens that ship are E25-T03's, in the viewer; this one settles
//! the rule and where its state lives, not the look.

use std::io::Write;

use zeroize::Zeroizing;

use crate::keychain::ProbeKeychain;
use crate::ProbeError;

/// What the screen did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shown {
    /// It showed the key, for the first and only time.
    Now,
    /// The key was shown before, so it showed the refusal and no key.
    Before,
}

/// The screen's heading.
pub const HEADING: &str = "Your recovery key";

/// What the screen says under the key.
pub const ADVICE: &str = "Write this key down and keep it away from this Mac. \
With it alone you can restore the vault if the keys on this Mac are lost. \
It is shown now and never again.";

/// What the screen says when the key was shown before.
pub const NOT_AGAIN: &str = "The recovery key was shown when the vault was made, \
and is not shown again.";

/// The key's 32 bytes as the screen shows them: 64 lowercase hex digits in
/// four lines of four groups of four, the groups joined by `-`. Each line
/// holds 8 of the key's bytes.
pub fn key_lines(key: &[u8]) -> Vec<Zeroizing<String>> {
    key.chunks(8)
        .map(|eight| {
            let mut line = Zeroizing::new(String::with_capacity(19));
            for (i, pair) in eight.chunks(2).enumerate() {
                if i > 0 {
                    line.push('-');
                }
                for b in pair {
                    line.push(char::from(HEX[usize::from(b >> 4)]));
                    line.push(char::from(HEX[usize::from(b & 0xf)]));
                }
            }
            line
        })
        .collect()
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// Show the recovery key on `terminal`, the first time only: mark it shown
/// in the keychain, then read it from the keychain and write the screen.
/// Every later call writes [`NOT_AGAIN`] and no key.
pub fn show_once(keychain: &ProbeKeychain, terminal: &mut dyn Write) -> Result<Shown, ProbeError> {
    if !keychain.mark_shown()? {
        writeln!(terminal, "{HEADING}\n\n{NOT_AGAIN}")?;
        terminal.flush()?;
        return Ok(Shown::Before);
    }
    let key = keychain.recovery_bytes()?;
    let mut text = Zeroizing::new(format!("{HEADING}\n\n"));
    for line in key_lines(&key) {
        text.push_str("    ");
        text.push_str(&line);
        text.push('\n');
    }
    text.push('\n');
    text.push_str(ADVICE);
    text.push('\n');
    terminal.write_all(text.as_bytes())?;
    terminal.flush()?;
    Ok(Shown::Now)
}
