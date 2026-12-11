//! The items the fold counts for a record (contract, section 4.2): each a
//! name, the factor it counts toward, and the rule that counts it once.

use pneuma_grade::Factor;

/// An item the fold counts, one row of the contract's Items table, in its
/// order: the linked items, then constraint, then adaptation. A view lists a record's
/// items in this order, then by the seq of the fact that gives each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Counted {
    /// The turn names a prompt logged before it.
    Prompt,
    /// The turn names a turn logged before it.
    PreviousTurn,
    /// The turn's turn id, while no turn of its client, session and turn
    /// names another prompt.
    TurnId,
    /// A use of the record as reply the evidence set admits.
    Citation,
    /// A later citation of the record, once per citing session.
    LaterCitation,
    /// A confirmed link, once per pair.
    Link,
    /// The display witness of a turn: its own copy.
    DisplayWitness,
    /// A witness the evidence set admits, once per capture path.
    Witness,
    /// An admitted citation by quote.
    QuotedCitation,
    /// A quote's constraint, once per citing session.
    QuoteConstraint,
    /// The scope's project setting, or a card's chat setting, with capture
    /// on.
    Setting,
    /// A next prompt whose origin is the person.
    NextPrompt,
    /// The person's copy, paste or import of the record, once per day.
    Copy,
    /// The person's opening of the record, on a day with no attach of it.
    Open,
    /// The person's attaching of the record, once per day.
    Attach,
    /// An admitted later citation by quote, once per citing session.
    QuotedLaterCitation,
}

impl Counted {
    /// The sixteen, in the order of the contract's table.
    pub const ALL: [Counted; 16] = [
        Counted::Prompt,
        Counted::PreviousTurn,
        Counted::TurnId,
        Counted::Citation,
        Counted::LaterCitation,
        Counted::Link,
        Counted::DisplayWitness,
        Counted::Witness,
        Counted::QuotedCitation,
        Counted::QuoteConstraint,
        Counted::Setting,
        Counted::NextPrompt,
        Counted::Copy,
        Counted::Open,
        Counted::Attach,
        Counted::QuotedLaterCitation,
    ];

    /// The six adaptation items, in order: the members of a standing batch's
    /// counts after intact, linked and constraint (decide contract, section 5.1).
    pub const ADAPTATION: [Counted; 6] = [
        Counted::Setting,
        Counted::NextPrompt,
        Counted::Copy,
        Counted::Open,
        Counted::Attach,
        Counted::QuotedLaterCitation,
    ];

    /// The item's name, as the contract's table and the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            Counted::Prompt => "prompt",
            Counted::PreviousTurn => "previous-turn",
            Counted::TurnId => "turn-id",
            Counted::Citation => "citation",
            Counted::LaterCitation => "later-citation",
            Counted::Link => "link",
            Counted::DisplayWitness => "display-witness",
            Counted::Witness => "witness",
            Counted::QuotedCitation => "quoted-citation",
            Counted::QuoteConstraint => "quote-constraint",
            Counted::Setting => "setting",
            Counted::NextPrompt => "next-prompt",
            Counted::Copy => "copy",
            Counted::Open => "open",
            Counted::Attach => "attach",
            Counted::QuotedLaterCitation => "quoted-later-citation",
        }
    }

    /// The item with this name.
    pub fn from_name(name: &str) -> Option<Counted> {
        Counted::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The count the item adds one to.
    pub fn factor(self) -> Factor {
        match self {
            Counted::Prompt
            | Counted::PreviousTurn
            | Counted::TurnId
            | Counted::Citation
            | Counted::LaterCitation
            | Counted::Link => Factor::Linked,
            Counted::DisplayWitness
            | Counted::Witness
            | Counted::QuotedCitation
            | Counted::QuoteConstraint => Factor::Constraint,
            Counted::Setting
            | Counted::NextPrompt
            | Counted::Copy
            | Counted::Open
            | Counted::Attach
            | Counted::QuotedLaterCitation => Factor::Adaptation,
        }
    }
}
