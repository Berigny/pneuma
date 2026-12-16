//! The shipped sets, compiled in with their hashes and refused when their
//! text gives another (foundation 3.3, `shipped()`), the decay windows,
//! the place set's type list, and the rule-set records (design 9).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use pneuma_evidence::json::{self, Value};
use pneuma_grade::Windows;
use pneuma_place::{default_place, DefaultPlace, Open, Part, TypeList};
use pneuma_profile::{
    deterministic_at, period_of, Actor, Content, Data, Kind, Record, Seq, Subject, SubjectType,
    Timestamp, ENGINE, PERIOD_SECS,
};
use pneuma_rules::{compile, normalise, parse_toml, Compiled, Param};

use crate::decision::Decision;
use crate::error::{DecideError, Refused};
use crate::evidence::{admit, tool_kinds, Admissions, EvidenceFacts};
use crate::links::{links, LinkChange, LinkFacts};
use crate::place::{place_in_force, PlaceFacts, Places};
use crate::recall::{abstain, eligibility, Abstain, Eligibility, RecallFacts};
use crate::standing::{standing, StandingFacts, Standings};

/// Each shipped set: its name, as `rules/` names its file, its id and its
/// hash, in the order foundation 3.3 lists them. `pneuma-scan rules`
/// checks every file under `rules/` against this table.
pub const SHIPPED: [(&str, &str, &str); 6] = [
    (
        "place",
        "pneuma-rules-place/0",
        "sha256:b107b6eb3bf06cbc427674033f9a68e689cc80e795fb24c40ca9f40f2e6a4aaa",
    ),
    (
        "evidence",
        "pneuma-rules-evidence/0",
        "sha256:51dc6e74f129b195088afdeeda8315c058b78b7b677586b1c252e19fd33f765f",
    ),
    (
        "standing",
        "pneuma-rules-standing/0",
        "sha256:29d9c42b28546c3e1661afb5aabcaa53b2c991485b3cc08219fdf1f8295c5f66",
    ),
    (
        "recall",
        "pneuma-rules-recall/0",
        "sha256:f178266627907ad079b0f22f1700b209e1e7b785ae10d7e351aedcf6a7527dde",
    ),
    (
        "links",
        "pneuma-rules-links/0",
        "sha256:f1c40ef9689221c2ab603a52316c4b69f7ed8404683719d6f380de6ed13717cf",
    ),
    (
        "decay",
        "pneuma-rules-decay/0",
        "sha256:4921dd5f85f175c33f0d04f81edf7c9b1f92a0d861de7ccdcc01d3f38de6a958",
    ),
];

/// The text of each shipped set, compiled in, in [`SHIPPED`]'s order.
pub const TEXTS: [&str; 6] = [
    include_str!("../../../rules/place.toml"),
    include_str!("../../../rules/evidence.toml"),
    include_str!("../../../rules/standing.toml"),
    include_str!("../../../rules/recall.toml"),
    include_str!("../../../rules/links.toml"),
    include_str!("../../../rules/decay.toml"),
];

/// The windows the recall builder reads, by their names in the decay set.
const WINDOWS: [&str; 4] = ["thin_rolloff", "disputed_expiry", "fade_every", "fade_out"];

/// The decay set: parameters only (section 8.1). Age events are plain code
/// outside rule runs, keyed by its hash.
pub struct DecayParams {
    /// The windows, as `pneuma-grade` reads them.
    pub windows: Windows,
    /// The period's length in seconds, the profile's 345,600.
    pub period_secs: i64,
    set: Compiled,
}

impl DecayParams {
    /// Reads the windows and the period from a decay set: each an integer
    /// parameter, the windows of 0 to 2^32 - 1, the period the profile's.
    pub fn read(set: Compiled) -> Result<DecayParams, DecideError> {
        let int = |name: &'static str| match set.rule_set().params().get(name) {
            Some(Param::Integer(n)) => Ok(*n),
            _ => Err(DecideError::BadParam {
                set: set.id().to_string(),
                param: name,
            }),
        };
        let mut w = [0u32; 4];
        for (slot, name) in w.iter_mut().zip(WINDOWS) {
            *slot = u32::try_from(int(name)?).map_err(|_| DecideError::BadParam {
                set: set.id().to_string(),
                param: name,
            })?;
        }
        let period_secs = int("period_secs")?;
        if period_secs != PERIOD_SECS {
            return Err(DecideError::BadParam {
                set: set.id().to_string(),
                param: "period_secs",
            });
        }
        let [thin_rolloff, disputed_expiry, fade_every, fade_out] = w;
        Ok(DecayParams {
            windows: Windows {
                thin_rolloff,
                disputed_expiry,
                fade_every,
                fade_out,
            },
            period_secs,
            set,
        })
    }

    /// The set itself.
    pub fn set(&self) -> &Compiled {
        &self.set
    }
}

