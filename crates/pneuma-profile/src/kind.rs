//! The 25 kinds and what each kind's schema file declares about it
//! (contract section 2).

use crate::names::named;
use crate::schema::schema;

named! {
    /// A record kind: one `schema.ref`, one lane and one schema file each,
    /// `schemas/pneuma/<kind>@1.json` (foundation 3.3; contract section 2.1).
    pub enum Kind by name {
        /// The person's capture setting for a scope.
        Setting = "setting",
        /// A prompt, captured.
        Prompt = "prompt",
        /// A reply, captured by one path.
        Turn = "turn",
        /// The prompt that closed a turn.
        NextPrompt = "next-prompt",
        /// A match between captures by different paths.
        Witness = "witness",
        /// A quote matched, an id cited or a verify result.
        Check = "check",
        /// A use fact.
        Use = "use",
        /// The person's copy, reuse or attach.
        Act = "act",
        /// A claim of a record's place.
        PlaceClaim = "place-claim",
        /// The person's retraction of a record.
        Retraction = "retraction",
        /// A model's note.
        Note = "note",
        /// A model's decision.
        Decision = "decision",
        /// A model's supersession of a record.
        Supersession = "supersession",
        /// A model's contradiction of a record.
        Contradiction = "contradiction",
        /// A grade written, or one of its lineage events.
        Grade = "grade",
        /// A link proposed, confirmed or retired.
        Link = "link",
        /// Versions of a record folded into one.
        Fold = "fold",
        /// A taint source a session met.
        Taint = "taint",
        /// A rule-set record.
        Rules = "rules",
        /// An idle-pass run started, stopped or finished.
        IdleRun = "idle-run",
        /// An erasure's tombstone.
        Erasure = "erasure",
        /// A failed run, batch or invariant.
        Error = "error",
        /// A session's parent, as its client reported it (design 6,
        /// "Session lineage").
        Session = "session",
        /// An erasure re-applied from an anchor file's tombstone when a
        /// restored vault is opened.
        ErasureReapplied = "erasure-reapplied",
        /// Turns a client's ids show the app did not capture, with the
        /// likely cause (design 6, "Gaps are recorded").
        NotCaptured = "not-captured",
    }
}

named! {
    /// A `subject.type` and the form of its key (contract section 2.2).
    pub enum SubjectType by name {
        /// `self`: a random 128-bit key of the record's own, as 32 lowercase hex.
        SelfKey = "self",
        /// A session: pneuma's own random key, 32 lowercase hex.
        Session = "session",
        /// A scope: pneuma's own random key, 32 lowercase hex.
        Scope = "scope",
        /// An idle-pass run: its 32-hex run key.
        Run = "run",
        /// A record, by its id.
        Record = "record",
        /// Two record ids joined by `,`, the lower by bytes first.
        Pair = "pair",
        /// A rule-set id, `pneuma-rules-<name>/<n>`.
        Set = "set",
    }
}

named! {
    /// An `actor.kind` (contract section 2.3).
    pub enum ActorKind by name {
        /// A model acting for the person.
        Agent = "agent",
        /// The person.
        Human = "human",
        /// pneuma itself.
        Service = "service",
    }
}

named! {
    /// Where a kind's facts go (contract section 1.2).
    pub enum ContentForm by name {
        /// `content` is the sealed blob's hash; the fields are profile data.
        Blob = "blob",
        /// `content.inline` holds the facts.
        Inline = "inline",
        /// `content.inline` is a normalised rule set.
        RuleSet = "rule-set",
    }
}

named! {
    /// How a kind's `at` is set (contract section 2.1).
    pub enum AtForm by name {
        /// The writer's clock, truncated to the millisecond.
        Clock = "clock",
        /// The deterministic `at` of an event (section 6).
        Derived = "derived",
    }
}

named! {
    /// What a kind's `prev` may hold (contract section 2.1).
    pub enum PrevForm by name {
        /// `none`: `prev` is always empty.
        Empty = "none",
        /// `replaces`: the ids it replaces, within its subject and lane.
        Replaces = "replaces",
    }
}

impl Kind {
    /// `pneuma/<kind>@1`.
    pub fn schema_ref(self) -> &'static str {
        &schema(self).reference
    }

    /// The SHA-256 of the kind's schema file, `sha256:<64 hex>`.
    pub fn schema_hash(self) -> &'static str {
        &schema(self).hash
    }

    /// The bytes of `schemas/pneuma/<kind>@1.json`, as compiled in.
    pub fn schema_file(self) -> &'static [u8] {
        schema(self).bytes
    }

    /// The kind's lane, as CER's `lane_of` gives it: `assert:pneuma/<kind>`.
    pub fn lane(self) -> &'static str {
        &schema(self).lane
    }

    /// The subject types a record of this kind may have, ascending by name.
    pub fn subjects(self) -> &'static [SubjectType] {
        &schema(self).subjects
    }

    /// The actor kinds that may write a record of this kind, ascending by
    /// name.
    pub fn actors(self) -> &'static [ActorKind] {
        &schema(self).actors
    }

    /// Where the kind's facts go.
    pub fn content(self) -> ContentForm {
        schema(self).content
    }

    /// How the kind's `at` is set.
    pub fn at(self) -> AtForm {
        schema(self).at
    }

    /// What the kind's `prev` may hold.
    pub fn prev(self) -> PrevForm {
        schema(self).prev
    }
}
