//! Items, counts and levels (contract section 1; design 5, "Levels and
//! grades" and "What each factor counts").

/// A factor's band, 0 to 3, in that order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    /// Level 0: no item, exact value 0.
    L0,
    /// Level 1: 1 or 2 items, exact value 1/3.
    L1,
    /// Level 2: 3 to 5 items, exact value 2/3.
    L2,
    /// Level 3: 6 items or more, exact value 1.
    L3,
}

impl Level {
    /// The four levels, lowest first, so `ALL[n]` is level n.
    pub const ALL: [Level; 4] = [Level::L0, Level::L1, Level::L2, Level::L3];

    /// The band of a count: 0 gives level 0; 1 or 2 give 1; 3 to 5 give 2;
    /// 6 or more give 3 (design 5's table). Counts have no sign, so DSS's
    /// "0 or less" is 0. It takes 64 bits, since the constraint-and-adaptation count
    /// can pass 2^32 (reading 14).
    pub fn from_count(v: u64) -> Level {
        match v {
            0 => Level::L0,
            1..=2 => Level::L1,
            3..=5 => Level::L2,
            _ => Level::L3,
        }
    }

    /// The level as a number, 0 to 3: the numerator of its exact value,
    /// over 3.
    pub fn value(self) -> u8 {
        match self {
            Level::L0 => 0,
            Level::L1 => 1,
            Level::L2 => 2,
            Level::L3 => 3,
        }
    }

    /// The band's lowest count: 0, 1, 3 and 6 (design 5's table), so
    /// `from_count` of it is this level and no lower count has it.
    pub fn floor(self) -> u32 {
        match self {
            Level::L0 => 0,
            Level::L1 => 1,
            Level::L2 => 3,
            Level::L3 => 6,
        }
    }
}

/// A record's four counts of logged items, each 0 to 2^32 − 1 (section
/// 1.2). Plain code counts them from the items the rule engine's sets and
/// the record's own checks decide (section 1.1); this crate only bands
/// them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Counts {
    /// Checks passed (section 1.1's intact items).
    pub intact: u32,
    /// Links resolved. Not capped at 16 (reading 7).
    pub linked: u32,
    /// Constraint items: witnesses and quotes.
    pub constraint: u32,
    /// Adaptation items: the setting and the person's acts.
    pub adaptation: u32,
}

/// A record's three levels, in the order intact, linked, constraint-and-adaptation,
/// as everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Levels {
    /// The intact count's level.
    pub intact: Level,
    /// The linked count's level.
    pub linked: Level,
    /// The constraint-and-adaptation count's level.
    pub constraint_and_adaptation: Level,
}

impl Levels {
    /// The three levels as a triple, intact first.
    pub fn triple(&self) -> [Level; 3] {
        [self.intact, self.linked, self.constraint_and_adaptation]
    }

    /// The lowest of the three levels, which sets the counted grade.
    pub fn lowest(&self) -> Level {
        self.intact
            .min(self.linked)
            .min(self.constraint_and_adaptation)
    }
}

/// The constraint-and-adaptation count: constraint plus adaptation when both are at least 1,
/// and 0 when either half is empty (design 5). It can reach 2^33 − 2, so it
/// is held in 64 bits.
pub fn constraint_and_adaptation(c: &Counts) -> u64 {
    if c.constraint == 0 || c.adaptation == 0 {
        0
    } else {
        u64::from(c.constraint) + u64::from(c.adaptation)
    }
}

/// The three levels of a record's counts.
pub fn levels(c: &Counts) -> Levels {
    Levels {
        intact: Level::from_count(u64::from(c.intact)),
        linked: Level::from_count(u64::from(c.linked)),
        constraint_and_adaptation: Level::from_count(constraint_and_adaptation(c)),
    }
}

/// The count an item adds one to (section 1.1). Constraint and adaptation are the two
/// halves of the constraint-and-adaptation factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Factor {
    /// The intact count.
    Intact,
    /// The linked count.
    Linked,
    /// The constraint half of constraint-and-adaptation.
    Constraint,
    /// The adaptation half of constraint-and-adaptation.
    Adaptation,
}

impl Factor {
    /// The four, in the order [`Counts`] lists them.
    pub const ALL: [Factor; 4] = [
        Factor::Intact,
        Factor::Linked,
        Factor::Constraint,
        Factor::Adaptation,
    ];

    /// The factor's name, as section 1.1's table and the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            Factor::Intact => "intact",
            Factor::Linked => "linked",
            Factor::Constraint => "constraint",
            Factor::Adaptation => "adaptation",
        }
    }
}

