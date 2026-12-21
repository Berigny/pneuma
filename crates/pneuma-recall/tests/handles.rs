//! The exact index holds each record id once and names records in its
//! postings by handle (E48-T01). Handles follow the order records were
//! applied, so these tests give records ids out of that order and check
//! the index against a model of the earlier layout: every lookup, and
//! every posting row of the canonical bytes, in id order.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};

use pneuma_match::Form;
use pneuma_profile::{
    Actor, Content, Data, FactLog, Kind, LogItem, Record, RecordId, Seq, Subject, SubjectType,
};
use pneuma_recall::{terms, ExactIndex, MemTexts, Scope};
use pneuma_vault::Key;
use proptest::prelude::*;

const WORDS: [&str; 6] = ["alpha", "bravo", "charlie", "delta", "echo", "golf"];
const SCOPES: [&str; 2] = ["1", "2"];

fn rid(n: usize) -> RecordId {
    RecordId::parse(&format!("sha256:{n:064x}")).unwrap()
}

fn scope(s: &str) -> Scope {
    Scope {
        client: "claude-code".into(),
        scope: s.repeat(32),
    }
}

/// Log items with no profile check: the index reads only kind, content
/// and data.
struct Items(Vec<LogItem>);

impl FactLog for Items {
    fn upto(&self, seq: Seq) -> &[LogItem] {
        let n = self.0.iter().take_while(|i| i.seq <= seq).count();
        &self.0[..n]
    }

    fn by_id(&self, id: &RecordId) -> Option<&LogItem> {
        self.0.iter().find(|i| &i.id == id)
    }
}

fn item(seq: usize, id: RecordId, kind: Kind, key: String, scope: &str) -> LogItem {
    LogItem {
        seq: Seq(u64::try_from(seq).unwrap()),
        received_at: pneuma_evidence::time::parse("2026-12-22T10:00:00Z").unwrap(),
        id,
        record: Record {
            kind,
            subject: Subject {
                kind: SubjectType::SelfKey,
                key,
            },
            actor: Actor::Service,
            at: "2026-12-22T10:00:00.000Z".into(),
            prev: Vec::new(),
            content: Content::Blob {
                hash: format!("sha256:{}", "0".repeat(64)),
            },
            data: Data::map([
                ("client", Data::text("claude-code")),
                ("scope", Data::text(scope.repeat(32))),
                ("path", Data::text("hook-stop")),
            ]),
        },
    }
}

/// One step of a scripted log: a turn with its words, its id number and
/// its scope, or the erasure of an earlier step's turn.
#[derive(Clone, Debug)]
enum Step {
    Turn {
        id: usize,
        words: Vec<usize>,
        scope: usize,
    },
    Erase(usize),
}

/// The log, its texts, and the model of the earlier layout: each scope's
/// words with the set of records holding each.
type Model = BTreeMap<Scope, BTreeMap<&'static str, BTreeSet<RecordId>>>;

fn script(steps: &[Step]) -> (Items, MemTexts, Model) {
    let mut log = Items(Vec::new());
    let mut texts = MemTexts::new();
    let mut model = Model::new();
    let mut turns: Vec<(RecordId, Scope)> = Vec::new();
    for step in steps {
        let seq = log.0.len() + 1;
        match step {
            Step::Turn {
                id,
                words,
                scope: s,
            } => {
                let id = rid(*id);
                if turns.iter().any(|(t, _)| t == &id) {
                    continue;
                }
                let s = SCOPES[s % SCOPES.len()];
                let text: Vec<&str> = words.iter().map(|w| WORDS[w % WORDS.len()]).collect();
                texts.insert(id.clone(), vec![(Form::Text, text.join(" "))]);
                for w in &text {
                    model
                        .entry(scope(s))
                        .or_default()
                        .entry(w)
                        .or_default()
                        .insert(id.clone());
                }
                log.0
                    .push(item(seq, id.clone(), Kind::Turn, "0".repeat(32), s));
                turns.push((id, scope(s)));
            }
            Step::Erase(n) => {
                if turns.is_empty() {
                    continue;
                }
                let (id, s) = turns.remove(n % turns.len());
                if let Some(rows) = model.get_mut(&s) {
                    rows.retain(|_, ids| {
                        ids.remove(&id);
                        !ids.is_empty()
                    });
                }
                let key = id.as_str().to_string();
                log.0
                    .push(item(seq, rid(1_000_000 + seq), Kind::Erasure, key, "1"));
            }
        }
    }
    model.retain(|_, rows| !rows.is_empty());
    (log, texts, model)
}

