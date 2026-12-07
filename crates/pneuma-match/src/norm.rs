//! The compare and witness normalisations (contract section 2): design 5's
//! "line endings are unified and runs of spaces become one before
//! comparing", with question 8's default for the witness.
//!
//! Every step names only CR, LF and U+0020, which are single bytes in
//! UTF-8 and never part of another character's bytes, so a normalised text
//! is the captured text with some of those bytes changed or dropped.

use std::collections::BTreeSet;

use crate::error::{MatchError, StepProblem};

/// One step of a normalisation, as the evidence set names it in its
/// `compare_norm` and `witness_norm` lists (section 2.1). Steps run in the
/// order of [`NormStep::ALL`]: the first two touch different characters, so
/// either order gives the same text, and the trim comes last.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NormStep {
    /// Each CR followed by LF is dropped, and each other CR becomes LF.
    LineEnds,
    /// Each run of U+0020 becomes one U+0020.
    Spaces,
    /// U+0020 and LF are dropped at both ends, in any mix.
    Trim,
}

impl NormStep {
    /// The three, in the order they run.
    pub const ALL: [NormStep; 3] = [NormStep::LineEnds, NormStep::Spaces, NormStep::Trim];

    /// The evidence set's name for the step, a value of the enum `norm`.
    pub fn name(self) -> &'static str {
        match self {
            NormStep::LineEnds => "crlf-and-cr-to-lf",
            NormStep::Spaces => "collapse-u0020",
            NormStep::Trim => "trim-u0020-lf",
        }
    }

    /// The step the evidence set names so.
    pub fn from_name(name: &str) -> Option<NormStep> {
        NormStep::ALL.into_iter().find(|s| s.name() == name)
    }
}

/// A normalisation: the compare normalisation, under which a quote is
/// found, or the witness normalisation, under which a copy equals its reply
/// (section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Norm {
    /// CRLF and lone CR become LF, and each run of U+0020 one; nothing
    /// else.
    Compare,
    /// The compare normalisation, then U+0020 and LF trimmed at both ends.
    Witness,
}

impl Norm {
    /// The two, in the contract's order.
    pub const ALL: [Norm; 2] = [Norm::Compare, Norm::Witness];

    /// Its name in the vectors.
    pub fn name(self) -> &'static str {
        match self {
            Norm::Compare => "compare",
            Norm::Witness => "witness",
        }
    }

    /// The evidence set's parameter that lists its steps.
    pub fn param(self) -> &'static str {
        match self {
            Norm::Compare => "compare_norm",
            Norm::Witness => "witness_norm",
        }
    }

    /// Its steps, in the order they run.
    pub fn steps(self) -> &'static [NormStep] {
        match self {
            Norm::Compare => &NormStep::ALL[..2],
            Norm::Witness => &NormStep::ALL,
        }
    }

    /// The text under this normalisation.
    pub fn apply(self, text: &str) -> String {
        run(text, self.steps(), None)
    }

    /// The text under this normalisation with one step left out, the
    /// removal seam of foundation 2.5. Leaving out a step the
    /// normalisation does not apply changes nothing.
    pub fn without(self, text: &str, step: NormStep) -> String {
        run(text, self.steps(), Some(step))
    }

    /// Whether an evidence set's list of steps for this normalisation,
    /// `compare_norm` or `witness_norm`, is exactly the steps this crate
    /// applies (section 2.4). A repeated name is read once, as the set
    /// keeps an enum list's values as a set. The problems come in list
    /// order, each name once, then the steps not named in the order of
    /// [`NormStep::ALL`].
    pub fn check<S: AsRef<str>>(self, names: &[S]) -> Result<(), Vec<StepProblem>> {
        let mut problems = Vec::new();
        let mut seen = BTreeSet::new();
        for name in names {
            let name = name.as_ref();
            if !seen.insert(name) {
                continue;
            }
            let error = match NormStep::from_name(name) {
                None => MatchError::UnknownStep,
                Some(step) if !self.steps().contains(&step) => MatchError::StepNotApplied,
                Some(_) => continue,
            };
            problems.push(StepProblem {
                error,
                step: name.to_owned(),
            });
        }
        for step in self.steps() {
            if !seen.contains(step.name()) {
                problems.push(StepProblem {
                    error: MatchError::StepNotNamed,
                    step: step.name().to_owned(),
                });
            }
        }
        if problems.is_empty() {
            Ok(())
        } else {
            Err(problems)
        }
    }
}

/// The compare normalisation (section 2.2): CRLF and lone CR become LF,
/// and each run of U+0020 becomes one; nothing else, so no case folding,
/// no NFC or NFD, and tabs and other spaces as they were. Offsets into a
/// normalised text are byte offsets into its UTF-8.
pub fn normalise(text: &str) -> String {
    Norm::Compare.apply(text)
}

/// The witness normalisation (section 2.3): the compare normalisation,
/// then U+0020 and LF trimmed at both ends.
pub fn witness_normalise(text: &str) -> String {
    Norm::Witness.apply(text)
}

/// Whether a copy and a reply are equal in bytes after the witness
/// normalisation (section 2.3).
pub fn witness_equal(a: &str, b: &str) -> bool {
    witness_normalise(a) == witness_normalise(b)
}

/// The steps of `steps` but `skip`, in the order of [`NormStep::ALL`].
fn run(text: &str, steps: &[NormStep], skip: Option<NormStep>) -> String {
    let on = |step: NormStep| steps.contains(&step) && skip != Some(step);
    let (line_ends, spaces) = (on(NormStep::LineEnds), on(NormStep::Spaces));
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' if line_ends => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push('\n');
            }
            ' ' if spaces && out.ends_with(' ') => {}
            _ => out.push(c),
        }
    }
    if on(NormStep::Trim) {
        out.trim_matches([' ', '\n']).to_owned()
    } else {
        out
    }
}