/// A kind of logged item, one row of section 1.1's table (reading 18): the
/// names pneuma-state counts by and the T7 vectors use. Where the rule
/// engine decides an item, its name is the evidence or links set's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item {
    /// A valid evidence/0 object.
    Object,
    /// Bytes that match the content hash.
    Hash,
    /// A sealed blob that decrypts.
    Decrypts,
    /// The client's own labels: client, turn id, prompt origin, model and
    /// its source, actor.
    Provenance,
    /// A named capture path.
    CapturePath,
    /// Profile data that passes its schema.
    Schema,
    /// The turn before, in the session.
    PreviousTurn,
    /// The prompt the turn answers.
    Prompt,
    /// A turn id no record outside its siblings shares.
    TurnId,
    /// Each of the record's own verified citations.
    Citation,
    /// Each later citation of it, once per citing session.
    LaterCitation,
    /// Each confirmed link, once per pair.
    Link,
    /// A matching copy by another capture path, one per path.
    Witness,
    /// Each of its own verified citations that quotes a span.
    QuotedCitation,
    /// Each later reply's verified use that quotes it, once per citing
    /// session.
    QuoteConstraint,
    /// The project setting.
    Setting,
    /// The next prompt, unless the client marks it automated.
    NextPrompt,
    /// The person's copy, paste or import of it, once per record per day.
    Copy,
    /// The person's opening or attaching of it, once per record per day.
    Reuse,
    /// Each later citation that quotes a span, once per citing session.
    QuotedLaterCitation,
}

impl Item {
    /// The twenty kinds, in the order of section 1.1's table.
    pub const ALL: [Item; 20] = [
        Item::Object,
        Item::Hash,
        Item::Decrypts,
        Item::Provenance,
        Item::CapturePath,
        Item::Schema,
        Item::PreviousTurn,
        Item::Prompt,
        Item::TurnId,
        Item::Citation,
        Item::LaterCitation,
        Item::Link,
        Item::Witness,
        Item::QuotedCitation,
        Item::QuoteConstraint,
        Item::Setting,
        Item::NextPrompt,
        Item::Copy,
        Item::Reuse,
        Item::QuotedLaterCitation,
    ];

    /// The kind's name, as section 1.1's table and the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            Item::Object => "object",
            Item::Hash => "hash",
            Item::Decrypts => "decrypts",
            Item::Provenance => "provenance",
            Item::CapturePath => "capture-path",
            Item::Schema => "schema",
            Item::PreviousTurn => "previous-turn",
            Item::Prompt => "prompt",
            Item::TurnId => "turn-id",
            Item::Citation => "citation",
            Item::LaterCitation => "later-citation",
            Item::Link => "link",
            Item::Witness => "witness",
            Item::QuotedCitation => "quoted-citation",
            Item::QuoteConstraint => "quote-constraint",
            Item::Setting => "setting",
            Item::NextPrompt => "next-prompt",
            Item::Copy => "copy",
            Item::Reuse => "reuse",
            Item::QuotedLaterCitation => "quoted-later-citation",
        }
    }

    /// The kind with this name.
    pub fn from_name(name: &str) -> Option<Item> {
        Item::ALL.into_iter().find(|i| i.name() == name)
    }

    /// Whether only the person's later act gives an item of this kind
    /// (section 11.2): the next prompt, a copy and a reuse. The setting is
    /// not the person's act on the record, and a later citation is a later
    /// turn's.
    pub fn persons_act(self) -> bool {
        matches!(self, Item::NextPrompt | Item::Copy | Item::Reuse)
    }

    /// The count this kind of item adds one to.
    pub fn factor(self) -> Factor {
        match self {
            Item::Object
            | Item::Hash
            | Item::Decrypts
            | Item::Provenance
            | Item::CapturePath
            | Item::Schema => Factor::Intact,
            Item::PreviousTurn
            | Item::Prompt
            | Item::TurnId
            | Item::Citation
            | Item::LaterCitation
            | Item::Link => Factor::Linked,
            Item::Witness | Item::QuotedCitation | Item::QuoteConstraint => Factor::Constraint,
            Item::Setting
            | Item::NextPrompt
            | Item::Copy
            | Item::Reuse
            | Item::QuotedLaterCitation => Factor::Adaptation,
        }
    }
}

/// A record's intact checks and labels (section 1.1).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct IntactChecks {
    /// The record is a valid evidence/0 object.
    pub object: bool,
    /// Its bytes match its content hash.
    pub hash: bool,
    /// Its sealed blob decrypts.
    pub decrypts: bool,
    /// Its profile data passes its schema.
    pub schema: bool,
    /// The client's own provenance labels are all present.
    pub provenance: bool,
    /// Its capture path is named.
    pub capture_path: bool,
}

/// The intact count (reading 8): 0 when any of the four checks failed,
/// since a failed check sets intact to 0 and none of the four can be
/// missing; otherwise those four, plus the provenance and the capture path
/// when each is present. So it is 0, 4, 5 or 6, and intact's level is
/// never 1.
pub fn intact_count(c: &IntactChecks) -> u32 {
    if c.object && c.hash && c.decrypts && c.schema {
        4 + u32::from(c.provenance) + u32::from(c.capture_path)
    } else {
        0
    }
}
