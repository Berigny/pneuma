//! A report as canonical JSON (contract section 3.2): every count and seq
//! a decimal string, ids, codes and field names only.

use pneuma_evidence::canon;
use pneuma_evidence::json::Value;

use crate::finding::{Found, Report};

/// The report format's id.
pub const REPORT_FORMAT: &str = "pneuma-verify-report/0";

impl Report {
    /// The report as canonical JSON: `{v, passed, as_of, findings, erased,
    /// unsigned_tail, records, events, codes, grades, deferred}`.
    pub fn to_json(&self) -> String {
        let s = |t: &str| Value::String(t.to_string());
        let n = |x: u64| Value::String(x.to_string());
        let found = |f: &Found| {
            let mut m = vec![("finding".to_string(), s(f.finding.code()))];
            if let Some(seq) = f.seq {
                m.push(("seq".into(), n(seq.0)));
            }
            if let Some(record) = &f.record {
                m.push(("record".into(), s(record)));
            }
            m.push(("factor".into(), s(&f.factor)));
            Value::Object(m)
        };
        let grades = self
            .grades
            .iter()
            .map(|(id, grade)| {
                Value::Object(vec![
                    ("record".into(), s(id.as_str())),
                    ("grade".into(), s(grade)),
                ])
            })
            .collect();
        let deferred = self
            .deferred
            .iter()
            .map(|w| {
                Value::Object(vec![
                    ("finding".into(), s(w.finding.code())),
                    ("seq".into(), n(w.seq.0)),
                    ("record".into(), s(&w.subject)),
                    ("factor".into(), s(&w.field)),
                ])
            })
            .collect();
        let value = Value::Object(vec![
            ("v".into(), s(REPORT_FORMAT)),
            ("passed".into(), Value::Bool(self.passed())),
            ("as_of".into(), n(self.as_of.0)),
            (
                "findings".into(),
                Value::Array(self.findings.iter().map(found).collect()),
            ),
            (
                "erased".into(),
                Value::Array(self.erased.iter().map(|r| s(r.as_str())).collect()),
            ),
            ("unsigned_tail".into(), n(self.unsigned_tail)),
            ("records".into(), n(self.records)),
            ("events".into(), n(self.events)),
            ("codes".into(), n(self.codes)),
            ("grades".into(), Value::Array(grades)),
            ("deferred".into(), Value::Array(deferred)),
        ]);
        canon::canonicalize(&value)
    }
}
