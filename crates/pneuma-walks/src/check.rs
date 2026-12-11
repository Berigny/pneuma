//! The walk checker: R1 to R11 as checks with fixed reasons (spec section
//! 3.3).

use std::collections::BTreeSet;
use std::fmt;

use pneuma_lattice::{route_outward, Category, Position, Step};
use serde::{Serialize, Serializer};

/// The categories open besides the core and the six modes, which are always
/// open.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Open(BTreeSet<Category>);

impl Open {
    /// Only the core and the modes.
    pub fn none() -> Open {
        Open::default()
    }

    pub fn new(categories: impl IntoIterator<Item = Category>) -> Open {
        Open(categories.into_iter().collect())
    }

    /// Reads addresses such as `b12` and `b12-s3`; `None` if any names no
    /// category.
    pub fn parse<S: AsRef<str>>(addresses: impl IntoIterator<Item = S>) -> Option<Open> {
        addresses
            .into_iter()
            .map(|a| Category::parse(a.as_ref()))
            .collect::<Option<BTreeSet<_>>>()
            .map(Open)
    }

    /// The core and the modes are open from install.
    pub fn always_open(category: Category) -> bool {
        category.is_lattice() && category.top_block() <= 6
    }

    pub fn is_open(&self, category: Category) -> bool {
        Open::always_open(category) || self.0.contains(&category)
    }
}

/// The half of a centre pass a stopped walk is missing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Half {
    Constraint,
    Adaptation,
}

/// A movement rule of design section 4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    R1,
    R2,
    R3,
    R4,
    R5,
    R6,
    R7,
    R8,
    R9,
    R10,
    R11,
}

