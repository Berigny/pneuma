//! The run stamp every event a run writes carries as its profile data
//! (contract section 3.4; design 9, "How a decision is recorded and
//! replayed").

use crate::clock::{Period, Seq};
use crate::data::Data;
use crate::forms::parse_decimal;
use crate::ENGINE;

/// A rule set in force: its id and its hash.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuleSetRef {
    /// `pneuma-rules-<name>/<n>`.
    pub set: String,
    /// `sha256:<64 hex>`.
    pub hash: String,
}

/// A conclusion a run held: the set that gave it, the atom (its predicate,
/// then its arguments), the ids of the rules that gave it and of the
/// overturn conditions that applied.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Conclusion {
    /// The rule set's id.
    pub set: String,
    /// The held atom.
    pub atom: Vec<String>,
    /// The rules that gave it, ascending.
    pub rules: Vec<String>,
    /// The overturn conditions that applied, ascending.
    pub overturns: Vec<String>,
}

/// What a run read and concluded, so the event it writes can be
/// reproduced from the log seq, the rule versions and the model version.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RunStamp {
    /// The seq the run read the log at.
    pub read: Seq,
    /// The period of that seq's `received_at`; a stamp holds one from 0.
    pub period: Period,
    /// The rule sets in force.
    pub rules: Vec<RuleSetRef>,
    /// Whether a rule set ran, through `pneuma-reason/0`.
    pub engine: bool,
    /// The conclusions held.
    pub conclusions: Vec<Conclusion>,
    /// The similarity model's id, `<name>/<n>`, when the run read an
    /// inferred fact.
    pub model: Option<String>,
}

impl RunStamp {
    /// The stamp as profile data, every set in the profile's order. A
    /// negative period is written with its sign, which the profile check
    /// refuses.
    pub fn to_data(&self) -> Data {
        fn strings(items: &[String]) -> impl Iterator<Item = Data> + '_ {
            items.iter().map(Data::text)
        }
        let rules = self
            .rules
            .iter()
            .map(|r| Data::map([("set", Data::text(&r.set)), ("hash", Data::text(&r.hash))]));
        let conclusions = self.conclusions.iter().map(|c| {
            Data::map([
                ("set", Data::text(&c.set)),
                ("atom", Data::List(strings(&c.atom).collect())),
                ("rules", Data::set(strings(&c.rules))),
                ("overturns", Data::set(strings(&c.overturns))),
            ])
        });
        Data::map([
            ("read", Data::decimal(self.read.0)),
            ("period", Data::text(self.period.0.to_string())),
            ("rules", Data::set(rules)),
            (
                "engine",
                Data::List(
                    self.engine
                        .then(|| Data::text(ENGINE))
                        .into_iter()
                        .collect(),
                ),
            ),
            ("conclusions", Data::set(conclusions)),
            (
                "model",
                Data::List(self.model.iter().map(Data::text).collect()),
            ),
        ])
    }

    /// The stamp profile data holds, if it holds one in the stamp's form,
    /// with its lists in the order the data gives them.
    pub fn from_data(data: &Data) -> Option<RunStamp> {
        let decimal = |field: &str| data.get(field)?.as_text().and_then(parse_decimal);
        let list = |d: &Data| d.as_list().map(<[Data]>::to_vec);
        let field = |d: &Data, name: &str| d.get(name)?.as_text().map(str::to_string);
        let strings = |d: &Data, name: &str| -> Option<Vec<String>> {
            d.get(name)?
                .as_list()?
                .iter()
                .map(|s| s.as_text().map(str::to_string))
                .collect()
        };
        let engine = match list(data.get("engine")?)?.as_slice() {
            [] => false,
            [Data::Text(e)] if e == ENGINE => true,
            _ => return None,
        };
        let model = match list(data.get("model")?)?.as_slice() {
            [] => None,
            [Data::Text(m)] => Some(m.clone()),
            _ => return None,
        };
        Some(RunStamp {
            read: Seq(decimal("read")?),
            period: Period(i64::try_from(decimal("period")?).ok()?),
            rules: list(data.get("rules")?)?
                .iter()
                .map(|r| {
                    Some(RuleSetRef {
                        set: field(r, "set")?,
                        hash: field(r, "hash")?,
                    })
                })
                .collect::<Option<_>>()?,
            engine,
            conclusions: list(data.get("conclusions")?)?
                .iter()
                .map(|c| {
                    Some(Conclusion {
                        set: field(c, "set")?,
                        atom: strings(c, "atom")?,
                        rules: strings(c, "rules")?,
                        overturns: strings(c, "overturns")?,
                    })
                })
                .collect::<Option<_>>()?,
            model,
        })
    }
}
