//! The final grade (contract section 4): the counted grade, the
//! model-written cap, and what the standing set concludes.
//!
//! The standing set (`rules/standing.toml`) decides whether a supersession
//! or contradiction stands and what it does: `demoted(t)`, one atom however
//! many supersessions of `t` stand, and `disputed(t)` for a target it reads
//! as Thin, which its conflict `superseded` blocks while `demoted(t)`
//! holds. This module applies those two conclusions. It never counts
//! supersessions or reads a contradiction, so the precedence of the step
//! over the mark is written once, in the set (readings 1, 9 and 10).
//!
//! Question 5's sixth reading, the cap before the mark, is the set's fact
//! `thin(t)`, which plain code writes from the grade counted and capped
//! ([`Graded::capped`]). A stricter reading would write it from
//! [`Graded::counted`] instead, or only for an uncapped record; no code
//! here would change, only these doc comments (contract section 4.4).

use crate::error::GradeError;
use crate::grade::Grade;

/// What decides a record's final grade beside its count.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Standing {
    /// The record is model-written and no item has been counted for it
    /// since its write (design 5, "Model-written records"). Plain code
    /// decides it.
    pub cap: bool,
    /// The standing set concludes `demoted` for the record: one step down.
    pub demoted: bool,
    /// The standing set concludes `disputed` for the record.
    pub disputed: bool,
}

/// A record's three grades: what the profile's grade event records as
/// `counted`, `capped` and `grade`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Graded {
    /// The counted grade, before the cap (reading 11). A stricter reading
    /// of question 5's sixth would have the standing set read this one.
    pub counted: Grade,
    /// The grade after the model-written cap, before any step or mark. The
    /// standing set's `thin(t)` reads this one (reading 6).
    pub capped: Grade,
    /// The final grade.
    pub grade: Grade,
}

/// The steps after the count, in order (reading 1), each one part
/// [`final_grade_without`] can leave out (foundation 2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum FinalStep {
    /// With [`Standing::cap`], at most Thin: Established and Durable become
    /// Thin; Thin and Collapsed stay.
    Cap,
    /// With [`Standing::demoted`], one step down from the grade after the
    /// cap.
    Demote,
    /// Otherwise, with [`Standing::disputed`], Disputed.
    Mark,
}

impl FinalStep {
    /// The three, in the order they apply.
    pub const ALL: [FinalStep; 3] = [FinalStep::Cap, FinalStep::Demote, FinalStep::Mark];

    /// The step's name, as the contract's Ablation table writes it.
    pub fn name(self) -> &'static str {
        match self {
            FinalStep::Cap => "cap",
            FinalStep::Demote => "demote",
            FinalStep::Mark => "mark",
        }
    }
}

/// The final grade of a record counted `counted`, under `s` (reading 1):
/// the cap, then one step down if the standing set concludes `demoted`,
/// otherwise Disputed if it concludes `disputed`.
///
/// Refuses what the count and the standing set never give, so that a step
/// or a mark the set did not decide cannot be applied (reading 10):
/// [`GradeError::NotCounted`] for a counted grade of Disputed,
/// [`GradeError::DemotedAndDisputed`] for both conclusions at once, and
/// [`GradeError::DisputedNotThin`] for `disputed` when the grade after the
/// cap is not Thin.
pub fn final_grade(counted: Grade, s: &Standing) -> Result<Graded, GradeError> {
    final_with(counted, s, None)
}

/// [`final_grade`] with one step left out: the removal seam.
pub fn final_grade_without(
    counted: Grade,
    s: &Standing,
    step: FinalStep,
) -> Result<Graded, GradeError> {
    final_with(counted, s, Some(step))
}

fn final_with(
    counted: Grade,
    s: &Standing,
    without: Option<FinalStep>,
) -> Result<Graded, GradeError> {
    let on = |step: FinalStep| without != Some(step);
    if counted == Grade::Disputed {
        return Err(GradeError::NotCounted);
    }
    if s.demoted && s.disputed {
        return Err(GradeError::DemotedAndDisputed);
    }
    let capped = if s.cap && on(FinalStep::Cap) {
        counted.min(Grade::Thin)
    } else {
        counted
    };
    if s.disputed && capped != Grade::Thin {
        return Err(GradeError::DisputedNotThin);
    }
    let grade = if s.demoted && on(FinalStep::Demote) {
        capped.step_down()
    } else if s.disputed && on(FinalStep::Mark) {
        Grade::Disputed
    } else {
        capped
    };
    Ok(Graded {
        counted,
        capped,
        grade,
    })
}
