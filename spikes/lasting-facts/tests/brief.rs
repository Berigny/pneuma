//! E52-T05's cases (RULE-52-05): each chat is written through the capturer
//! into a vault in a throwaway folder and folded from the log, the facts
//! are read from it by E52-T02's plain code, the hits come from the shipped
//! recall, and the working set is assembled from those lists. The open
//! conflicts and the lasting facts stand in for what E52-T03 and E52-T04
//! will give: they are lists of the same accepted facts, made here. Every
//! word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod harness;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use pneuma_capture::{ActKind, Flag, HookEvent};
use pneuma_grade::Grade;
use pneuma_lasting_facts::brief::{
    assemble, estimate, project_facts, Asked, Class, Conflict, Given, Item, LeftOut, Reads, Rests,
    Shares, WorkingSet, BYTES_PER_TOKEN, ESTIMATE, SHAPE, SHARES,
};
use pneuma_lasting_facts::derived::{check, derive, Accepted, Proposer, Sources, PREDICATES};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_match::Form;
use pneuma_profile::{FactLog, Period, RecordId, Seq, Timestamp};
use pneuma_recall::{
    recall, ExactIndex, Hit, Query, RecallError, Reply, Scope, TextSource, Verifier,
};
use pneuma_state::State;
use pneuma_vault::content_hash;

use harness::*;

const COVE: &str = "Robin lives in Cove.";
const ELM: &str = "Robin lives in Elm.";
const BORN: &str = "Wren was born in Nar Harbour.";
const WORKS: &str = "Wren works at Elm Yard.";
const KETTLE: &str = "Robin visits Élan.\nBring the kettle.";

/// The period of the harness's own questions: an hour past `T0`.
const NOW: Period = Period(5198);

/// The four lists, owned.
#[derive(Clone, Default)]
struct Lists {
    conflicts: Vec<Conflict>,
    lasting: Vec<Accepted>,
    project: Vec<Accepted>,
    hits: Vec<Hit>,
}

impl Lists {
    fn given(&self) -> Given<'_> {
        Given {
            conflicts: &self.conflicts,
            lasting: &self.lasting,
            project: &self.project,
            hits: &self.hits,
        }
    }

    fn lasting(facts: &[&Accepted]) -> Lists {
        Lists {
            lasting: facts.iter().map(|f| (*f).clone()).collect(),
            ..Lists::default()
        }
    }

    fn project(facts: &[&Accepted]) -> Lists {
        Lists {
            project: facts.iter().map(|f| (*f).clone()).collect(),
            ..Lists::default()
        }
    }

    fn hits(records: &[&RecordId]) -> Lists {
        Lists {
            hits: records.iter().map(|r| named(r)).collect(),
            ..Lists::default()
        }
    }

    fn conflict(sides: &[&Accepted]) -> Lists {
        Lists {
            conflicts: vec![conflict(sides)],
            ..Lists::default()
        }
    }
}

fn conflict(sides: &[&Accepted]) -> Conflict {
    Conflict {
        sides: sides.iter().map(|f| (*f).clone()).collect(),
    }
}

/// A hit that names a record, as recall's answer would.
fn named(record: &RecordId) -> Hit {
    Hit {
        record: record.clone(),
        why: Vec::new(),
    }
}

fn here() -> Scope {
    caller(HERE).read_scope()
}

fn asked(budget: u64) -> Asked {
    Asked {
        scope: here(),
        now: NOW,
        budget,
    }
}

/// The set assembled from everything given, with the vault's own text and
/// check unless others are named.
fn assembled(
    w: &World,
    asked: &Asked,
    shares: &Shares,
    lists: &Lists,
    texts: Option<&dyn TextSource>,
    verify: Option<&dyn Verifier>,
) -> Result<WorkingSet, RecallError> {
    let own = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: texts.unwrap_or(&own),
        verify: verify.unwrap_or(w.vault()),
        list: &PREDICATES,
    };
    assemble(asked, shares, &lists.given(), &from)
}

/// The set for the harness's own scope and period, under the spike's
/// shares.
fn set(w: &World, budget: u64, lists: &Lists) -> WorkingSet {
    assembled(w, &asked(budget), &SHARES, lists, None, None).unwrap()
}

fn set_at(w: &World, now: Period, lists: &Lists) -> WorkingSet {
    let asked = Asked {
        now,
        ..asked(u64::MAX)
    };
    assembled(w, &asked, &SHARES, lists, None, None).unwrap()
}

fn set_under(w: &World, parts: [u64; 4], budget: u64, lists: &Lists) -> WorkingSet {
    let shares = Shares {
        version: "test-shares/0",
        parts,
    };
    assembled(w, &asked(budget), &shares, lists, None, None).unwrap()
}

/// What plain code reads in every record of a scope.
fn facts_in(w: &World, scope: &Scope) -> Vec<Accepted> {
    let texts = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &w.ix,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    project_facts(scope, &from).unwrap()
}

/// What plain code reads in the reply with these words.
fn read(w: &World, words: &str) -> Vec<Accepted> {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    derive(&w.reply(words), &PREDICATES, &from).unwrap()
}

/// The one fact plain code reads in the reply with these words.
fn said(w: &World, words: &str) -> Accepted {
    let mut all = read(w, words);
    assert_eq!(all.len(), 1, "{words}");
    all.remove(0)
}

/// The shipped recall's hits for these words, an hour past `T0`.
fn hits(w: &World, words: &str) -> Vec<Hit> {
    let at = Timestamp {
        secs: T0 + 3_600,
        nanos: 0,
    };
    let answer = recall(
        &w.ix,
        &w.state,
        w.vault(),
        &Query::new(words),
        &caller(HERE),
        at,
    );
    match answer.unwrap() {
        Reply::Answered(a) => a.answer.hits,
        Reply::Refused(why) => panic!("refused: {why:?}"),
    }
}

/// The fold and both indexes rebuilt from the log alone.
fn replay(w: &mut World) {
    w.ix = ExactIndex::new(w.vault().term_key());
    w.prompts = PromptIndex::new(w.vault().term_key());
    w.state = State::new(pneuma_decide::shipped().unwrap());
    w.catch_up();
}

fn flag(w: &mut World, chat: &str, record: &RecordId) {
    w.events(vec![HookEvent::TurnFlagged(Flag {
        session: session(chat),
        record: record.clone(),
    })]);
}

/// The test's own count of an entry's cost: a token for each four bytes,
/// and one more for any bytes over.
fn tokens(text: &str) -> u64 {
    let bytes = text.len() as u64;
    bytes / 4 + u64::from(!bytes.is_multiple_of(4))
}

/// Each placed item's class and key, in order.
fn placed(s: &WorkingSet) -> Vec<(Class, &str)> {
    s.placed.iter().map(|i| (i.class, i.key.as_str())).collect()
}

/// Each candidate left out: its class, key, reasons and cost.
fn left(s: &WorkingSet) -> Vec<(Class, &str, Vec<&'static str>, Option<u64>)> {
    s.left_out
        .iter()
        .map(|l| (l.class, l.key.as_str(), l.why.clone(), l.cost))
        .collect()
}

/// The reasons one key was left out of one class for.
fn why(s: &WorkingSet, class: Class, key: &str) -> Vec<&'static str> {
    let mut found = s
        .left_out
        .iter()
        .filter(|l| l.class == class && l.key == key);
    let first = found.next().unwrap_or_else(|| panic!("{key} not left out"));
    assert!(found.next().is_none(), "{key} left out twice");
    first.why.clone()
}

/// The lines a fact's entry gives its standing in.
fn standing(fact: &Accepted, grade: &str, by: &str) -> String {
    let mut out = format!("grade {grade} by {by}\n");
    for c in &fact.fact.rests_on {
        out.push_str(&format!("source {} {}", c.record, c.part));
        for s in [&c.statement, &c.subject, &c.value] {
            out.push_str(&format!(" {} {} {}", s.start, s.end, s.hash));
        }
        out.push('\n');
    }
    out
}

/// Five chats: two that disagree on where Robin lives, where Wren was
/// born, where Wren works, and a visit with a kettle.
fn full() -> World {
    let mut w = World::of(chat("a", "where", COVE));
    w.events(chat("b", "and now", ELM));
    w.events(chat("c", "born", BORN));
    w.events(chat("d", "work", WORKS));
    w.events(chat("e", "pack", KETTLE));
    w
}