/// The five first-slice sets and the decay windows, compiled and checked
/// against their hashes.
pub struct Shipped {
    /// `pneuma-rules-place/0`.
    pub place: Compiled,
    /// `pneuma-rules-evidence/0`.
    pub evidence: Compiled,
    /// `pneuma-rules-standing/0`.
    pub standing: Compiled,
    /// `pneuma-rules-recall/0`.
    pub recall: Compiled,
    /// `pneuma-rules-links/0`.
    pub links: Compiled,
    /// `pneuma-rules-decay/0`.
    pub decay: DecayParams,
    tools: BTreeSet<String>,
    types: TypeList,
}

/// The shipped sets, loaded once from the texts compiled in. A text whose
/// id or hash is not the one compiled beside it refuses to load, so a
/// changed rule file is a new version of its set, never a silent change.
pub fn shipped() -> Result<&'static Shipped, DecideError> {
    static SETS: OnceLock<Result<Shipped, DecideError>> = OnceLock::new();
    SETS.get_or_init(|| load(TEXTS))
        .as_ref()
        .map_err(Clone::clone)
}

/// One set's text, loaded, checked and compiled, refused unless its id and
/// hash are the ones [`SHIPPED`] gives it.
fn compiled(i: usize, text: &str) -> Result<Compiled, DecideError> {
    let (set, id, hash) = SHIPPED[i];
    let rs = parse_toml(text).map_err(|e| DecideError::NotLoaded {
        set,
        codes: e.codes().iter().map(|c| c.code()).collect(),
    })?;
    if rs.id() != id {
        return Err(DecideError::OtherId {
            set,
            got: rs.id().to_string(),
        });
    }
    let got = pneuma_rules::hash(&rs);
    if got != hash {
        return Err(DecideError::OtherHash { set, got });
    }
    compile(rs).map_err(|findings| DecideError::NotChecked {
        set,
        findings: findings.iter().map(ToString::to_string).collect(),
    })
}

/// The shipped sets from these texts, in [`SHIPPED`]'s order: the seam
/// [`shipped`] calls with the texts compiled in, which a test calls with a
/// changed one.
pub fn load(texts: [&str; 6]) -> Result<Shipped, DecideError> {
    let [place, evidence, standing, recall, links, decay] = texts;
    let place = compiled(0, place)?;
    let evidence = compiled(1, evidence)?;
    let standing = compiled(2, standing)?;
    let recall = compiled(3, recall)?;
    let links = compiled(4, links)?;
    let decay = DecayParams::read(compiled(5, decay)?)?;
    let tools = tool_kinds(evidence.rule_set())?;
    crate::evidence::taint_sources(evidence.rule_set())?;
    crate::evidence::day_secs(evidence.rule_set())?;
    let types = type_list(&place)?;
    Ok(Shipped {
        place,
        evidence,
        standing,
        recall,
        links,
        decay,
        tools,
        types,
    })
}

/// The place set's type list: its enum-list parameters `<mode>_parts`
/// (reason contract, reading 41).
fn type_list(place: &Compiled) -> Result<TypeList, DecideError> {
    let mut lists = BTreeMap::new();
    for (name, value) in place.rule_set().params() {
        if let (Some(mode), Param::EnumList { values, .. }) = (TypeList::list_mode(name), value) {
            lists.insert(mode, values.iter().cloned().collect::<Vec<_>>());
        }
    }
    TypeList::new(&lists).map_err(|_| DecideError::BadParam {
        set: place.id().to_string(),
        param: "type list",
    })
}