impl Rule {
    pub fn as_str(self) -> &'static str {
        match self {
            Rule::R1 => "R1",
            Rule::R2 => "R2",
            Rule::R3 => "R3",
            Rule::R4 => "R4",
            Rule::R5 => "R5",
            Rule::R6 => "R6",
            Rule::R7 => "R7",
            Rule::R8 => "R8",
            Rule::R9 => "R9",
            Rule::R10 => "R10",
            Rule::R11 => "R11",
        }
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Rule {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// Why a step is refused. Each reason belongs to one rule, except
/// `not-node-0`, which is R10 at the start of a walk and R7 on a hop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Reason {
    Empty,
    NotInDictionary,
    Closed,
    NotNode0,
    SelfLoop,
    HopNotFromExit,
    NoRoute,
    InwardBeforeFullRound,
    RestNodeNotToConstraint,
    ConstraintUnearned,
    ConstraintNotToAdaptation,
    AdaptationUnearned,
    AdaptationNotToOddNode,
    StepNodeNotToNext,
    DownBeforeFullRound,
    NoSuchMove,
}

impl Reason {
    /// Every reason, in the order of `walks.json`'s `reasons`.
    pub const ALL: [Reason; 16] = [
        Reason::Empty,
        Reason::NotInDictionary,
        Reason::Closed,
        Reason::NotNode0,
        Reason::SelfLoop,
        Reason::HopNotFromExit,
        Reason::NoRoute,
        Reason::InwardBeforeFullRound,
        Reason::RestNodeNotToConstraint,
        Reason::ConstraintUnearned,
        Reason::ConstraintNotToAdaptation,
        Reason::AdaptationUnearned,
        Reason::AdaptationNotToOddNode,
        Reason::StepNodeNotToNext,
        Reason::DownBeforeFullRound,
        Reason::NoSuchMove,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Reason::Empty => "empty",
            Reason::NotInDictionary => "not-in-dictionary",
            Reason::Closed => "closed",
            Reason::NotNode0 => "not-node-0",
            Reason::SelfLoop => "self-loop",
            Reason::HopNotFromExit => "hop-not-from-exit",
            Reason::NoRoute => "no-route",
            Reason::InwardBeforeFullRound => "inward-before-full-round",
            Reason::RestNodeNotToConstraint => "rest-node-not-to-constraint",
            Reason::ConstraintUnearned => "constraint-unearned",
            Reason::ConstraintNotToAdaptation => "constraint-not-to-adaptation",
            Reason::AdaptationUnearned => "adaptation-unearned",
            Reason::AdaptationNotToOddNode => "adaptation-not-to-odd-node",
            Reason::StepNodeNotToNext => "step-node-not-to-next",
            Reason::DownBeforeFullRound => "down-before-full-round",
            Reason::NoSuchMove => "no-such-move",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl Serialize for Reason {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.as_str())
    }
}

/// What the checker says of a walk. Serialised, it is the `expect` shape of
/// `walks.json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "verdict", rename_all = "kebab-case")]
pub enum Verdict {
    /// Every step keeps the rules.
    Lawful,
    /// Lawful, and the walk ends just before a half the record has not
    /// earned: on a rest node with no constraint item, or on constraint with no adaptation
    /// item. The record is written but collapsed.
    LawfulStopped { missing: Half },
    /// Step `at` (from 0) is the first that breaks a rule; nothing after it
    /// is read.
    Refused {
        at: usize,
        rule: Rule,
        reason: Reason,
    },
}

impl Verdict {
    pub fn is_refused(self) -> bool {
        matches!(self, Verdict::Refused { .. })
    }
}

/// Each check the checker makes, in the order it makes them. A walk is
/// refused, or marked stopped, by the first check it fails.
///
/// [`check_walk_without`] leaves one out, so that a test can show that
/// every check decides some case in `walks.json` (spec T13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Check {
    /// R10: a walk has at least one step.
    Empty,
    /// R11: every step is a facet of a pneuma dictionary.
    NotInDictionary,
    /// R9: the first step is in an open category.
    StartClosed,
    /// R10: the first step is node 0.
    StartNotNode0,
    /// R11: no step repeats the one before it.
    SelfLoop,
    /// R7: a hop leaves node 3 or 7.
    HopNotFromExit,
    /// R9: a hop follows a route.
    NoRoute,
    /// R9: a hop lands in an open category.
    HopClosed,
    /// R7: a hop lands on node 0.
    HopNotNode0,
    /// R7, R8: an inward hop needs a full round.
    InwardBeforeFullRound,
    /// R1: a rest node moves only to constraint.
    RestNodeNotToConstraint,
    /// R2: constraint needs a constraint item.
    ConstraintUnearned,
    /// R1: constraint moves only to adaptation.
    ConstraintNotToAdaptation,
    /// R2: adaptation needs an adaptation item.
    AdaptationUnearned,
    /// R3: adaptation moves to an odd node of the path the pass started on.
    AdaptationNotToOddNode,
    /// R4: 1 goes to 2, 5 goes to 6.
    StepNodeNotToNext,
    /// R6: 3 to 0 needs a full round.
    Node3DownBeforeFullRound,
    /// R5, R6: node 3 moves only to 4, to 0 or out.
    Node3NoSuchMove,
    /// R6: 7 to 0 needs a full round.
    Node7DownBeforeFullRound,
    /// R6: node 7 moves only to 0 or out.
    Node7NoSuchMove,
    /// R2: a walk ending on a rest node with no constraint item is stopped.
    StoppedNoConstraint,
    /// R2: a walk ending on constraint with no adaptation item is stopped.
    StoppedNoAdaptation,
}

impl Check {
    pub const ALL: [Check; 22] = [
        Check::Empty,
        Check::NotInDictionary,
        Check::StartClosed,
        Check::StartNotNode0,
        Check::SelfLoop,
        Check::HopNotFromExit,
        Check::NoRoute,
        Check::HopClosed,
        Check::HopNotNode0,
        Check::InwardBeforeFullRound,
        Check::RestNodeNotToConstraint,
        Check::ConstraintUnearned,
        Check::ConstraintNotToAdaptation,
        Check::AdaptationUnearned,
        Check::AdaptationNotToOddNode,
        Check::StepNodeNotToNext,
        Check::Node3DownBeforeFullRound,
        Check::Node3NoSuchMove,
        Check::Node7DownBeforeFullRound,
        Check::Node7NoSuchMove,
        Check::StoppedNoConstraint,
        Check::StoppedNoAdaptation,
    ];
}