/// The four lists of the full world, each made from the log as it stands:
/// the conflict and the lasting fact as E52-T03 and E52-T04 would give
/// them, every fact of the scope as the project's, and recall's hits for
/// the kettle.
fn full_lists(w: &World) -> Lists {
    Lists {
        conflicts: vec![conflict(&[&said(w, COVE), &said(w, ELM)])],
        lasting: vec![said(w, BORN)],
        project: facts_in(w, &here()),
        hits: hits(w, "kettle"),
    }
}

#[test]
fn the_estimate_is_fixed_and_whole() {
    assert_eq!((ESTIMATE, BYTES_PER_TOKEN), ("bytes-over-four/0", 4));
    for (text, cost) in [
        ("", 0),
        ("a", 1),
        ("abcd", 1),
        ("abcde", 2),
        ("abcdefgh", 2),
        // É is two bytes, so this is five.
        ("Élan", 2),
    ] {
        assert_eq!(estimate(text), cost, "{text}");
        assert_eq!(estimate(text), tokens(text));
    }
    // Rounded up, parts together never estimate above their sum.
    let (a, b) = ("abcde", "fgh");
    assert_eq!((estimate(a), estimate(b)), (2, 1));
    assert_eq!(estimate(&format!("{a}{b}")), 2);
}

#[test]
fn each_class_has_a_whole_share_and_the_shares_never_sum_above_the_budget() {
    assert_eq!(SHARES.version, "working-set-shares/0");
    assert_eq!(SHARES.parts, [2, 3, 2, 3]);
    assert_eq!(SHARES.of(100), [20, 30, 20, 30]);
    assert_eq!(SHARES.of(1000), [200, 300, 200, 300]);
    // Rounded down: 7 gives 1.4, 2.1, 1.4 and 2.1.
    assert_eq!(SHARES.of(7), [1, 2, 1, 2]);
    assert_eq!(SHARES.of(4), [0, 1, 0, 1]);
    assert_eq!(SHARES.of(0), [0, 0, 0, 0]);
    for budget in 0..=300u64 {
        let share = SHARES.of(budget);
        for (got, part) in share.iter().zip(SHARES.parts) {
            assert_eq!(*got, budget * part / 10);
        }
        assert!(share.iter().sum::<u64>() <= budget);
    }
    // The largest budget does not overflow.
    let most = SHARES.of(u64::MAX);
    assert_eq!(most[0], u64::MAX / 10 * 2 + 1);
    assert_eq!(most[1], u64::MAX / 10 * 3 + 1);
    assert!(most.iter().map(|s| u128::from(*s)).sum::<u128>() <= u128::from(u64::MAX));
    // Other parts are other shares, and parts of nothing give none.
    let odd = |parts| Shares {
        version: "test-shares/0",
        parts,
    };
    assert_eq!(odd([1, 0, 0, 0]).of(9), [9, 0, 0, 0]);
    assert_eq!(odd([1, 1, 1, 0]).of(10), [3, 3, 3, 0]);
    assert_eq!(odd([0, 0, 0, 0]).of(10), [0, 0, 0, 0]);
}

#[test]
fn an_empty_vault_gives_an_empty_set() {
    let w = World::new();
    assert!(facts_in(&w, &here()).is_empty());
    assert!(hits(&w, "kettle").is_empty());
    let lists = Lists {
        project: facts_in(&w, &here()),
        hits: hits(&w, "kettle"),
        ..Lists::default()
    };
    let s = set(&w, 100, &lists);
    assert!(s.placed.is_empty() && s.left_out.is_empty());
    assert_eq!((s.spent(), s.shown().as_str()), (0, ""));
    let head = w.state.head().0;
    let text = format!(
        "working-set/0\nread {head}\nperiod 5198\nscope claude-code {HERE}\n\
         predicates lasting-facts-predicates/0\nestimate bytes-over-four/0\n\
         shares working-set-shares/0 2 3 2 3\nbudget 100\nspent 0\n\
         class open-conflicts share 20 spent 0 placed 0\n\
         class lasting-facts share 30 spent 0 placed 0\n\
         class project-facts share 20 spent 0 placed 0\n\
         class query-hits share 30 spent 0 placed 0\n\
         left-out 0\n"
    );
    assert_eq!(s.text(), text);
    assert_eq!(set(&w, 100, &lists).text(), text);
    // With no budget either.
    let none = set(&w, 0, &lists);
    assert!(none.placed.is_empty() && none.left_out.is_empty());
    assert_eq!(
        none.text(),
        text.replace("budget 100", "budget 0")
            .replace("share 20", "share 0")
            .replace("share 30", "share 0")
    );
}

#[test]
fn a_budget_smaller_than_one_item_gives_an_empty_set_that_says_why() {
    let w = World::of(chat("c", "born", BORN));
    let born = said(&w, BORN);
    let id = born.fact.id();
    let lists = Lists::lasting(&[&born]);
    // The item's cost is its whole entry, what it rests on included.
    let entry = format!(
        "lasting Wren born-in Nar Harbour\n{}",
        standing(&born, "thin", "code")
    );
    let cost = tokens(&entry);
    assert!(cost > 60, "{cost}");
    for budget in [0, 1, cost / 2, cost - 1] {
        let s = set(&w, budget, &lists);
        assert!(s.placed.is_empty(), "{budget}");
        assert_eq!((s.spent(), s.shown().as_str()), (0, ""));
        // It says why: the item, the reason and what it would have cost.
        assert_eq!(
            left(&s),
            [(Class::Lasting, id.as_str(), vec!["over-budget"], Some(cost))]
        );
        let text = s.text();
        assert!(text.contains(&format!("\nbudget {budget}\nspent 0\n")));
        assert!(text.ends_with(&format!(
            "left-out 1\nout lasting-facts {id} over-budget cost {cost}\n"
        )));
        // No part of the item is shown.
        assert!(!text.contains("Harbour"));
    }
    // At its cost exactly, it is placed whole.
    let s = set(&w, cost, &lists);
    assert_eq!(placed(&s), [(Class::Lasting, id.as_str())]);
    assert_eq!((s.spent(), s.shown()), (cost, entry));
    assert!(s.left_out.is_empty());
}

