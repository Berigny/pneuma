//! Windows and the recall state (contract section 5; design 5, "Change
//! over time").

use crate::error::GradeError;
use crate::grade::Grade;

/// The decay windows, the parameters of a decay rule set: for the first
/// version, `pneuma-rules-decay/0`, 1, 2, 7 and 3. Every value is allowed,
/// 0 included (reading 15).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Windows {
    /// Thin rolls off at this age or more.
    pub thin_rolloff: u32,
    /// Disputed expires at this age or more.
    pub disputed_expiry: u32,
    /// An Established record gains a fade tick at each positive multiple
    /// of this age; 0 gives no tick.
    pub fade_every: u32,
    /// An Established record is faded with this many ticks or more.
    pub fade_out: u32,
}

/// The rules of the windows, each one part a `*_without` seam can leave
/// out (foundation 2.5). [`recall_state_without`] reads three of them and
/// [`ticks_without`](crate::ticks_without) the other two; each ignores the
/// rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum WindowRule {
    /// Thin rolls off at `thin_rolloff`.
    ThinRollOff,
    /// Disputed expires at `disputed_expiry`.
    DisputedExpiry,
    /// A fade tick at each multiple of `fade_every`.
    FadeTick,
    /// A tick counts only if the record is Established as that period
    /// starts.
    EstablishedAtStart,
    /// Established is faded at `fade_out` ticks.
    FadeOut,
}

impl WindowRule {
    /// The five, in the order of the contract's Ablation table.
    pub const ALL: [WindowRule; 5] = [
        WindowRule::ThinRollOff,
        WindowRule::DisputedExpiry,
        WindowRule::FadeTick,
        WindowRule::EstablishedAtStart,
        WindowRule::FadeOut,
    ];

    /// The rule's name, as the contract's Ablation table writes it.
    pub fn name(self) -> &'static str {
        match self {
            WindowRule::ThinRollOff => "thin-roll-off",
            WindowRule::DisputedExpiry => "disputed-expiry",
            WindowRule::FadeTick => "fade-tick",
            WindowRule::EstablishedAtStart => "established-at-start",
            WindowRule::FadeOut => "fade-out",
        }
    }
}

/// Whether a record is in recall.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum RecallState {
    /// In recall.
    In,
    /// Thin, at `thin_rolloff` or older.
    RolledOff,
    /// Disputed, at `disputed_expiry` or older.
    Expired,
    /// Established, with `fade_out` ticks or more.
    Faded,
    /// Collapsed: kept for audit, never recalled.
    Never,
}

impl RecallState {
    /// The five.
    pub const ALL: [RecallState; 5] = [
        RecallState::In,
        RecallState::RolledOff,
        RecallState::Expired,
        RecallState::Faded,
        RecallState::Never,
    ];

    /// The state's name, as the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            RecallState::In => "in",
            RecallState::RolledOff => "rolled-off",
            RecallState::Expired => "expired",
            RecallState::Faded => "faded",
            RecallState::Never => "never",
        }
    }
}

/// Whether a record whose final grade is `g` is in recall at `age`, the
/// current period less its write period, with `ticks` fade ticks
/// ([`ticks`](crate::ticks)). Collapsed is never in; Thin rolls off at
/// `thin_rolloff`; Disputed expires at `disputed_expiry`; Established is
/// faded with `fade_out` ticks; Durable holds. The state follows from the
/// grade, the age and the ticks alone, so a record lifted back into a
/// grade that is in recall at its age is in again (reading 17).
///
/// Refuses a negative age with [`GradeError::NegativeAge`], never reading
/// it as 0 (foundation 2.4).
pub fn recall_state(
    g: Grade,
    age: i64,
    ticks: u64,
    w: &Windows,
) -> Result<RecallState, GradeError> {
    state_with(g, age, ticks, w, None)
}

/// [`recall_state`] with one rule left out: the removal seam.
pub fn recall_state_without(
    g: Grade,
    age: i64,
    ticks: u64,
    w: &Windows,
    rule: WindowRule,
) -> Result<RecallState, GradeError> {
    state_with(g, age, ticks, w, Some(rule))
}

fn state_with(
    g: Grade,
    age: i64,
    ticks: u64,
    w: &Windows,
    without: Option<WindowRule>,
) -> Result<RecallState, GradeError> {
    let on = |rule: WindowRule| without != Some(rule);
    if age < 0 {
        return Err(GradeError::NegativeAge);
    }
    Ok(match g {
        Grade::Collapsed => RecallState::Never,
        Grade::Thin if on(WindowRule::ThinRollOff) && age >= i64::from(w.thin_rolloff) => {
            RecallState::RolledOff
        }
        Grade::Disputed
            if on(WindowRule::DisputedExpiry) && age >= i64::from(w.disputed_expiry) =>
        {
            RecallState::Expired
        }
        Grade::Established if on(WindowRule::FadeOut) && ticks >= u64::from(w.fade_out) => {
            RecallState::Faded
        }
        _ => RecallState::In,
    })
}