/// The rule-set record of a set (design 9; profile contract, section 3.4):
/// subject the set's id, written by the service, its content the set's
/// normalised value, whose digest is its hash, with the seq the writer
/// read and that seq's `received_at` for its period and its deterministic
/// `at`.
pub fn rule_set_record(set: &Compiled, read: Seq, received: Timestamp) -> Record {
    let normal = normalise(set.rule_set()).canonical();
    // The engine's canonical text is JSON CER reads, so the value is never
    // missing; an empty object would carry another hash, which the profile
    // check refuses.
    let value = json::parse(&normal).unwrap_or(Value::Object(Vec::new()));
    Record {
        kind: Kind::Rules,
        subject: Subject {
            kind: SubjectType::Set,
            key: set.id().to_string(),
        },
        actor: Actor::Service,
        at: deterministic_at(received, &[]),
        prev: Vec::new(),
        content: Content::RuleSet(value),
        data: Data::map([
            ("read", Data::decimal(read.0)),
            ("period", Data::text(period_of(received).0.to_string())),
            ("set", Data::text(set.id())),
            ("hash", Data::text(set.hash())),
            ("engine", Data::text(ENGINE)),
        ]),
    }
}

impl Shipped {
    /// The six sets in [`SHIPPED`]'s order.
    pub fn sets(&self) -> [&Compiled; 6] {
        [
            &self.place,
            &self.evidence,
            &self.standing,
            &self.recall,
            &self.links,
            self.decay.set(),
        ]
    }

    /// The rule-set record of each shipped set, in [`SHIPPED`]'s order:
    /// what the vault writes at init, and at each open for any set whose
    /// hash the log does not yet hold.
    pub fn records(&self, read: Seq, received: Timestamp) -> Vec<Record> {
        self.sets()
            .into_iter()
            .map(|s| rule_set_record(s, read, received))
            .collect()
    }

    /// The evidence set's tool kinds, its enum `tool`.
    pub fn tool_kinds(&self) -> &BTreeSet<String> {
        &self.tools
    }

    /// The default place a capture stores for a record of these parts,
    /// under the open set then in force, by the place set's type list
    /// (section 2.4; place contract, section 2). The first slice opens no
    /// pair, trio or kind, so it passes [`Open::none`].
    pub fn stored_default(&self, parts: &[Part], open: &Open) -> DefaultPlace {
        default_place(parts, open, &self.types)
    }

    /// Reads a place batch.
    pub fn place_facts(&self, batch: &Value) -> Result<PlaceFacts, Refused> {
        PlaceFacts::read(batch)
    }

    /// Reads an evidence batch.
    pub fn evidence_facts(&self, batch: &Value) -> Result<EvidenceFacts, Refused> {
        EvidenceFacts::read(batch, &self.tools)
    }

    /// Reads a standing batch.
    pub fn standing_facts(&self, batch: &Value) -> Result<StandingFacts, Refused> {
        StandingFacts::read(batch, &self.tools)
    }

    /// Reads a recall batch under the decay windows.
    pub fn recall_facts(&self, batch: &Value) -> Result<RecallFacts, Refused> {
        RecallFacts::read(batch, &self.decay.windows)
    }

    /// Reads a links batch.
    pub fn link_facts(&self, batch: &Value) -> Result<LinkFacts, Refused> {
        LinkFacts::read(batch, &self.tools)
    }

    /// The place in force for each record of the batch, and each claim's
    /// state.
    pub fn place_in_force(
        &self,
        f: &PlaceFacts,
        period: pneuma_profile::Period,
    ) -> Result<Decision<Places>, DecideError> {
        place_in_force(&self.place, f, period)
    }

    /// Each use's and copy's outcome, and the items each record gains.
    pub fn admit(
        &self,
        f: &EvidenceFacts,
        period: pneuma_profile::Period,
    ) -> Result<Decision<Admissions>, DecideError> {
        admit(&self.evidence, f, period)
    }

    /// Each supersession's and contradiction's state, and each record's
    /// standing.
    pub fn standing(
        &self,
        f: &StandingFacts,
        period: pneuma_profile::Period,
    ) -> Result<Decision<Standings>, DecideError> {
        standing(&self.standing, f, period)
    }

    /// Each recall record's result.
    pub fn eligibility(&self, f: &RecallFacts) -> Result<Decision<Vec<Eligibility>>, DecideError> {
        eligibility(&self.recall, f)
    }

    /// The query's abstain reason.
    pub fn abstain(&self, f: &RecallFacts) -> Result<Decision<Abstain>, DecideError> {
        abstain(&self.recall, f)
    }

    /// Each proposed pair's state.
    pub fn links(
        &self,
        f: &LinkFacts,
        period: pneuma_profile::Period,
    ) -> Result<Decision<Vec<LinkChange>>, DecideError> {
        links(&self.links, f, period)
    }
}