#[test]
fn the_classes_fill_in_a_fixed_order_and_every_item_names_what_it_rests_on() {
    let w = full();
    let lists = full_lists(&w);
    let (cove, elm, born) = (said(&w, COVE), said(&w, ELM), said(&w, BORN));
    let works = said(&w, WORKS);
    let visits = said(&w, KETTLE);
    let kettle = w.reply(KETTLE);
    let s = set(&w, 10_000, &lists);
    let disagreement = lists.conflicts[0].id();
    let (born_id, works_id, visits_id) = (born.fact.id(), works.fact.id(), visits.fact.id());
    assert_eq!(
        placed(&s),
        [
            (Class::Conflicts, disagreement.as_str()),
            (Class::Lasting, born_id.as_str()),
            // The project's facts, newest record first.
            (Class::Project, visits_id.as_str()),
            (Class::Project, works_id.as_str()),
            (Class::Hits, kettle.as_str()),
        ]
    );
    assert_eq!(
        Class::ALL.map(Class::name),
        [
            "open-conflicts",
            "lasting-facts",
            "project-facts",
            "query-hits"
        ]
    );
    // The project's list held every fact of the scope. The sides of the
    // conflict are shown by the conflict alone, and the lasting fact once.
    let (cove_id, elm_id) = (cove.fact.id(), elm.fact.id());
    let mut out = vec![
        (Class::Project, born_id.as_str(), vec!["repeated"], None),
        (Class::Project, cove_id.as_str(), vec!["in-conflict"], None),
        (Class::Project, elm_id.as_str(), vec!["in-conflict"], None),
    ];
    out.sort();
    assert_eq!(left(&s), out);
    // Each entry, byte for byte: the class's word first, then what the
    // item says and what it rests on.
    let entries: Vec<&str> = s.placed.iter().map(|i| i.entry.as_str()).collect();
    let conflict = format!(
        "conflict Robin lives-in 2\nvalue Cove\n{}value Elm\n{}",
        standing(&cove, "thin", "code"),
        standing(&elm, "thin", "code")
    );
    let lasting = format!(
        "lasting Wren born-in Nar Harbour\n{}",
        standing(&born, "thin", "code")
    );
    let visit = format!(
        "project Robin visits Élan\n{}",
        standing(&visits, "thin", "code")
    );
    let work = format!(
        "project Wren works-at Elm Yard\n{}",
        standing(&works, "thin", "code")
    );
    // A part's length is in bytes and its bytes follow on their own
    // lines, so a line break inside it reads one way.
    assert_eq!(KETTLE.len(), 37);
    let hit = format!("hit {kettle} thin\npart 0 text 37\n{KETTLE}\n");
    assert_eq!(entries, [&conflict, &lasting, &visit, &work, &hit]);
    assert_eq!(s.shown(), entries.concat());
    // A source line holds the record's id and the three spans with their
    // hashes, as the fact cites them.
    let c = &born.fact.rests_on[0];
    assert_eq!(
        standing(&born, "thin", "code"),
        format!(
            "grade thin by code\nsource {} 0 0 29 {} 0 4 {} 17 28 {}\n",
            w.reply(BORN),
            content_hash(BORN.as_bytes()),
            content_hash(b"Wren"),
            content_hash(b"Nar Harbour")
        )
    );
    assert_eq!(c.record, w.reply(BORN));
    // Each item names the records it rests on, and holds the checked
    // facts with their citations.
    let rests: Vec<Vec<RecordId>> = s.placed.iter().map(Item::records).collect();
    let mut sides = vec![w.reply(COVE), w.reply(ELM)];
    sides.sort();
    assert_eq!(
        rests,
        [
            sides,
            vec![w.reply(BORN)],
            vec![kettle.clone()],
            vec![w.reply(WORKS)],
            vec![kettle.clone()]
        ]
    );
    let Rests::Conflict(held) = &s.placed[0].rests else {
        panic!("a conflict")
    };
    assert_eq!(
        held.iter().map(|a| &a.fact).collect::<Vec<_>>(),
        [&cove.fact, &elm.fact]
    );
    let Rests::Fact(held) = &s.placed[1].rests else {
        panic!("a fact")
    };
    assert_eq!((&held.fact, held.read), (&born.fact, w.state.head()));
    assert_eq!(
        s.placed[4].rests,
        Rests::Hit {
            record: kettle.clone(),
            grade: Grade::Thin,
            parts: vec![(Form::Text, KETTLE.to_string())],
        }
    );
    // The whole text: what was read and asked, then each class in order
    // with its share, what it spent and its entries, then what was left
    // out.
    let costs: Vec<u64> = entries.iter().map(|e| tokens(e)).collect();
    assert_eq!(costs, s.placed.iter().map(|i| i.cost).collect::<Vec<_>>());
    let head = w.state.head().0;
    let spent: u64 = costs.iter().sum();
    let mut text = format!(
        "working-set/0\nread {head}\nperiod 5198\nscope claude-code {HERE}\n\
         predicates lasting-facts-predicates/0\nestimate bytes-over-four/0\n\
         shares working-set-shares/0 2 3 2 3\nbudget 10000\nspent {spent}\n\
         class open-conflicts share 2000 spent {} placed 1\n{conflict}\
         class lasting-facts share 3000 spent {} placed 1\n{lasting}\
         class project-facts share 2000 spent {} placed 2\n{visit}{work}\
         class query-hits share 3000 spent {} placed 1\n{hit}\
         left-out 3\n",
        costs[0],
        costs[1],
        costs[2] + costs[3],
        costs[4],
    );
    for (class, key, why, _) in &out {
        text.push_str(&format!("out {} {key} {}\n", class.name(), why[0]));
    }
    assert_eq!(s.text(), text);
    assert_eq!(SHAPE, "working-set/0");
    assert_eq!(
        (s.read, s.now, &s.scope, s.budget),
        (w.state.head(), NOW, &here(), 10_000)
    );
    assert_eq!(s.predicates, PREDICATES.version);
    assert_eq!((s.shares, s.share), (SHARES, [2000, 3000, 2000, 3000]));
}

#[test]
fn facts_are_ordered_by_grade_then_newest_then_id() {
    // The middle turn of a chat in a project whose capture is on is
    // Established; the chats after it are Thin.
    let mut w = World::graded(mid_chat("born", BORN));
    w.events(chat("b", "where", COVE));
    w.events(chat("c", "work", WORKS));
    let (born, cove, works) = (said(&w, BORN), said(&w, COVE), said(&w, WORKS));
    assert_eq!(
        [born.grade, cove.grade, works.grade],
        [Grade::Established, Grade::Thin, Grade::Thin]
    );
    let (born_id, cove_id, works_id) = (born.fact.id(), cove.fact.id(), works.fact.id());
    // The oldest fact is the highest and comes first; of the two Thin
    // ones the newer comes first.
    for class in [Class::Lasting, Class::Project] {
        for order in [[&works, &cove, &born], [&born, &cove, &works]] {
            let lists = match class {
                Class::Lasting => Lists::lasting(&order),
                _ => Lists::project(&order),
            };
            let s = set(&w, 10_000, &lists);
            assert_eq!(
                placed(&s),
                [
                    (class, born_id.as_str()),
                    (class, works_id.as_str()),
                    (class, cove_id.as_str())
                ]
            );
            assert!(s.placed[0].entry.contains("\ngrade established by code\n"));
        }
    }
    // Two facts of one grade resting on one record are in id order.
    let both = "Lark visits Dell. Lark leaves Cove.";
    w.events(chat("d", "and", both));
    let pair = read(&w, both);
    assert_eq!(pair.len(), 2);
    let mut ids: Vec<String> = pair.iter().map(|a| a.fact.id()).collect();
    ids.sort();
    for order in [[&pair[0], &pair[1]], [&pair[1], &pair[0]]] {
        let s = set(&w, 10_000, &Lists::lasting(&order));
        assert_eq!(
            placed(&s),
            [
                (Class::Lasting, ids[0].as_str()),
                (Class::Lasting, ids[1].as_str())
            ]
        );
    }
}

#[test]
fn a_class_fills_its_own_share_first_and_what_is_unspent_goes_round_in_order() {
    let mut w = World::of(chat("a", "born", BORN));
    w.events(chat("b", "work", WORKS));
    w.events(chat("c", "where", "Lark lives in Dell."));
    // Two lasting facts, the newer first, and one of the project's.
    let (older, newer) = (said(&w, BORN), said(&w, WORKS));
    let other = said(&w, "Lark lives in Dell.");
    let (older_id, newer_id, other_id) = (older.fact.id(), newer.fact.id(), other.fact.id());
    let lists = Lists {
        lasting: vec![older.clone(), newer.clone()],
        project: vec![other.clone()],
        ..Lists::default()
    };
    let all = set(&w, u64::MAX, &lists);
    assert_eq!(
        placed(&all),
        [
            (Class::Lasting, newer_id.as_str()),
            (Class::Lasting, older_id.as_str()),
            (Class::Project, other_id.as_str())
        ]
    );
    let [first, second, third] = [all.placed[0].cost, all.placed[1].cost, all.placed[2].cost];
    let most = first.max(second).max(third);
    assert!(first + second > most + 2 && first + third > most + 2);

    // Half each to the lasting facts and the project's: the second
    // lasting fact does not take the project's share.
    let s = set_under(&w, [0, 1, 1, 0], 2 * most, &lists);
    assert_eq!(s.share, [0, most, most, 0]);
    assert_eq!(
        placed(&s),
        [
            (Class::Lasting, newer_id.as_str()),
            (Class::Project, other_id.as_str())
        ]
    );
    assert_eq!(
        left(&s),
        [(
            Class::Lasting,
            older_id.as_str(),
            vec!["no-room"],
            Some(second)
        )]
    );
    assert!(s.text().ends_with(&format!(
        "left-out 1\nout lasting-facts {older_id} no-room cost {second}\n"
    )));
    // The same budget, all of it the lasting facts': both are placed and
    // the project's fact is not.
    let s = set_under(&w, [0, 1, 0, 0], 2 * most, &lists);
    assert_eq!(
        placed(&s),
        [
            (Class::Lasting, newer_id.as_str()),
            (Class::Lasting, older_id.as_str())
        ]
    );
    assert_eq!(
        left(&s),
        [(
            Class::Project,
            other_id.as_str(),
            vec!["no-room"],
            Some(third)
        )]
    );

    // A share nothing used goes round again: with no fact of the
    // project's, the second lasting fact takes what that class left.
    let alone = Lists::lasting(&[&older, &newer]);
    let s = set_under(&w, [0, 1, 1, 0], 2 * most, &alone);
    assert_eq!(s.placed.len(), 2);
    assert!(s.left_out.is_empty());
    assert_eq!(s.share[1], most);
    assert_eq!(s.spent_in(Class::Lasting), first + second);
    assert!(s.spent_in(Class::Lasting) > s.share[1]);
    assert!(s.text().contains(&format!(
        "class lasting-facts share {most} spent {} placed 2\n",
        first + second
    )));
    // It goes round in the classes' order: with every share the hits'
    // and no hit, the lasting fact comes before the project's.
    let one = Lists {
        lasting: vec![newer.clone()],
        project: vec![other.clone()],
        ..Lists::default()
    };
    for parts in [[0, 0, 0, 1], [0, 0, 0, 0]] {
        let s = set_under(&w, parts, first.max(third), &one);
        assert_eq!(placed(&s), [(Class::Lasting, newer_id.as_str())]);
        assert_eq!(why(&s, Class::Project, &other_id), ["no-room"]);
        // What the division rounds away is spent this way too.
        let s = set_under(&w, parts, first + third, &one);
        assert_eq!(s.placed.len(), 2);
    }
    // What a class leaves of its own share is not kept for it: the
    // project's fact is placed from what the lasting class left over.
    let s = set_under(&w, [0, 1, 0, 0], first + third, &one);
    assert_eq!(s.share, [0, first + third, 0, 0]);
    assert_eq!(s.placed.len(), 2);
}

