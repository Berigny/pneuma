//! Local pipe for the scripted turn comparison.
use pneuma_assistant_eval::{
    harness::{chat, HarnessError},
    Value,
};
use std::io::{self, BufRead, Write};

fn stopped(_: io::Error) -> HarnessError {
    HarnessError {
        part: "pipe",
        detail: "exchange stopped".to_owned(),
    }
}

#[allow(
    clippy::disallowed_methods,
    reason = "standalone synthetic trial binary with its own output pipe"
)]
fn send(message: Value) -> Result<(), HarnessError> {
    let mut line = String::new();
    message.write(&mut line);
    let mut out = io::stdout().lock();
    writeln!(out, "{line}").map_err(stopped)?;
    out.flush().map_err(stopped)
}

fn main() -> Result<(), HarnessError> {
    let input = std::cell::RefCell::new(io::stdin().lock().lines());
    let mode = std::env::args().nth(1).unwrap_or_default();
    chat::run(
        &mode,
        || {
            send(Value::Str("ready".into()))?;
            match input
                .borrow_mut()
                .next()
                .transpose()
                .map_err(stopped)?
                .as_deref()
            {
                Some("next") => Ok(()),
                _ => Err(HarnessError {
                    part: "pipe",
                    detail: "expected next".into(),
                }),
            }
        },
        |packet| {
            send(packet)?;
            input
                .borrow_mut()
                .next()
                .transpose()
                .map_err(stopped)?
                .ok_or(HarnessError {
                    part: "pipe",
                    detail: "missing response".to_owned(),
                })
        },
        send,
    )
}
