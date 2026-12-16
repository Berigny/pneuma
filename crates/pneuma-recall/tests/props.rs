//! The properties of docs/contracts/recall.md, section 9.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod common;

use pneuma_evidence::json::Value;
use pneuma_grade::Grade;
use pneuma_match::Form;
use pneuma_profile::{
    seal, Actor, Content, Data, FactLog, Kind, LogItem, Period, Record, RecordId, Seq, Subject,
    SubjectType,
};
use pneuma_recall::{
    answer, record_terms, terms, use_fact, Answer, Caller, Candidate, ExactIndex, MemTexts, Query,
    Scope, Search,
};
use pneuma_vault::Key;
use proptest::prelude::*;

const WORDS: [&str; 8] = [
    "alpha", "Bravo", "charlie", "DELTA", "echo", "fox-trot", "golf_9", "v1.2",
];

fn text_of(picks: &[usize]) -> String {
    picks
        .iter()
        .map(|&i| WORDS[i % WORDS.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

fn rid(n: usize) -> RecordId {
    RecordId::parse(&format!("sha256:{n:064x}")).unwrap()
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

/// A log of turns, each with the words picked, every third in another
/// scope, and the texts the index reads.
fn log_of(docs: &[Vec<usize>]) -> (Items, MemTexts) {
    let mut log = Items(Vec::new());
    let mut texts = MemTexts::new();
    for (i, picks) in docs.iter().enumerate() {
        let scope = if i % 3 == 2 { "1" } else { "2" };
        let item = LogItem {
            seq: Seq(u64::try_from(i).unwrap() + 1),
            received_at: pneuma_evidence::time::parse("2026-12-14T10:00:00Z").unwrap(),
            id: rid(i + 1),
            record: Record {
                kind: Kind::Turn,
                subject: Subject {
                    kind: SubjectType::SelfKey,
                    key: "0".repeat(32),
                },
                actor: Actor::Service,
                at: "2026-12-14T10:00:00.000Z".into(),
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
        };
        texts.insert(rid(i + 1), vec![(Form::Text, text_of(picks))]);
        log.0.push(item);
    }
    (log, texts)
}

fn docs() -> impl Strategy<Value = Vec<Vec<usize>>> {
    prop::collection::vec(prop::collection::vec(0usize..8, 0..6), 0..8)
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, max_shrink_iters: 64, ..ProptestConfig::default() })]

    #[test]
    fn a_lookup_leaves_the_index_as_it_was(d in docs(), q in "[a-zA-Z0-9 ._-]{0,24}") {
        let (log, texts) = log_of(&d);
        let key = Key::new(&[3; 32]).unwrap();
        let ix = ExactIndex::rebuild(&log, Seq(u64::MAX), &texts, &key).unwrap();
        let again = ExactIndex::rebuild(&log, Seq(u64::MAX), &texts, &key).unwrap();
        prop_assert_eq!(&ix, &again);
        let before = ix.bytes();
        for scope in ["1", "2", "3"] {
            let s = Scope { client: "claude-code".into(), scope: scope.repeat(32) };
            for t in terms(&q) {
                let _ = ix.lookup(&s, &ix.term_id(&t));
            }
        }
        prop_assert_eq!(ix.bytes(), before);
    }

    #[test]
    fn terms_are_lowercase_and_add_across_parts(a in "[a-zA-Z0-9 .,_-]{0,24}", b in "[a-zA-Z0-9 .,_-]{0,24}") {
        for t in terms(&a) {
            prop_assert_eq!(t.to_lowercase(), t);
        }
        let joined = record_terms(&[(Form::Text, a.as_str()), (Form::Text, b.as_str())]);
        let mut apart = terms(&a);
        apart.extend(terms(&b));
        prop_assert_eq!(joined, apart);
    }

    #[test]
    fn an_answer_never_depends_on_the_order_of_its_candidates(
        grades in prop::collection::vec(0usize..5, 0..6),
        fails in prop::collection::vec(any::<bool>(), 6),
        limit in 1u32..4,
        rotate in 0usize..6,
    ) {
        let cands: Vec<Candidate> = grades.iter().enumerate().map(|(i, &g)| Candidate {
            record: rid(100 + i),
            seq: Seq(u64::try_from(i).unwrap() + 1),
            kind: Kind::Turn,
            path: Some("hook-stop".into()),
            matched: None,
            written: Period(5198),
            grade: Grade::ALL[g],
            score: 60,
            ticks: 0,
            erased: false,
            withdrawn: false,
            place: Some("b1".into()),
            also: Vec::new(),
            citations: 0,
            terms: 1,
        }).collect();
        let q = Query { limit, ..Query::new("x") };
        let s = Search {
            read: Seq(20),
            now: Period(5198),
            place: None,
            includes: None,
            filter: q.filter(),
            limit,
            of: 1,
            unknown: 0,
        };
        let shipped = pneuma_decide::shipped().unwrap();
        let fail = |r: &RecordId| {
            let i = cands.iter().position(|c| &c.record == r).unwrap();
            Ok(!fails[i])
        };
        let first = answer(shipped, &s, &cands, &mut |r| fail(r)).unwrap();
        let mut turned = cands.clone();
        if !turned.is_empty() {
            let n = rotate % turned.len();
            turned.rotate_left(n);
            turned.reverse();
        }
        let second = answer(shipped, &s, &turned, &mut |r| fail(r)).unwrap();
        prop_assert_eq!(first, second);
    }

    #[test]
    fn a_use_fact_holds_no_query_word(q in "[a-z]{4,12}( [a-z]{4,12}){0,3}", n in 0usize..4) {
        let caller = Caller {
            client: "codex-cli".into(),
            scope: "a".repeat(32),
            session: "b".repeat(32),
        };
        let a = Answer {
            hits: (0..n).map(|i| pneuma_recall::Hit { record: rid(i + 1), why: Vec::new() }).collect(),
            abstain: None,
            why_not: Vec::new(),
            unknown: 0,
            checked: Vec::new(),
        };
        let now = pneuma_evidence::time::parse("2026-12-14T10:00:00Z").unwrap();
        let f = use_fact(&caller, now, &a).unwrap();
        let (_, bytes) = seal(&f.record).unwrap();
        let text = String::from_utf8(bytes).unwrap();
        // The record's own field names and values, which no query word is
        // compared against.
        let own = ["actor", "assert", "call", "client", "codex", "content", "evidence", "hash",
            "hits", "inferred", "inline", "ingester", "json", "kind", "media", "pneuma", "prev",
            "profile", "recall", "schema", "service", "session", "sha256", "subject", "system",
            "type", "application"];
        for w in q.split(' ') {
            if own.iter().any(|o| o.contains(w)) || w.chars().all(|c| c.is_ascii_hexdigit()) {
                continue;
            }
            prop_assert!(!text.contains(w), "{} in {}", w, text);
        }
        // The use record holds ids and fixed names only.
        let Value::Object(_) = pneuma_evidence::json::parse(text.as_bytes()).unwrap() else {
            panic!("an object");
        };
    }
}