#[test]
fn an_item_that_does_not_fit_is_left_out_whole_and_a_smaller_one_after_it_is_placed() {
    let long = "Wren works at Elm Yard by the long northern water meadow past the old mill.";
    let mut w = World::of(chat("a", "born", BORN));
    w.events(chat("b", "work", long));
    let (small, large) = (said(&w, BORN), said(&w, long));
    let (small_id, large_id) = (small.fact.id(), large.fact.id());
    let lists = Lists::lasting(&[&small, &large]);
    let all = set(&w, u64::MAX, &lists);
    // The larger is the newer, so it comes first.
    assert_eq!(
        placed(&all),
        [
            (Class::Lasting, large_id.as_str()),
            (Class::Lasting, small_id.as_str())
        ]
    );
    let (big, little) = (all.placed[0].cost, all.placed[1].cost);
    assert!(big > little + 10);
    // Room for the larger but not for both: the larger is placed.
    let s = set(&w, big + little - 1, &lists);
    assert_eq!(placed(&s), [(Class::Lasting, large_id.as_str())]);
    assert_eq!(
        left(&s),
        [(
            Class::Lasting,
            small_id.as_str(),
            vec!["no-room"],
            Some(little)
        )]
    );
    // Room for the smaller only: the larger is left out whole, named with
    // its cost, and the smaller is placed whole.
    for budget in [little, big - 1] {
        let s = set(&w, budget, &lists);
        assert_eq!(placed(&s), [(Class::Lasting, small_id.as_str())]);
        assert_eq!(
            left(&s),
            [(
                Class::Lasting,
                large_id.as_str(),
                vec!["over-budget"],
                Some(big)
            )]
        );
        assert_eq!(s.placed[0].entry, all.placed[1].entry);
        assert!(!s.text().contains("meadow"));
    }
    // An item that costs its class's share exactly takes it: the larger
    // comes first and is placed, and what is left is one short of the
    // smaller.
    let s = set_under(&w, [0, big, little - 1, 0], big + little - 1, &lists);
    assert_eq!(s.share, [0, big, little - 1, 0]);
    assert_eq!(placed(&s), [(Class::Lasting, large_id.as_str())]);
    assert_eq!(why(&s, Class::Lasting, &small_id), ["no-room"]);
}

