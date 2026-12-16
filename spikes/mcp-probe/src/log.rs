//! The log: every event of the probe and of the MCP library at or above
//! the level asked for, one line each, on standard error. Standard output
//! carries the protocol alone at every level.
//!
//! The library's events at `debug` and `trace` quote the messages it
//! receives and sends. The probe's messages are the tests' own, so every
//! level is safe here; the default is `warn`. Copied from the thin MCP
//! spike's log (`spikes/mcp-thin/src/log.rs`), since the two spikes share
//! no crate.

use std::fmt::{self, Write as _};
use std::io::Write as _;

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Level, Metadata, Subscriber};

/// A subscriber that writes each enabled event as one line on standard
/// error. Spans are not kept.
#[derive(Clone, Copy, Debug)]
pub struct Stderr {
    max: Level,
}

impl Stderr {
    /// A subscriber for events at `max` or less verbose.
    pub fn new(max: Level) -> Stderr {
        Stderr { max }
    }
}

/// The line an event is written as: its level, its target and its fields.
pub fn line(event: &Event<'_>) -> String {
    let m = event.metadata();
    let mut out = format!("{} {}:", m.level(), m.target());
    event.record(&mut Fields(&mut out));
    out
}

struct Fields<'a>(&'a mut String);

impl Visit for Fields<'_> {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        let _ = write!(self.0, " {}={value:?}", field.name());
    }
}

impl Subscriber for Stderr {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= self.max
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::from_level(self.max))
    }

    fn new_span(&self, _span: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _span: &Id, _values: &Record<'_>) {}

    fn record_follows_from(&self, _span: &Id, _follows: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let text = line(event);
        let _ = writeln!(std::io::stderr().lock(), "{text}");
    }

    fn enter(&self, _span: &Id) {}

    fn exit(&self, _span: &Id) {}
}

/// Make [`Stderr`] at `max` the process's subscriber. False when one was
/// set already.
pub fn install(max: Level) -> bool {
    tracing::subscriber::set_global_default(Stderr::new(max)).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The metadata of an info span, taken from a real call site.
    fn info_metadata() -> &'static Metadata<'static> {
        tracing::subscriber::with_default(Stderr { max: Level::TRACE }, || {
            tracing::info_span!("probe")
                .metadata()
                .expect("an enabled span has metadata")
        })
    }

    #[test]
    fn levels_above_the_most_verbose_are_off() {
        let meta = info_metadata();
        assert!(Stderr { max: Level::INFO }.enabled(meta));
        assert!(Stderr { max: Level::TRACE }.enabled(meta));
        assert!(!Stderr { max: Level::WARN }.enabled(meta));
        assert_eq!(
            Stderr { max: Level::WARN }.max_level_hint(),
            Some(LevelFilter::WARN)
        );
    }
}