/// R1 to R11 over a walk of step strings, such as `["b0.p2", "b0.p0"]`. A
/// string that names no step of a pneuma dictionary is refused at its index
/// with `not-in-dictionary`, unless an earlier step was refused first.
///
/// `constraint` and `adaptation` say whether the record has at least one constraint item and
/// at least one adaptation item; one of each earns every centre pass.
pub fn check_walk<S: AsRef<str>>(
    steps: &[S],
    open: &Open,
    constraint: bool,
    adaptation: bool,
) -> Verdict {
    run(
        steps.iter().map(|s| Step::parse(s.as_ref())),
        open,
        constraint,
        adaptation,
        None,
    )
}

/// R1 to R11 over a walk inside the lattice written as primes. Each prime
/// is its lattice step; a number that is not a lattice prime is refused at
/// its index with `not-in-dictionary`, unless an earlier step was refused
/// first. The verdict is the same as for the walk written as steps.
pub fn check_prime_walk(
    primes: &[u64],
    open: &Open,
    constraint: bool,
    adaptation: bool,
) -> Verdict {
    run(
        primes.iter().map(|&p| Step::from_lattice_prime(p)),
        open,
        constraint,
        adaptation,
        None,
    )
}

/// R1 to R11 over a walk of parsed steps.
pub fn check_steps(steps: &[Step], open: &Open, constraint: bool, adaptation: bool) -> Verdict {
    run(
        steps.iter().copied().map(Some),
        open,
        constraint,
        adaptation,
        None,
    )
}

/// [`check_walk`] with one check left out, as if every step passed it. Only
/// for showing that each check decides something (spec T13); never use it to
/// judge a walk.
pub fn check_walk_without<S: AsRef<str>>(
    steps: &[S],
    open: &Open,
    constraint: bool,
    adaptation: bool,
    without: Check,
) -> Verdict {
    run(
        steps.iter().map(|s| Step::parse(s.as_ref())),
        open,
        constraint,
        adaptation,
        Some(without),
    )
}

/// Where the walk stands.
struct State {
    category: Category,
    position: Position,
    /// Nodes visited since the walk last entered `category`, one bit each.
    visited: u8,
    /// Inside a centre, the rest node the pass started from.
    pass_from: Option<Position>,
}

const FULL_ROUND: u8 = 0xff;

impl State {
    fn enter(step: Step) -> State {
        let mut state = State {
            category: step.category,
            position: step.position,
            visited: 0,
            pass_from: None,
        };
        state.visit(step.position);
        state
    }

    fn visit(&mut self, position: Position) {
        if let Some(k) = position.node_number() {
            self.visited |= 1 << k;
        }
    }

    fn full_round(&self) -> bool {
        self.visited == FULL_ROUND
    }
}