#[test]
fn the_set_never_exceeds_the_budget_and_cuts_no_item() {
    let w = full();
    let lists = full_lists(&w);
    let all = set(&w, u64::MAX, &lists);
    assert_eq!(all.placed.len(), 5);
    let total = all.spent();
    let roomless = |s: &WorkingSet| -> Vec<LeftOut> {
        let for_room = |l: &&LeftOut| l.cost.is_some();
        s.left_out.iter().filter(for_room).cloned().collect()
    };
    assert!(roomless(&all).is_empty());
    for budget in 0..=total + 2 {
        let s = set(&w, budget, &lists);
        // Counted by the test's own arithmetic, the items and the text
        // shown are within the budget.
        let spent: u64 = s.placed.iter().map(|i| tokens(&i.entry)).sum();
        assert!(spent <= budget, "{budget}");
        assert_eq!(s.spent(), spent);
        assert!(tokens(&s.shown()) <= spent);
        let by_class: u64 = Class::ALL.iter().map(|c| s.spent_in(*c)).sum();
        assert_eq!(by_class, spent);
        // Every item placed is one of the items of the unlimited set,
        // whole, and in the same order.
        let mut rest = all.placed.iter();
        for i in &s.placed {
            assert!(rest.any(|j| j == i), "{budget}");
        }
        assert_eq!(
            s.shown(),
            s.placed
                .iter()
                .map(|i| i.entry.as_str())
                .collect::<String>()
        );
        // Every other one is named with its cost, and could not have been
        // added to what was placed.
        let out = roomless(&s);
        assert!(s.left_out.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(s.placed.len() + out.len(), all.placed.len());
        assert_eq!(s.left_out.len(), all.left_out.len() + out.len());
        for j in all.placed.iter().filter(|j| !s.placed.contains(j)) {
            let named = out
                .iter()
                .find(|l| (l.class, &l.key) == (j.class, &j.key))
                .unwrap();
            assert_eq!(named.cost, Some(j.cost));
            assert!(j.cost > budget - spent, "{budget}");
            let reason = if j.cost > budget {
                "over-budget"
            } else {
                "no-room"
            };
            assert_eq!(named.why, [reason]);
        }
        if budget >= total {
            assert_eq!(s.placed, all.placed);
        }
    }
}

#[test]
fn the_same_inputs_give_the_same_bytes() {
    let mut w = full();
    let again = "Robin lives in Cove. Truly.";
    w.events(chat("f", "sure", again));
    let mut lists = full_lists(&w);
    lists.lasting.push(said(&w, WORKS));
    let first = set(&w, 400, &lists);
    assert!(first.placed.len() >= 3 && first.left_out.len() >= 3);
    let text = first.text();
    // Twice over.
    assert_eq!(set(&w, 400, &lists), first);
    assert_eq!(set(&w, 400, &lists).text(), text);
    // Whatever order the conflicts, their sides and the facts are listed
    // in. The hits keep recall's order.
    let mut turned = lists.clone();
    turned.conflicts[0].sides.reverse();
    turned.lasting.reverse();
    turned.project.reverse();
    assert_ne!(turned.project, lists.project);
    assert_eq!(set(&w, 400, &turned).text(), text);
    assert_eq!(turned.conflicts[0].id(), lists.conflicts[0].id());
    // With every list read again from the same log.
    let reread = full_lists(&w);
    assert_eq!(reread.project, lists.project);
    // And after the fold and the indexes are rebuilt from the log alone.
    replay(&mut w);
    let mut rebuilt = full_lists(&w);
    rebuilt.lasting.push(said(&w, WORKS));
    assert_eq!(set(&w, 400, &rebuilt).text(), text);
    // Another budget, period, scope or log position is another text.
    assert_ne!(set(&w, 401, &lists).text(), text);
    w.events(chat("g", "more", "nothing new"));
    let later = set(&w, 400, &lists);
    assert!(later.read > first.read);
    assert_eq!(later.shown(), first.shown());
    assert_eq!(
        later.text(),
        text.replace(
            &format!("read {}\n", first.read.0),
            &format!("read {}\n", later.read.0)
        )
    );
}

#[test]
fn a_tainted_record_is_left_out_of_every_class_and_named() {
    let mut w = full();
    let before = full_lists(&w);
    let clean = set(&w, 10_000, &before);
    assert_eq!(clean.placed.len(), 5);
    // The chat that says where Wren was born is flagged, and the one that
    // says Robin lives in Elm.
    let (born, elm) = (w.reply(BORN), w.reply(ELM));
    let (born_fact, elm_fact, cove_fact) = (said(&w, BORN), said(&w, ELM), said(&w, COVE));
    flag(&mut w, "c", &born);
    flag(&mut w, "b", &elm);
    assert!(w.state.record(&born).unwrap().tainted && w.state.record(&elm).unwrap().tainted);
    // The lists made before the flags still name both, and recall still
    // gives a tainted record as a hit.
    let tainted_hit = hits(&w, "harbour");
    assert_eq!(
        tainted_hit.iter().map(|h| &h.record).collect::<Vec<_>>(),
        [&born]
    );
    let mut lists = before.clone();
    lists.hits.extend(tainted_hit);
    let s = set(&w, 10_000, &lists);
    let disagreement = lists.conflicts[0].id();
    let (born_id, elm_id) = (born_fact.fact.id(), elm_fact.fact.id());
    assert_eq!(why(&s, Class::Conflicts, &disagreement), ["tainted"]);
    assert_eq!(why(&s, Class::Lasting, &born_id), ["tainted"]);
    assert_eq!(why(&s, Class::Hits, born.as_str()), ["tainted"]);
    // The fact is the lasting class's, and no other class takes it up.
    assert_eq!(why(&s, Class::Project, &born_id), ["repeated"]);
    // The text names each.
    let text = s.text();
    for line in [
        format!("out open-conflicts {disagreement} tainted\n"),
        format!("out lasting-facts {born_id} tainted\n"),
        format!("out query-hits {born} tainted\n"),
    ] {
        assert!(text.contains(&line), "{line}");
    }
    // Nothing placed rests on a tainted record, and none of their words
    // are shown.
    assert_eq!(
        s.placed.iter().map(|i| i.class).collect::<Vec<_>>(),
        [Class::Project, Class::Project, Class::Hits]
    );
    for i in &s.placed {
        for r in i.records() {
            assert!(!w.state.record(&r).unwrap().tainted);
        }
    }
    for words in ["Harbour", "Elm.", "lives-in"] {
        assert!(!text.contains(words), "{words}");
    }
    // Given alone to each class, the tainted fact is left out of each.
    for (class, lists) in [
        (Class::Lasting, Lists::lasting(&[&born_fact])),
        (Class::Project, Lists::project(&[&born_fact])),
    ] {
        let s = set(&w, 10_000, &lists);
        assert!(s.placed.is_empty());
        assert_eq!(left(&s), [(class, born_id.as_str(), vec!["tainted"], None)]);
    }
    let s = set(&w, 10_000, &Lists::hits(&[&born]));
    assert!(s.placed.is_empty());
    assert_eq!(why(&s, Class::Hits, born.as_str()), ["tainted"]);
    // A conflict with a tainted side is left out whole, and its clean
    // side is not shown as a plain fact in its place.
    let stale = Lists {
        conflicts: vec![conflict(&[&cove_fact, &elm_fact])],
        lasting: vec![cove_fact.clone()],
        project: vec![elm_fact.clone()],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &stale);
    assert!(s.placed.is_empty());
    assert_eq!(
        why(&s, Class::Lasting, &cove_fact.fact.id()),
        ["in-conflict"]
    );
    assert_eq!(why(&s, Class::Project, &elm_id), ["in-conflict"]);
    // The lists read again from the log hold nothing tainted: the fact is
    // not derived, and the clean side stands as a plain fact.
    let fresh = facts_in(&w, &here());
    assert!(!fresh.contains(&born_fact) && !fresh.contains(&elm_fact));
    assert!(fresh.iter().any(|f| f.fact == cove_fact.fact));
    // The answer is the same after the fold is rebuilt from the log.
    replay(&mut w);
    assert_eq!(set(&w, 10_000, &lists).text(), text);
    // With both sides tainted the reason is given once.
    let cove = w.reply(COVE);
    flag(&mut w, "a", &cove);
    let s = set(&w, 10_000, &lists);
    assert_eq!(why(&s, Class::Conflicts, &disagreement), ["tainted"]);
    assert!(s
        .text()
        .contains(&format!("out open-conflicts {disagreement} tainted\n")));
}

#[test]
fn a_withdrawn_or_erased_record_supports_nothing() {
    let mut w = full();
    let lists = full_lists(&w);
    let born = w.reply(BORN);
    let born_id = said(&w, BORN).fact.id();
    let kettle = w.reply(KETTLE);
    let visits_id = said(&w, KETTLE).fact.id();
    let before = set(&w, 10_000, &lists);
    assert_eq!(before.placed.len(), 5);
    // Withdrawn, the kettle's record gives no hit and no fact; its bytes
    // still verify.
    w.act(&kettle, ActKind::Withdraw).unwrap();
    assert!(w.vault().verified(&kettle).unwrap());
    let s = set(&w, 10_000, &lists);
    assert_eq!(why(&s, Class::Hits, kettle.as_str()), ["withdrawn"]);
    assert_eq!(why(&s, Class::Project, &visits_id), ["withdrawn"]);
    assert_eq!(s.placed.len(), 3);
    assert!(!s.text().contains("kettle"));
    // Tainted as well, both reasons are given.
    flag(&mut w, "e", &kettle);
    let s = set(&w, 10_000, &lists);
    assert_eq!(
        why(&s, Class::Hits, kettle.as_str()),
        ["withdrawn", "tainted"]
    );
    assert_eq!(
        why(&s, Class::Project, &visits_id),
        ["withdrawn", "tainted"]
    );
    // Erased, the record that says where Wren was born supports nothing,
    // as a fact or as a hit, and stays so when the fold is rebuilt.
    w.erase(&born);
    for _ in 0..2 {
        let mut with_hit = lists.clone();
        with_hit.hits.push(named(&born));
        let s = set(&w, 10_000, &with_hit);
        assert_eq!(why(&s, Class::Lasting, &born_id), ["erased"]);
        assert_eq!(why(&s, Class::Hits, born.as_str()), ["erased"]);
        assert_eq!(
            s.placed.iter().map(|i| i.class).collect::<Vec<_>>(),
            [Class::Conflicts, Class::Project]
        );
        assert!(!s.text().contains("Harbour"));
        replay(&mut w);
    }
}

#[test]
fn a_withdrawn_record_supports_its_items_again_once_restored() {
    let mut w = full();
    let lists = full_lists(&w);
    let before = set(&w, 10_000, &lists);
    let cove = w.reply(COVE);
    w.act(&cove, ActKind::Withdraw).unwrap();
    let s = set(&w, 10_000, &lists);
    assert_eq!(
        why(&s, Class::Conflicts, &lists.conflicts[0].id()),
        ["withdrawn"]
    );
    assert_eq!(s.placed.len(), 4);
    w.act(&cove, ActKind::Restore).unwrap();
    let after = set(&w, 10_000, &lists);
    assert!(after.read > before.read);
    assert_eq!(after.shown(), before.shown());
    assert_eq!(after.left_out, before.left_out);
}

#[test]
fn a_record_the_vault_does_not_stand_behind_supports_nothing() {
    let w = full();
    let lists = full_lists(&w);
    let kettle = w.reply(KETTLE);
    let visits_id = said(&w, KETTLE).fact.id();
    let failing = w.checks(&[&kettle]);
    let s = assembled(&w, &asked(10_000), &SHARES, &lists, None, Some(&failing)).unwrap();
    assert!(failing.made.get() > 0);
    assert_eq!(why(&s, Class::Hits, kettle.as_str()), ["unverified"]);
    assert_eq!(why(&s, Class::Project, &visits_id), ["unverified"]);
    assert_eq!(s.placed.len(), 3);
    assert!(!s.text().contains("kettle"));
}

#[test]
fn a_conflict_is_shown_whole_by_its_own_class_alone() {
    let mut w = World::of(chat("a", "where", COVE));
    w.events(chat("b", "and now", ELM));
    let again = "Robin lives in Cove. Truly.";
    w.events(chat("c", "sure", again));
    w.events(chat("d", "visit", "Robin visits Dell."));
    let (cove, elm) = (said(&w, COVE), said(&w, ELM));
    let (third, visits) = (said(&w, again), said(&w, "Robin visits Dell."));
    assert_ne!(third.fact.id(), cove.fact.id());
    let open = conflict(&[&cove, &elm]);
    let id = open.id();
    // The conflict's sides, another record that says one of its values
    // and another fact about Robin are all listed as plain facts.
    let lists = Lists {
        conflicts: vec![open.clone()],
        lasting: vec![cove.clone(), third.clone()],
        project: vec![elm.clone(), visits.clone()],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &lists);
    assert_eq!(
        placed(&s),
        [
            (Class::Conflicts, id.as_str()),
            (Class::Project, visits.fact.id().as_str())
        ]
    );
    for (class, fact) in [
        (Class::Lasting, &cove),
        (Class::Lasting, &third),
        (Class::Project, &elm),
    ] {
        assert_eq!(why(&s, class, &fact.fact.id()), ["in-conflict"]);
    }
    // When the conflict does not fit, no side takes its place as a fact.
    let cost = s.placed[0].cost;
    let s = set(&w, cost - 1, &lists);
    assert_eq!(why(&s, Class::Conflicts, &id), ["over-budget"]);
    assert!(s.placed.iter().all(|i| i.key == visits.fact.id()));
    assert_eq!(why(&s, Class::Lasting, &cove.fact.id()), ["in-conflict"]);
    assert!(!s.shown().contains("lives-in"));
    // The same conflict given twice, or with its sides in another order,
    // or with a side repeated, is one conflict.
    let twice = Lists {
        conflicts: vec![
            open.clone(),
            conflict(&[&elm, &cove]),
            conflict(&[&cove, &elm, &cove]),
        ],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &twice);
    assert_eq!(placed(&s), [(Class::Conflicts, id.as_str())]);
    assert!(s.placed[0].entry.starts_with("conflict Robin lives-in 2\n"));
    assert_eq!(
        left(&s),
        [
            (Class::Conflicts, id.as_str(), vec!["repeated"], None),
            (Class::Conflicts, id.as_str(), vec!["repeated"], None)
        ]
    );
    // A side given twice is one side.
    let doubled = conflict(&[&elm, &cove, &elm, &cove]);
    assert_eq!(doubled.id(), id);
    let s = set(
        &w,
        10_000,
        &Lists {
            conflicts: vec![doubled],
            ..Lists::default()
        },
    );
    let whole = set(&w, 10_000, &Lists::conflict(&[&cove, &elm]));
    assert!(s.placed[0].entry.starts_with("conflict Robin lives-in 2\n"));
    assert_eq!(s.shown(), whole.shown());
    // Three sides with two values are a conflict, its sides by value and
    // then by id.
    let three = conflict(&[&third, &elm, &cove]);
    let s = set(
        &w,
        10_000,
        &Lists {
            conflicts: vec![three.clone()],
            ..Lists::default()
        },
    );
    assert_eq!(placed(&s), [(Class::Conflicts, three.id().as_str())]);
    assert_ne!(three.id(), id);
    let Rests::Conflict(sides) = &s.placed[0].rests else {
        panic!("a conflict")
    };
    let mut same = [cove.fact.id(), third.fact.id()];
    same.sort();
    assert_eq!(
        sides.iter().map(|a| a.fact.id()).collect::<Vec<_>>(),
        [same[0].clone(), same[1].clone(), elm.fact.id()]
    );
    assert!(s.placed[0]
        .entry
        .starts_with("conflict Robin lives-in 3\nvalue Cove\n"));
    // Fewer than two values, or sides about different things, are no
    // conflict, and hold no fact back.
    for sides in [
        vec![],
        vec![&cove],
        vec![&cove, &third],
        vec![&cove, &visits],
        vec![&cove, &elm, &visits],
    ] {
        let none = conflict(&sides);
        assert_eq!(none.about(), None);
        let lists = Lists {
            conflicts: vec![none.clone()],
            lasting: vec![cove.clone()],
            ..Lists::default()
        };
        let s = set(&w, 10_000, &lists);
        assert_eq!(placed(&s), [(Class::Lasting, cove.fact.id().as_str())]);
        assert_eq!(why(&s, Class::Conflicts, &none.id()), ["not-a-conflict"]);
    }
    assert_eq!(open.about(), Some(("Robin", "lives-in")));
    // Conflicts are in order of subject, then predicate, whatever order
    // they are listed in and whatever their ids.
    let mut pairs = Vec::new();
    for (n, (one, other)) in [
        ("Lark lives in Dell.", "Lark lives in Cove."),
        ("Lark visits Dell.", "Lark visits Cove."),
        (COVE, ELM),
        ("Wren lives in Dell.", "Wren lives in Cove."),
        ("Wren visits Dell.", "Wren visits Cove."),
    ]
    .into_iter()
    .enumerate()
    {
        if n != 2 {
            w.events(chat(&format!("one-{n}"), "tell me", one));
            w.events(chat(&format!("other-{n}"), "tell me", other));
        }
        pairs.push(conflict(&[&said(&w, one), &said(&w, other)]));
    }
    let ids: Vec<String> = pairs.iter().map(Conflict::id).collect();
    let mut by_id = ids.clone();
    by_id.sort();
    assert_ne!(by_id, ids);
    let mut turned = pairs.clone();
    turned.reverse();
    let mut mixed = pairs.clone();
    mixed.swap(0, 3);
    mixed.swap(1, 4);
    for conflicts in [pairs.clone(), turned, mixed] {
        let s = set(
            &w,
            10_000,
            &Lists {
                conflicts,
                ..Lists::default()
            },
        );
        let keys: Vec<&str> = s.placed.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(keys, ids);
        assert!(s.left_out.is_empty());
    }
}

#[test]
fn a_fact_is_placed_once() {
    let again = "Robin visits Élan. So it goes.";
    let says = "Robin visits Élan.";
    let mut w = World::graded(mid_chat("where", says));
    w.events(chat("b", "and now", again));
    let (first, second) = (said(&w, says), said(&w, again));
    let (first_id, second_id) = (first.fact.id(), second.fact.id());
    assert_ne!(first_id, second_id);
    // Listed by two classes, it is the first one's.
    let lists = Lists {
        lasting: vec![first.clone()],
        project: vec![first.clone()],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &lists);
    assert_eq!(placed(&s), [(Class::Lasting, first_id.as_str())]);
    assert_eq!(
        left(&s),
        [(Class::Project, first_id.as_str(), vec!["repeated"], None)]
    );
    // Listed twice by one class, it is placed once.
    let s = set(&w, 10_000, &Lists::project(&[&first, &first]));
    assert_eq!(placed(&s), [(Class::Project, first_id.as_str())]);
    assert_eq!(
        left(&s),
        [(Class::Project, first_id.as_str(), vec!["repeated"], None)]
    );
    // Two records that say the same thing are two facts. The one placed
    // first says it, and the other is named.
    assert_eq!(
        (first.grade, second.grade),
        (Grade::Established, Grade::Thin)
    );
    for order in [[&first, &second], [&second, &first]] {
        let s = set(&w, 10_000, &Lists::lasting(&order));
        assert_eq!(placed(&s), [(Class::Lasting, first_id.as_str())]);
        assert_eq!(why(&s, Class::Lasting, &second_id), ["said-already"]);
    }
    let across = Lists {
        lasting: vec![second.clone()],
        project: vec![first.clone()],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &across);
    assert_eq!(placed(&s), [(Class::Lasting, second_id.as_str())]);
    assert_eq!(why(&s, Class::Project, &first_id), ["said-already"]);
    // A model's proposal of a fact plain code also read: plain code's
    // copy is the one placed, at the record's own grade. Alone, the
    // model's is placed, marked and at most Thin.
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let proposed = check(&first.fact, Proposer::Model, &PREDICATES, &from)
        .unwrap()
        .unwrap();
    assert_eq!(proposed.grade, Grade::Thin);
    for order in [[&first, &proposed], [&proposed, &first]] {
        let s = set(&w, 10_000, &Lists::lasting(&order));
        assert_eq!(placed(&s), [(Class::Lasting, first_id.as_str())]);
        assert!(s.placed[0].entry.contains("\ngrade established by code\n"));
        assert_eq!(why(&s, Class::Lasting, &first_id), ["repeated"]);
    }
    let s = set(&w, 10_000, &Lists::lasting(&[&proposed]));
    assert!(s.placed[0].entry.contains("\ngrade thin by model\n"));
    // A grade the list gave is not taken on trust: the fact is checked
    // again, and stands as its record does now.
    let mut claimed = proposed.clone();
    claimed.grade = Grade::Durable;
    let s = set(&w, 10_000, &Lists::lasting(&[&claimed]));
    assert!(s.placed[0].entry.contains("\ngrade thin by model\n"));
}

#[test]
fn a_fact_that_does_not_pass_the_check_is_left_out_with_its_reasons() {
    let w = World::of(chat("a", "born", BORN));
    let born = said(&w, BORN);
    // A changed span, a changed value and another list are each refused
    // as E52-T02's check refuses them.
    let mut wrong_hash = born.clone();
    wrong_hash.fact.rests_on[0].value.hash = content_hash(b"changed");
    let mut wrong_value = born.clone();
    wrong_value.fact.value = "Nar Harbour East".into();
    let mut wrong_list = born.clone();
    wrong_list.fact.predicates = "another-list/0".into();
    for (fact, reasons) in [
        (&wrong_hash, vec!["hash-differs"]),
        (&wrong_value, vec!["value-differs"]),
        (&wrong_list, vec!["unknown-list"]),
    ] {
        for lists in [Lists::lasting(&[fact]), Lists::project(&[fact])] {
            let s = set(&w, 10_000, &lists);
            assert!(s.placed.is_empty());
            assert_eq!(s.left_out.len(), 1);
            assert_eq!(s.left_out[0].why, reasons);
        }
    }
    // A reply never displayed is Collapsed, and so is a fact on it:
    // recall would not serve the record, and no class shows the fact.
    let w = World::of(vec![
        HookEvent::PromptSubmitted(turn("a", "t1", "born")),
        HookEvent::ReplyStopped(turn("a", "t1", BORN)),
        end("a"),
    ]);
    let unseen = said(&w, BORN);
    assert_eq!(unseen.grade, Grade::Collapsed);
    let id = unseen.fact.id();
    for (class, lists) in [
        (Class::Lasting, Lists::lasting(&[&unseen])),
        (Class::Project, Lists::project(&[&unseen])),
    ] {
        let s = set(&w, 10_000, &lists);
        assert!(s.placed.is_empty());
        assert_eq!(left(&s), [(class, id.as_str(), vec!["collapsed"], None)]);
    }
}

#[test]
fn every_item_rests_on_records_of_the_scope_asked() {
    let away = "Lark lives in Dell.";
    let mut w = World::of(chat("a", "born", BORN));
    w.events_in(ELSEWHERE, chat("z", "where", away));
    w.events_in(ELSEWHERE, chat("y", "where", "Lark lives in Cove."));
    let (born, lark) = (said(&w, BORN), said(&w, away));
    let other = said(&w, "Lark lives in Cove.");
    let elsewhere = caller(ELSEWHERE).read_scope();
    assert_ne!(elsewhere, here());
    // The project's facts are read from the records of the scope asked.
    assert_eq!(facts_in(&w, &here()), std::slice::from_ref(&born));
    assert_eq!(facts_in(&w, &elsewhere), [lark.clone(), other.clone()]);
    // Listed all the same, a fact, a conflict and a hit of another scope
    // are left out of every class, and none of their words are shown.
    let record = w.reply(away);
    let open = conflict(&[&lark, &other]);
    let lists = Lists {
        conflicts: vec![open.clone()],
        lasting: vec![born.clone()],
        hits: vec![named(&record), named(&w.reply(BORN))],
        ..Lists::default()
    };
    let s = set(&w, 10_000, &lists);
    assert_eq!(
        s.placed.iter().map(|i| i.class).collect::<Vec<_>>(),
        [Class::Lasting, Class::Hits]
    );
    assert_eq!(why(&s, Class::Conflicts, &open.id()), ["out-of-scope"]);
    assert_eq!(why(&s, Class::Hits, record.as_str()), ["out-of-scope"]);
    assert!(!s.text().contains("Lark"));
    for (class, lists) in [
        (Class::Lasting, Lists::lasting(&[&lark])),
        (Class::Project, Lists::project(&[&lark])),
    ] {
        let s = set(&w, 10_000, &lists);
        assert!(s.placed.is_empty());
        assert_eq!(
            left(&s),
            [(class, lark.fact.id().as_str(), vec!["out-of-scope"], None)]
        );
    }
    // Asked for the other scope, they are placed and the first is not.
    let mut there = asked(10_000);
    there.scope = elsewhere.clone();
    let all = Lists {
        lasting: vec![born.clone(), lark.clone()],
        hits: vec![named(&record), named(&w.reply(BORN))],
        ..Lists::default()
    };
    let s = assembled(&w, &there, &SHARES, &all, None, None).unwrap();
    assert_eq!(
        placed(&s),
        [
            (Class::Lasting, lark.fact.id().as_str()),
            (Class::Hits, record.as_str())
        ]
    );
    assert!(s
        .text()
        .contains(&format!("\nscope claude-code {ELSEWHERE}\n")));
    assert!(!s.shown().contains("Wren"));
    // A scope's client is part of it.
    let mut another = asked(10_000);
    another.scope.client = "cursor".into();
    let s = assembled(&w, &another, &SHARES, &all, None, None).unwrap();
    assert!(s.placed.is_empty());
    assert_eq!(s.left_out.len(), 4);
}

#[test]
fn a_project_fact_is_current_while_recall_would_serve_its_records() {
    let mut w = World::graded(mid_chat("born", BORN));
    w.events(chat("b", "work", WORKS));
    let (born, works) = (said(&w, BORN), said(&w, WORKS));
    assert_eq!((born.grade, works.grade), (Grade::Established, Grade::Thin));
    let (born_id, works_id) = (born.fact.id(), works.fact.id());
    let both = [&born, &works];
    // In the period written, both are current.
    let s = set_at(&w, NOW, &Lists::project(&both));
    assert_eq!(s.placed.len(), 2);
    // A period on, the Thin record has rolled off, as recall has it, and
    // its fact goes with it. The Established one is still served.
    let s = set_at(&w, Period(NOW.0 + 1), &Lists::project(&both));
    assert_eq!(placed(&s), [(Class::Project, born_id.as_str())]);
    assert_eq!(why(&s, Class::Project, &works_id), ["rolled-off"]);
    assert!(s.text().contains(&format!("\nperiod {}\n", NOW.0 + 1)));
    // After three fade ticks, 21 periods on, the Established one is
    // faded.
    let s = set_at(&w, Period(NOW.0 + 20), &Lists::project(&both));
    assert_eq!(placed(&s), [(Class::Project, born_id.as_str())]);
    let s = set_at(&w, Period(NOW.0 + 21), &Lists::project(&both));
    assert!(s.placed.is_empty());
    assert_eq!(why(&s, Class::Project, &born_id), ["faded"]);
    // Asked of a period before a record was written, its fact is not
    // current either.
    let s = set_at(&w, Period(NOW.0 - 1), &Lists::project(&both));
    assert!(s.placed.is_empty());
    assert_eq!(why(&s, Class::Project, &born_id), ["written-later"]);
    assert_eq!(why(&s, Class::Project, &works_id), ["written-later"]);
    // Age leaves a lasting fact where it is: which facts last is the
    // lasting policy's to say, and it gave these.
    for now in [NOW.0 + 1, NOW.0 + 21, NOW.0 + 400] {
        let s = set_at(&w, Period(now), &Lists::lasting(&both));
        assert_eq!(s.placed.len(), 2, "{now}");
    }
    // And an open conflict.
    w.events(chat("c", "where", COVE));
    w.events(chat("d", "where", ELM));
    let open = Lists::conflict(&[&said(&w, COVE), &said(&w, ELM)]);
    assert_eq!(set_at(&w, Period(NOW.0 + 400), &open).placed.len(), 1);
}

/// A fact as plain code's check accepts it, resting on the first record
/// of each fact given.
fn resting_on(w: &World, parts: &[&Accepted]) -> Accepted {
    let mut fact = parts[0].fact.clone();
    fact.rests_on = parts.iter().map(|p| p.fact.rests_on[0].clone()).collect();
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    check(&fact, Proposer::Code, &PREDICATES, &from)
        .unwrap()
        .unwrap()
}

#[test]
fn a_fact_on_two_records_names_both_and_needs_both() {
    let says = "Robin visits Élan.";
    let again = "Robin visits Élan. So it goes.";
    let mut w = World::of(chat("a", "where", says));
    w.events(chat("b", "and now", again));
    let (one, two) = (said(&w, says), said(&w, again));
    let both = resting_on(&w, &[&one, &two]);
    let turned = resting_on(&w, &[&two, &one]);
    assert_eq!(both.fact.id(), turned.fact.id());
    assert_ne!(both.fact.rests_on, turned.fact.rests_on);
    // Its entry names both records, in record order whichever way the
    // fact lists them, and it costs what both lines cost.
    let mut records = vec![w.reply(says), w.reply(again)];
    records.sort();
    let s = set(&w, 10_000, &Lists::lasting(&[&both]));
    assert_eq!(s.placed[0].records(), records);
    let lines: Vec<&str> = s.placed[0].entry.lines().collect();
    assert_eq!(lines.len(), 4);
    assert_eq!(
        lines[..2],
        ["lasting Robin visits Élan", "grade thin by code"]
    );
    for (line, record) in lines[2..].iter().zip(&records) {
        assert!(
            line.starts_with(&format!("source {record} 0 0 19 ")),
            "{line}"
        );
    }
    assert_eq!(
        set(&w, 10_000, &Lists::lasting(&[&turned])).shown(),
        s.shown()
    );
    let single = set(&w, 10_000, &Lists::lasting(&[&one]));
    assert!(s.spent() > single.spent() + 60);
    // As the project's, it is current while recall would serve both, and
    // a reason both records give is given once.
    assert_eq!(set_at(&w, NOW, &Lists::project(&[&both])).placed.len(), 1);
    let s = set_at(&w, Period(NOW.0 + 1), &Lists::project(&[&both]));
    assert_eq!(why(&s, Class::Project, &both.fact.id()), ["rolled-off"]);
    // One clean record does not make up for a tainted one.
    let second = w.reply(again);
    flag(&mut w, "b", &second);
    let s = set(&w, 10_000, &Lists::lasting(&[&both]));
    assert!(s.placed.is_empty());
    assert_eq!(why(&s, Class::Lasting, &both.fact.id()), ["tainted"]);
    assert_eq!(set(&w, 10_000, &Lists::lasting(&[&one])).placed.len(), 1);
    let first = w.reply(says);
    flag(&mut w, "a", &first);
    let s = set(&w, 10_000, &Lists::lasting(&[&both]));
    assert_eq!(why(&s, Class::Lasting, &both.fact.id()), ["tainted"]);

    // Nor one record of the scope asked for one outside it.
    let away = "Robin visits Élan. Or so they say.";
    let mut w = World::of(chat("a", "where", says));
    w.events_in(ELSEWHERE, chat("z", "there", away));
    let mixed = resting_on(&w, &[&said(&w, says), &said(&w, away)]);
    assert_eq!(mixed.cited.len(), 2);
    for lists in [Lists::lasting(&[&mixed]), Lists::project(&[&mixed])] {
        let s = set(&w, 10_000, &lists);
        assert!(s.placed.is_empty());
        assert_eq!(s.left_out[0].why, ["out-of-scope"]);
    }
}

/// The vault's text, without one record's.
struct Without<'v>(Texts<'v>, RecordId);

