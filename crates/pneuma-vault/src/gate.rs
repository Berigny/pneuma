//! The batch clock (contract section 8.3): the clock the vault hands CER.
//! Before each write batch the vault reads its own clock until the reading,
//! cut to the millisecond, is past the last batch's `received_at`, and
//! keeps that reading for the one CER takes when it commits. So no two
//! batches share a `received_at` (question 28's default; state contract,
//! reading 1).

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use evidence_log::clock::truncate_millis;
use evidence_store::Clock;
use pneuma_profile::Timestamp;

use crate::error::VaultError;

/// How many readings a batch waits for before it is refused.
pub const CLOCK_READS: u32 = 100;

/// The pause after a reading that is not past the last batch's.
pub const CLOCK_PAUSE: Duration = Duration::from_millis(1);

struct Inner {
    clock: Box<dyn Clock>,
    ready: Option<Timestamp>,
}

/// The vault's own clock and the reading it has opened the next batch at.
/// Clones share both, so the clock a log keeps across a reopen is the one
/// the vault opens its batches with.
#[derive(Clone)]
pub(crate) struct Gate(Arc<Mutex<Inner>>);

impl Gate {
    /// A gate over this clock.
    pub(crate) fn new(clock: Box<dyn Clock>) -> Gate {
        Gate(Arc::new(Mutex::new(Inner { clock, ready: None })))
    }

    /// The clock to give CER.
    pub(crate) fn clock(&self) -> Box<dyn Clock> {
        Box::new(BatchClock(self.clone()))
    }

    fn inner(&self) -> MutexGuard<'_, Inner> {
        // A panic while the lock is held cannot leave the fields half
        // changed, so a poisoned lock is still safe to use.
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Open the next batch: read the clock until its reading, cut to the
    /// millisecond, is past `last`, pausing after each that is not, at most
    /// [`CLOCK_READS`] times; then keep that reading for CER's commit, and
    /// return it. `clock-behind` when no reading is past it. With no
    /// `last`, the first reading opens the batch.
    pub(crate) fn open_past(&self, last: Option<Timestamp>) -> Result<Timestamp, VaultError> {
        let mut inner = self.inner();
        inner.ready = None;
        for _ in 0..CLOCK_READS {
            let now = inner.clock.now();
            if last.is_none_or(|last| truncate_millis(now) > last) {
                inner.ready = Some(now);
                return Ok(now);
            }
            std::thread::sleep(CLOCK_PAUSE);
        }
        Err(VaultError::ClockBehind)
    }
}

/// The clock CER reads once per transaction: the reading the vault opened
/// the batch at, once, and otherwise the vault's clock itself.
struct BatchClock(Gate);

impl Clock for BatchClock {
    fn now(&self) -> Timestamp {
        let mut inner = self.0.inner();
        match inner.ready.take() {
            Some(t) => t,
            None => inner.clock.now(),
        }
    }
}
