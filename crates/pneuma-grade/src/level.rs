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
    /// "0 or less" is 0. It takes 64 bits, since the truth-and-care count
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
    /// Truth items: witnesses and quotes.
    pub truth: u32,
    /// Care items: the setting and the person's acts.
    pub care: u32,
}

/// A record's three levels, in the order intact, linked, truth-and-care,
/// as everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Levels {
    /// The intact count's level.
    pub intact: Level,
    /// The linked count's level.
    pub linked: Level,
    /// The truth-and-care count's level.
    pub truth_and_care: Level,
}

impl Levels {
    /// The three levels as a triple, intact first.
    pub fn triple(&self) -> [Level; 3] {
        [self.intact, self.linked, self.truth_and_care]
    }

    /// The lowest of the three levels, which sets the counted grade.
    pub fn lowest(&self) -> Level {
        self.intact.min(self.linked).min(self.truth_and_care)
    }
}

/// The truth-and-care count: truth plus care when both are at least 1,
/// and 0 when either half is empty (design 5). It can reach 2^33 − 2, so it
/// is held in 64 bits.
pub fn truth_and_care(c: &Counts) -> u64 {
    if c.truth == 0 || c.care == 0 {
        0
    } else {
        u64::from(c.truth) + u64::from(c.care)
    }
}

/// The three levels of a record's counts.
pub fn levels(c: &Counts) -> Levels {
    Levels {
        intact: Level::from_count(u64::from(c.intact)),
        linked: Level::from_count(u64::from(c.linked)),
        truth_and_care: Level::from_count(truth_and_care(c)),
    }
}

/// The count an item adds one to (section 1.1). Truth and care are the two
/// halves of the truth-and-care factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Factor {
    /// The intact count.
    Intact,
    /// The linked count.
    Linked,
    /// The truth half of truth-and-care.
    Truth,
    /// The care half of truth-and-care.
    Care,
}

impl Factor {
    /// The four, in the order [`Counts`] lists them.
    pub const ALL: [Factor; 4] = [Factor::Intact, Factor::Linked, Factor::Truth, Factor::Care];

    /// The factor's name, as section 1.1's table and the vectors write it.
    pub fn name(self) -> &'static str {
        match self {
            Factor::Intact => "intact",
            Factor::Linked => "linked",
            Factor::Truth => "truth",
            Factor::Care => "care",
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
    QuoteTruth,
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
        Item::QuoteTruth,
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
            Item::QuoteTruth => "quote-truth",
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
            Item::Witness | Item::QuotedCitation | Item::QuoteTruth => Factor::Truth,
            Item::Setting
            | Item::NextPrompt
            | Item::Copy
            | Item::Reuse
            | Item::QuotedLaterCitation => Factor::Care,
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