impl TextSource for Without<'_> {
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        if *record == self.1 {
            return Ok(None);
        }
        self.0.parts(record)
    }
}

#[test]
fn hits_keep_recalls_order_and_each_is_checked_again() {
    let mut w = World::of(chat("a", "what to pack", KETTLE));
    w.events(chat("b", "and where", "The kettle is by the door."));
    w.events(chat("c", "and here", "No kettle here; a pot."));
    let found = hits(&w, "kettle");
    assert_eq!(found.len(), 3);
    let ids: Vec<&RecordId> = found.iter().map(|h| &h.record).collect();
    // Recall's order is kept, whichever it is.
    for order in [[0, 1, 2], [2, 0, 1], [1, 2, 0]] {
        let lists = Lists::hits(&order.map(|n| ids[n]));
        let s = set(&w, 10_000, &lists);
        assert_eq!(placed(&s), order.map(|n| (Class::Hits, ids[n].as_str())));
    }
    // A record named twice is placed once.
    let s = set(&w, 10_000, &Lists::hits(&[ids[1], ids[0], ids[1]]));
    assert_eq!(
        placed(&s),
        [
            (Class::Hits, ids[1].as_str()),
            (Class::Hits, ids[0].as_str())
        ]
    );
    assert_eq!(
        left(&s),
        [(Class::Hits, ids[1].as_str(), vec!["repeated"], None)]
    );
    // A record the fold does not hold, such as a prompt or an id no one
    // wrote, is no hit.
    let prompt = w.prompt("what to pack");
    let unknown = RecordId::parse(&content_hash(b"no such record")).unwrap();
    let s = set(&w, 10_000, &Lists::hits(&[&prompt, &unknown, ids[0]]));
    assert_eq!(placed(&s), [(Class::Hits, ids[0].as_str())]);
    assert_eq!(why(&s, Class::Hits, prompt.as_str()), ["unknown-record"]);
    assert_eq!(why(&s, Class::Hits, unknown.as_str()), ["unknown-record"]);
    // A record with no text to show is none either.
    let hidden = Without(Texts(w.vault()), ids[2].clone());
    let lists = Lists::hits(&[ids[2], ids[0]]);
    let s = assembled(&w, &asked(10_000), &SHARES, &lists, Some(&hidden), None).unwrap();
    assert_eq!(placed(&s), [(Class::Hits, ids[0].as_str())]);
    assert_eq!(why(&s, Class::Hits, ids[2].as_str()), ["no-text"]);
    // A hit and a fact may rest on one record: the fact is the statement,
    // the hit the whole reply.
    let lists = Lists {
        project: facts_in(&w, &here()),
        hits: found.clone(),
        ..Lists::default()
    };
    let s = set(&w, 10_000, &lists);
    assert_eq!(s.placed.len(), 4);
    assert_eq!(s.placed[0].records(), [w.reply(KETTLE)]);
    assert!(s.left_out.is_empty());
}