/// Check every lookup, and every posting row of the bytes, against the
/// model.
fn agrees(ix: &ExactIndex, model: &Model) -> Result<(), TestCaseError> {
    let mut rows = BTreeSet::new();
    for s in SCOPES {
        let sc = scope(s);
        for w in WORDS {
            let want = model.get(&sc).and_then(|r| r.get(w));
            let got = ix.lookup(&sc, &ix.term_id(w));
            prop_assert_eq!(
                got.as_ref()
                    .map(|ids| ids.iter().map(|i| (*i).clone()).collect::<Vec<_>>()),
                want.map(|ids| ids.iter().cloned().collect::<Vec<_>>()),
                "lookup {} in {}",
                w,
                s
            );
            if let Some(ids) = want {
                let mut row = format!("term {} {} {}", sc.client, sc.scope, ix.term_id(w).to_hex());
                for id in ids {
                    row.push(' ');
                    row.push_str(id.as_str());
                }
                rows.insert(row);
            }
        }
    }
    let bytes = String::from_utf8(ix.bytes()).unwrap();
    let got: BTreeSet<String> = bytes
        .lines()
        .filter(|l| l.starts_with("term "))
        .map(str::to_string)
        .collect();
    prop_assert_eq!(got, rows);
    Ok(())
}

fn steps() -> impl Strategy<Value = Vec<Step>> {
    prop::collection::vec(
        prop_oneof![
            4 => (0usize..40, prop::collection::vec(0usize..6, 0..5), 0usize..2)
                .prop_map(|(id, words, scope)| Step::Turn { id, words, scope }),
            1 => (0usize..40).prop_map(Step::Erase),
        ],
        0..24,
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, max_shrink_iters: 128, ..ProptestConfig::default() })]

    #[test]
    fn postings_by_handle_give_what_postings_by_id_gave(s in steps()) {
        let (log, texts, model) = script(&s);
        let key = Key::new(&[5; 32]).unwrap();
        let ix = ExactIndex::rebuild(&log, Seq(u64::MAX), &texts, &key).unwrap();
        agrees(&ix, &model)?;
        // Applying one item at a time gives the same bytes as a rebuild.
        let mut stepped = ExactIndex::new(&key);
        for item in log.upto(Seq(u64::MAX)) {
            stepped.apply(item, &texts).unwrap();
        }
        prop_assert_eq!(stepped.bytes(), ix.bytes());
    }
}

#[test]
fn records_applied_against_id_order_come_back_in_id_order() {
    // Ids fall as seqs rise, so handle order is the reverse of id order.
    let steps: Vec<Step> = (0..5)
        .map(|i| Step::Turn {
            id: 50 - i,
            words: vec![0, i % 3],
            scope: 0,
        })
        .collect();
    let (log, texts, model) = script(&steps);
    let key = Key::new(&[5; 32]).unwrap();
    let ix = ExactIndex::rebuild(&log, Seq(u64::MAX), &texts, &key).unwrap();
    let alpha = ix.lookup(&scope("1"), &ix.term_id("alpha")).unwrap();
    let want: Vec<RecordId> = (46..=50).map(rid).collect();
    assert_eq!(alpha.into_iter().cloned().collect::<Vec<_>>(), want);
    agrees(&ix, &model).unwrap();
    assert_eq!(terms("alpha"), vec!["alpha".to_string()]);
}