fn run<I>(
    steps: I,
    open: &Open,
    constraint: bool,
    adaptation: bool,
    without: Option<Check>,
) -> Verdict
where
    I: IntoIterator<Item = Option<Step>>,
{
    let on = |check: Check| without != Some(check);
    let refused = |at, rule, reason| Verdict::Refused { at, rule, reason };
    let node = Position::node;
    let mut state: Option<State> = None;
    let mut empty = true;

    for (at, step) in steps.into_iter().enumerate() {
        empty = false;
        let Some(step) = step else {
            if on(Check::NotInDictionary) {
                return refused(at, Rule::R11, Reason::NotInDictionary);
            }
            continue;
        };
        let Some(s) = state.as_mut() else {
            // The first step (R9, R10).
            if on(Check::StartClosed) && !open.is_open(step.category) {
                return refused(at, Rule::R9, Reason::Closed);
            }
            if on(Check::StartNotNode0) && step.position != node(0) {
                return refused(at, Rule::R10, Reason::NotNode0);
            }
            state = Some(State::enter(step));
            continue;
        };
        if on(Check::SelfLoop) && step == s.category.step(s.position) {
            return refused(at, Rule::R11, Reason::SelfLoop);
        }

        if step.category != s.category {
            // A hop (R7, R9, R10).
            if on(Check::HopNotFromExit) && !s.position.is_exit() {
                return refused(at, Rule::R7, Reason::HopNotFromExit);
            }
            let inward = if route_outward(s.category, step.category) {
                false
            } else if route_outward(step.category, s.category) {
                true
            } else if on(Check::NoRoute) {
                return refused(at, Rule::R9, Reason::NoRoute);
            } else {
                false
            };
            if on(Check::HopClosed) && !open.is_open(step.category) {
                return refused(at, Rule::R9, Reason::Closed);
            }
            if on(Check::HopNotNode0) && step.position != node(0) {
                return refused(at, Rule::R7, Reason::NotNode0);
            }
            if on(Check::InwardBeforeFullRound) && inward && !s.full_round() {
                return refused(at, Rule::R7, Reason::InwardBeforeFullRound);
            }
            // Entering starts a new round (R10).
            *s = State::enter(step);
            continue;
        }

        // A move inside the category. The rule's move is checked before the
        // earned half.
        let p = step.position;
        let from = s.position;
        if from.is_rest() {
            if on(Check::RestNodeNotToConstraint) && p != Position::CONSTRAINT {
                return refused(at, Rule::R1, Reason::RestNodeNotToConstraint);
            }
            if on(Check::ConstraintUnearned) && !constraint {
                return refused(at, Rule::R2, Reason::ConstraintUnearned);
            }
            s.pass_from = Some(from);
        } else if from == Position::CONSTRAINT {
            if on(Check::ConstraintNotToAdaptation) && p != Position::ADAPTATION {
                return refused(at, Rule::R1, Reason::ConstraintNotToAdaptation);
            }
            if on(Check::AdaptationUnearned) && !adaptation {
                return refused(at, Rule::R2, Reason::AdaptationUnearned);
            }
        } else if from == Position::ADAPTATION {
            let write_path = matches!(s.pass_from, Some(q) if q == node(0) || q == node(2));
            let allowed = if write_path {
                [node(1), node(3)]
            } else {
                [node(5), node(7)]
            };
            if on(Check::AdaptationNotToOddNode) && !allowed.contains(&p) {
                return refused(at, Rule::R3, Reason::AdaptationNotToOddNode);
            }
        } else if from.is_step() {
            let next = Position::new(from.index() + 1);
            if on(Check::StepNodeNotToNext) && Some(p) != next {
                return refused(at, Rule::R4, Reason::StepNodeNotToNext);
            }
        } else if from == node(3) {
            if p == node(0) {
                if on(Check::Node3DownBeforeFullRound) && !s.full_round() {
                    return refused(at, Rule::R6, Reason::DownBeforeFullRound);
                }
            } else if on(Check::Node3NoSuchMove) && p != node(4) {
                return refused(at, Rule::R6, Reason::NoSuchMove);
            }
        } else if from == node(7) {
            if p == node(0) {
                if on(Check::Node7DownBeforeFullRound) && !s.full_round() {
                    return refused(at, Rule::R6, Reason::DownBeforeFullRound);
                }
            } else if on(Check::Node7NoSuchMove) {
                return refused(at, Rule::R6, Reason::NoSuchMove);
            }
        }
        // A 3 to 0 or 7 to 0 move keeps the nodes already visited (R10).
        s.position = p;
        s.visit(p);
    }

    if empty && on(Check::Empty) {
        return refused(0, Rule::R10, Reason::Empty);
    }
    let Some(s) = state else {
        return Verdict::Lawful;
    };
    if on(Check::StoppedNoConstraint) && s.position.is_rest() && !constraint {
        return Verdict::LawfulStopped {
            missing: Half::Constraint,
        };
    }
    if on(Check::StoppedNoAdaptation) && s.position == Position::CONSTRAINT && !adaptation {
        return Verdict::LawfulStopped {
            missing: Half::Adaptation,
        };
    }
    Verdict::Lawful
}