#[test]
fn an_index_behind_the_fold_is_refused() {
    let w = full();
    let lists = full_lists(&w);
    let behind = ExactIndex::new(w.vault().term_key());
    assert_ne!(behind.seq(), w.state.head());
    let texts = Texts(w.vault());
    let from = Reads {
        state: &w.state,
        index: &behind,
        texts: &texts,
        verify: w.vault(),
        list: &PREDICATES,
    };
    assert_eq!(
        assemble(&asked(100), &SHARES, &lists.given(), &from),
        Err(RecallError::NotInStep)
    );
    assert_eq!(project_facts(&here(), &from), Err(RecallError::NotInStep));
}

/// Every file under a folder, by its path, with its bytes.
fn files(folder: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.insert(path.clone(), std::fs::read(&path).unwrap());
        }
    }
}

#[test]
fn assembling_changes_no_stored_byte() {
    let mut w = full();
    let mut lists = full_lists(&w);
    lists.hits.push(named(&w.reply(BORN)));
    let flagged = w.reply(BORN);
    flag(&mut w, "c", &flagged);
    let withdrawn = w.reply(ELM);
    w.act(&withdrawn, ActKind::Withdraw).unwrap();
    let gone = w.reply(WORKS);
    w.erase(&gone);
    w.events_in(ELSEWHERE, chat("z", "where", "Lark lives in Dell."));
    lists.lasting.push(said(&w, "Lark lives in Dell."));
    let stored = |w: &World| {
        let mut held = BTreeMap::new();
        files(w.folder(), &mut held);
        (held, w.vault().facts().upto(Seq(u64::MAX)).to_vec())
    };
    let before = stored(&w);
    assert!(before.0.len() > 1 && before.1.len() > 10);
    let head = w.state.head();
    // Sets with items placed, left out for each reason and left out for
    // room, and the project's facts read again.
    let mut placed_items = 0;
    let mut left_items = 0;
    for budget in [0, 50, 150, 10_000] {
        let s = set(&w, budget, &lists);
        let _ = (s.text(), s.shown(), s.spent());
        placed_items += s.placed.len();
        left_items += s.left_out.len();
    }
    assert!(placed_items >= 3 && left_items >= 20);
    let s = set(&w, 10_000, &lists);
    let reasons: Vec<&str> = s.left_out.iter().flat_map(|l| l.why.clone()).collect();
    for reason in ["erased", "tainted", "withdrawn", "out-of-scope"] {
        assert!(reasons.contains(&reason), "{reason}");
    }
    assert_eq!(facts_in(&w, &here()).len(), 2);
    let _ = set_at(&w, Period(NOW.0 + 30), &lists);
    // Every file of the vault's folder holds the bytes it held, none is
    // new or gone, and the log holds the same items.
    let after = stored(&w);
    assert_eq!(
        after.0.keys().collect::<Vec<_>>(),
        before.0.keys().collect::<Vec<_>>()
    );
    assert!(after == before);
    assert_eq!(w.state.head(), head);
}
