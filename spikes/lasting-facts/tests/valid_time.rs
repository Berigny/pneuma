//! E52-T03's cases (RULE-52-03): each chat is written through the capturer
//! into a vault in a throwaway folder and folded from the log, each claim
//! is read from the stored text against that fold, and each question is
//! answered by the candidate rule set on the rule engine as shipped. The
//! dated cases of Epic 58's finding 03 are here, read from the sources
//! with no grammar held in the test. Every word is made up.

// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions.
#![allow(clippy::unwrap_used)]

mod harness;

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use pneuma_capture::{Act, ActKind, Flag, HookEvent};
use pneuma_lasting_facts::derived::{
    check, derive, Accepted, Fact, Predicates, Proposer, Sources, Why, PREDICATES,
};
use pneuma_lasting_facts::prompt_pairs::PromptIndex;
use pneuma_lasting_facts::valid_time::{
    candidate, load, read, resolve, Claim, Dated, Failed, Known, Outcome, Question, Resolution,
    Says, ANSWER, DATED, LAST_DAY, RULES, RULES_ID, SHAPE,
};
use pneuma_profile::{FactLog, RecordId, Seq};
use pneuma_recall::ExactIndex;
use pneuma_rules::{compile, Compiled, Fate, RuleKind};
use pneuma_state::State;
use pneuma_vault::content_hash;

use harness::*;

const FIRST: &str = "From day 2, Robin visits Élan.";
const NEXT: &str = "From day 7, Robin visits Cove.";
const RIVAL: &str = "From day 2, Robin visits Bay.";
const BACK: &str = "Retracted: From day 2, Robin visits Élan.";
const PLAIN: &str = "Robin visits Élan.";

fn rules() -> Compiled {
    candidate().unwrap()
}

/// Every record of the log, in log order.
fn records(w: &World) -> Vec<RecordId> {
    let all = w.vault().facts().upto(Seq(u64::MAX));
    all.iter().map(|i| i.id.clone()).collect()
}

/// What the log says, read against a fold.
fn known_in(w: &World, state: &State, list: &Dated) -> Known {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: state,
        texts: &texts,
        verify: w.vault(),
    };
    Known::read(&records(w), list, &from).unwrap()
}

/// What the log says, read against the world's fold as it stands.
fn known(w: &World) -> Known {
    known_in(w, &w.state, &DATED)
}

/// The claims one reply makes.
fn claims(w: &World, text: &str) -> Vec<Claim> {
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    read(&w.reply(text), &DATED, &from).unwrap()
}

/// The claims of a reply that is the only thing a chat says.
fn said(text: &str) -> Vec<Claim> {
    claims(&World::of(chat("a", "where", text)), text)
}

/// The answer for a day, as known at a log position.
fn answer(w: &World, day: u64, at: Seq) -> Resolution {
    resolve(&known(w), Question { day, known: at }, &rules()).unwrap()
}

/// The answer for a day, with everything known.
fn today(w: &World, day: u64) -> Resolution {
    answer(w, day, w.state.head())
}

/// Where Robin visits, in an answer.
fn visits(r: &Resolution) -> Outcome {
    r.topic("Robin", "visits")
        .map_or(Outcome::Nothing, |t| t.outcome.clone())
}

fn held(value: &str) -> Outcome {
    Outcome::Held(value.to_string())
}

fn undecided(values: &[&str]) -> Outcome {
    Outcome::Undecided(values.iter().map(|v| v.to_string()).collect())
}

/// What the rules did with the claim of Robin's visits that gives this
/// value from this day: its fate and what decided it.
fn fate(r: &Resolution, value: &str, from: Option<u64>) -> (Fate, Vec<String>) {
    let topic = r.topic("Robin", "visits").unwrap();
    let mut found = topic
        .claims
        .iter()
        .filter(|j| j.claim.fact.value == value && j.claim.from == from);
    let one = found.next().unwrap();
    assert!(found.next().is_none(), "{value}: more than one");
    (one.fate, one.by.clone())
}

fn by(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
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

/// The person's act on a record, in the record's own chat.
fn act(w: &mut World, chat: &str, record: &RecordId, kind: ActKind) {
    let event = format!("{}-{}", kind.name(), w.state.head().0).into_bytes();
    let record = record.clone();
    w.capture(HERE, |c| {
        c.on_event(HookEvent::ActTaken(Act {
            session: session(chat),
            event,
            act: kind,
            record,
            with: Vec::new(),
        }))
        .unwrap();
    });
}

// -- The candidate rule set

#[test]
fn the_candidate_rule_set_is_outside_the_shipped_ones() {
    let set = rules();
    assert_eq!(set.id(), RULES_ID);
    assert_eq!(set.id(), "pneuma-rules-valid-time-candidate/0");
    assert_eq!(set.rule_set().engine(), "pneuma-reason/0");
    // It is no shipped set: the table the app loads names neither its
    // name, its id nor its hash, and none of the shipped texts is its
    // text.
    for (name, id, hash) in pneuma_decide::SHIPPED {
        assert!(!name.contains("valid-time") && id != set.id() && hash != set.hash());
    }
    assert!(pneuma_decide::TEXTS.iter().all(|text| *text != RULES));
    let shipped = pneuma_decide::shipped().unwrap();
    assert!(shipped.sets().iter().all(|s| s.id() != set.id()));
    // Default rules, overturn conditions, one conflict and one outranking
    // pair, and nothing else: no fixed rule and no parameter.
    let rs = set.rule_set();
    let ids = |all: Vec<&str>| all.join(" ");
    assert_eq!(
        ids(rs.rules().iter().map(|r| r.id.as_str()).collect()),
        "later-replaces by-dated by-undated"
    );
    assert!(rs.rules().iter().all(|r| r.kind == RuleKind::Default));
    assert_eq!(
        ids(rs.overturns().iter().map(|o| o.id.as_str()).collect()),
        "not-yet taken-back replaced"
    );
    assert_eq!(rs.conflicts().len(), 1);
    assert_eq!(rs.outranks().len(), 1);
    assert!(set.outranks("by-dated", "by-undated"));
    assert!(rs.params().is_empty() && rs.enums().is_empty());
    // Every fact plain code writes is a checked one, and none is a
    // model's to write.
    for p in rs.predicates().values() {
        assert!(!p.model_writable, "{}", p.name);
    }
    // The same text loads to the same hash, and a text the checker
    // refuses does not load.
    assert_eq!(load(RULES).unwrap().hash(), set.hash());
    let fixed = RULES.replacen("kind = \"default\"", "kind = \"fixed\"", 1);
    assert_eq!(
        load(&fixed).unwrap_err(),
        [
            "overturn-on-fixed overturn:not-yet",
            "overturn-on-fixed overturn:taken-back"
        ]
    );
    assert_eq!(
        load("id = 3").unwrap_err(),
        ["missing-member", "wrong-type"]
    );
    assert_eq!(load("id = ").unwrap_err(), ["not-toml"]);
}

// -- Reading a dated statement

#[test]
fn a_dated_claim_names_its_day_and_the_exact_bytes_it_rests_on() {
    let w = World::of(chat("a", "where", FIRST));
    let record = w.reply(FIRST);
    let [claim] = claims(&w, FIRST).try_into().unwrap();
    assert_eq!((claim.says, claim.from), (Says::Holds, Some(2)));
    let f = &claim.fact;
    assert_eq!(
        (f.subject.as_str(), f.predicate.as_str(), f.value.as_str()),
        ("Robin", "visits", "Élan")
    );
    // It is under this module's list, a version of its own over
    // E52-T02's, and E52-T02's check does not take it for one of its own.
    assert_eq!(f.predicates, "lasting-facts-dated/0");
    assert_eq!(DATED.base, PREDICATES);
    assert!(DATED.well_formed());
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let refused = check(f, Proposer::Code, &PREDICATES, &from).unwrap();
    assert_eq!(refused.unwrap_err()[0].why.name(), "unknown-list");
    // The statement runs from the lead's first byte to the full stop, and
    // each span is a byte range of the stored text with its hash.
    let [c] = f.rests_on.as_slice() else {
        panic!("one citation")
    };
    assert_eq!((&c.record, c.part), (&record, 0));
    let day = claim.day.as_ref().unwrap();
    let bytes = FIRST.as_bytes();
    for (span, words) in [
        (&c.statement, FIRST),
        (day, "2"),
        (&c.subject, "Robin"),
        (&c.value, "Élan"),
    ] {
        assert_eq!(&bytes[span.start..span.end], words.as_bytes());
        assert_eq!(span.hash, content_hash(words.as_bytes()));
    }
    assert_eq!((day.start, day.end), (9, 10));
    assert_eq!((c.value.start, c.value.end), (25, 30));
    // Plain code read it, it is known from its record's seq, and it
    // stands as its record does.
    let view = w.state.record(&record).unwrap();
    assert_eq!(
        (claim.by, claim.known, claim.grade),
        (Proposer::Code, view.seq, view.graded.grade)
    );
    // A claim has one text and one id.
    let text = claim.text();
    assert!(text.starts_with(&format!(
        "{SHAPE}\nsays holds\nfrom 2 9 10 {}\nderived-fact/0\npredicates {}\n",
        content_hash(b"2"),
        DATED.version
    )));
    assert_eq!(claim.id(), content_hash(text.as_bytes()));
    assert_eq!(claims(&w, FIRST), [claim]);
}

#[test]
fn a_lead_is_read_only_at_the_start_of_a_statement_e52_t02_reads() {
    // Each of these gives no claim at all: a denial, a quotation, a
    // correction in the same reply, the same thing said twice in one
    // reply, and a lead that is not written as the list writes it.
    for text in [
        "From day 2, Robin never visits Élan.",
        "Wren said, “From day 2, Robin visits Élan.”",
        "Wren doubts that From day 2, Robin visits Élan.",
        "From day 2, Robin visits Élan. Correction: Robin visits Cove.",
        "From day 2, Robin visits Élan. From day 7, Robin visits Cove.",
        "Retracted: From day 2, Robin visits Élan. From day 2, Robin visits Cove.",
        "From day 2, Robin visits Élan?",
        "From day 02, Robin visits Élan.",
        "From day 2,  Robin visits Élan.",
        "From day 2,Robin visits Élan.",
        "From day 2, \nRobin visits.",
        "from day 2, Robin visits Élan.",
        "From day two, Robin visits Élan.",
        "From day -2, Robin visits Élan.",
        "From day 18446744073709551616, Robin visits Élan.",
        "From day 2, From day 3, Robin visits Élan.",
        "Maybe From day 2, Robin visits Élan.",
        "Fine.From day 2, Robin visits Élan.",
        "Retracted: Retracted: Robin visits Élan.",
        "From day 2, Retracted: Robin visits Élan.",
        "retracted: Robin visits Élan.",
    ] {
        assert_eq!(said(text), [], "{text}");
    }
    // Each of these gives the claims listed: what it does, its day, its
    // subject and its value.
    let read = |text: &str| -> BTreeSet<(Says, Option<u64>, String, String)> {
        said(text)
            .into_iter()
            .map(|c| (c.says, c.from, c.fact.subject, c.fact.value))
            .collect()
    };
    let one = |says, from, subject: &str, value: &str| {
        BTreeSet::from([(says, from, subject.to_string(), value.to_string())])
    };
    use Says::{Holds, TakesBack};
    assert_eq!(read(FIRST), one(Holds, Some(2), "Robin", "Élan"));
    assert_eq!(
        read("Well. From day 0, Robin visits Élan. So it goes."),
        one(Holds, Some(0), "Robin", "Élan")
    );
    assert_eq!(
        read("Noted\nFrom day 18446744073709551615, Robin visits Élan."),
        one(Holds, Some(u64::MAX), "Robin", "Élan")
    );
    // Asked about the last day, every dated claim has started.
    let last = "From day 18446744073709551615, Robin visits Élan.";
    let w = World::of(chat("a", "where", last));
    assert_eq!(visits(&today(&w, LAST_DAY)), held("Élan"));
    assert_eq!(today(&w, LAST_DAY).current("Robin", "visits"), Some("Élan"));
    assert_eq!(visits(&today(&w, LAST_DAY - 1)), Outcome::Nothing);
    assert_eq!(read(PLAIN), one(Holds, None, "Robin", "Élan"));
    assert_eq!(read(BACK), one(TakesBack, Some(2), "Robin", "Élan"));
    assert_eq!(
        read("Retracted: Robin visits Élan."),
        one(TakesBack, None, "Robin", "Élan")
    );
    // One reply may say several things, each once.
    let mut several = one(Holds, None, "Wren", "Elm");
    several.extend(one(Holds, Some(2), "Robin", "Élan"));
    several.extend(one(TakesBack, Some(4), "Wren", "Cove"));
    assert_eq!(
        read("Wren visits Elm. From day 2, Robin visits Élan. Retracted: From day 4, Wren leaves Cove."),
        several
    );
    let text = "Wren visits Elm. From day 2, Robin visits Élan. Retracted: From day 4, Wren leaves Cove. \
                From day 3, Wren works at Bay. Retracted: Robin lives in Cove. From day 1, Robin leaves Elm.";
    let ids: Vec<String> = said(text).iter().map(Claim::id).collect();
    assert_eq!(ids.len(), 6);
    assert!(ids.is_sorted());
    // A retraction's day is where its digits are, after both leads, and
    // its text says what it does.
    let [back] = said(BACK).try_into().unwrap();
    let day = back.day.as_ref().unwrap();
    assert_eq!((day.start, day.end, &BACK[20..21]), (20, 21, "2"));
    assert_eq!(day.hash, content_hash(b"2"));
    let [c] = back.fact.rests_on.as_slice() else {
        panic!("one citation")
    };
    assert_eq!((c.statement.start, c.statement.end), (0, BACK.len()));
    assert!(back
        .text()
        .starts_with(&format!("{SHAPE}\nsays takes-back\nfrom 2 20 21 ")));
    // A line break after the lead ends the statement there, so the next
    // line is a statement with no lead, as E52-T02 reads it.
    assert_eq!(
        read("From day 2, \nRobin visits Élan."),
        one(Holds, None, "Robin", "Élan")
    );
}

#[test]
fn a_statement_with_no_lead_is_e52_t02s_fact_as_it_is() {
    // Whatever else the reply holds, the claims that name no day are
    // exactly the facts E52-T02 derives, and each keeps its fact.
    for text in [
        PLAIN,
        "Wren visits Elm. From day 2, Robin visits Élan.",
        "Robin visits Élan. From day 7, Robin visits Cove.",
        "Robin visits Élan. Robin visits Cove.",
        "I live in Nar Harbour. Retracted: Wren leaves Cove.",
        "2 visits Élan. From day 2, Robin visits Cove.",
    ] {
        let w = World::of(chat("a", "where", text));
        let texts = Texts(w.vault());
        let from = Sources {
            standing: &w.state,
            texts: &texts,
            verify: w.vault(),
        };
        let derived: BTreeSet<Fact> = derive(&w.reply(text), &PREDICATES, &from)
            .unwrap()
            .into_iter()
            .map(|a| a.fact)
            .collect();
        let plain: BTreeSet<Fact> = claims(&w, text)
            .into_iter()
            .filter(|c| c.fact.predicates == PREDICATES.version)
            .inspect(|c| assert_eq!((c.says, c.from, &c.day), (Says::Holds, None, &None)))
            .map(|c| c.fact)
            .collect();
        assert_eq!(plain, derived, "{text}");
    }
    // A reply that says where Robin visits twice supports neither
    // statement, with a day or without, as in E52-T02.
    assert_eq!(
        said("Robin visits Élan. From day 7, Robin visits Cove."),
        []
    );
    assert_eq!(said("Robin visits Élan. Robin visits Cove."), []);
}

#[test]
fn a_list_needs_leads_that_end_no_statement() {
    assert!(DATED.well_formed());
    for broken in [
        Dated {
            version: "",
            ..DATED
        },
        Dated {
            from: ("From day. ", ", "),
            ..DATED
        },
        Dated {
            from: ("From day ", ""),
            ..DATED
        },
        Dated {
            from: ("From day 1 or ", ", "),
            ..DATED
        },
        Dated {
            from: (" from day ", ", "),
            ..DATED
        },
        Dated {
            takes_back: "Retracted! ",
            ..DATED
        },
        Dated {
            takes_back: "",
            ..DATED
        },
        Dated {
            base: Predicates {
                version: "",
                ..PREDICATES
            },
            ..DATED
        },
    ] {
        assert!(!broken.well_formed(), "{broken:?}");
        // A list that cannot be used reads no lead.
        let w = World::of(chat("a", "where", FIRST));
        assert_eq!(known_in(&w, &w.state, &broken).claims, []);
    }
    // Another version with other leads reads its own statements, and
    // names its version in each claim.
    let other = Dated {
        version: "lasting-facts-dated/1",
        from: ("Since day ", ": "),
        takes_back: "Withdrawn, ",
        ..DATED
    };
    assert!(other.well_formed());
    let text = "Since day 4: Robin visits Élan. Withdrawn, Wren leaves Cove.";
    let w = World::of(chat("a", "where", text));
    let found = known_in(&w, &w.state, &other);
    assert_eq!(found.list, "lasting-facts-dated/1");
    let [a, b] = found.claims.as_slice() else {
        panic!("two claims")
    };
    let mut read = [(a.says, a.from), (b.says, b.from)];
    read.sort();
    assert_eq!(read, [(Says::Holds, Some(4)), (Says::TakesBack, None)]);
    assert!(found
        .claims
        .iter()
        .all(|c| c.fact.predicates == other.version));
    assert_eq!(known(&w).claims, []);
}

// -- A move

#[test]
fn a_move_keeps_the_older_value_for_the_past() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    // Before the first day nothing held, then Élan, then Cove.
    assert_eq!(visits(&today(&w, 0)), Outcome::Nothing);
    assert_eq!(visits(&today(&w, 1)), Outcome::Nothing);
    for day in 2..=6 {
        assert_eq!(visits(&today(&w, day)), held("Élan"), "day {day}");
    }
    for day in [7, 8, 900, LAST_DAY] {
        assert_eq!(visits(&today(&w, day)), held("Cove"), "day {day}");
    }
    // The rules say why: a claim that has not started is refused by
    // `not-yet` and replaces nothing, and the claim a later one replaces
    // is refused by `replaced`.
    let before = today(&w, 1);
    assert_eq!(
        fate(&before, "Élan", Some(2)),
        (Fate::Overturned, by(&["not-yet"]))
    );
    assert_eq!(
        fate(&before, "Cove", Some(7)),
        (Fate::Overturned, by(&["not-yet"]))
    );
    let early = today(&w, 6);
    assert_eq!(fate(&early, "Élan", Some(2)), (Fate::Held, by(&[])));
    assert_eq!(
        fate(&early, "Cove", Some(7)),
        (Fate::Overturned, by(&["not-yet"]))
    );
    let late = today(&w, 7);
    assert_eq!(
        fate(&late, "Élan", Some(2)),
        (Fate::Overturned, by(&["replaced"]))
    );
    assert_eq!(fate(&late, "Cove", Some(7)), (Fate::Held, by(&[])));
    // What a sibling prototype asks: the current value, and whether a
    // fact is superseded.
    assert_eq!(late.current("Robin", "visits"), Some("Cove"));
    assert_eq!(early.current("Robin", "visits"), Some("Élan"));
    assert_eq!(before.current("Robin", "visits"), None);
    assert_eq!(late.current("Wren", "visits"), None);
    let [old] = claims(&w, FIRST).try_into().unwrap();
    let [new] = claims(&w, NEXT).try_into().unwrap();
    assert!(late.superseded(&old.fact) && !late.is_current(&old.fact));
    assert!(late.is_current(&new.fact) && !late.superseded(&new.fact));
    assert!(early.is_current(&old.fact) && !early.superseded(&old.fact));
    assert!(!early.is_current(&new.fact) && !early.superseded(&new.fact));
    assert!(!before.superseded(&old.fact) && !before.is_current(&old.fact));
    assert!(late.open_conflicts().is_empty());
    // A third value, and the same value said again from a later day.
    w.events(chat("c", "again", "From day 9, Robin visits Élan."));
    assert_eq!(visits(&today(&w, 8)), held("Cove"));
    let last = today(&w, 9);
    assert_eq!(visits(&last), held("Élan"));
    assert_eq!(
        fate(&last, "Élan", Some(2)),
        (Fate::Overturned, by(&["replaced"]))
    );
    assert_eq!(
        fate(&last, "Cove", Some(7)),
        (Fate::Overturned, by(&["replaced"]))
    );
    assert_eq!(fate(&last, "Élan", Some(9)), (Fate::Held, by(&[])));
}

#[test]
fn a_log_position_says_what_was_known_and_never_picks_the_value() {
    // Epic 58's finding 03: with both statements known, day 6 gives Élan
    // and day 7 gives Cove in either capture order. Capture order decides
    // only what was known at the first cut.
    for (first, second, known_early) in [(FIRST, NEXT, "Élan"), (NEXT, FIRST, "Cove")] {
        let mut w = World::of(chat("a", "where", first));
        let early = w.state.head();
        w.events(chat("b", "update", second));
        let now = w.state.head();
        let answers = |w: &World| {
            [
                visits(&answer(w, 7, early)),
                visits(&answer(w, 1, now)),
                visits(&answer(w, 6, now)),
                visits(&answer(w, 7, now)),
            ]
        };
        let expected = [
            held(known_early),
            Outcome::Nothing,
            held("Élan"),
            held("Cove"),
        ];
        assert_eq!(answers(&w), expected);
        // At the first cut the second statement is no claim at all.
        let cut = answer(&w, 7, early);
        assert_eq!(cut.topic("Robin", "visits").unwrap().claims.len(), 1);
        assert_eq!((cut.at.known, cut.read), (early, now));
        // A position before anything was said knows nothing, and one past
        // the log's head answers as the head.
        assert!(answer(&w, 7, Seq(0)).topics.is_empty());
        assert_eq!(
            answer(&w, 7, Seq(u64::MAX)).topics,
            answer(&w, 7, now).topics
        );
        replay(&mut w);
        assert_eq!(w.state.head(), now);
        assert_eq!(answers(&w), expected);
    }
}

// -- A retraction

#[test]
fn a_stated_retraction_is_read_before_and_after_it() {
    let mut w = World::of(chat("a", "where", FIRST));
    let before = w.state.head();
    w.events(chat("b", "sorry", BACK));
    let after = w.state.head();
    // Read as of the position before it, the value holds. Read as of any
    // position from it on, the value is gone from every day.
    for day in [2, 5, LAST_DAY] {
        assert_eq!(visits(&answer(&w, day, before)), held("Élan"));
        assert_eq!(visits(&answer(&w, day, after)), Outcome::Nothing);
    }
    w.events(chat("c", "and", "Wren visits Elm."));
    assert!(w.state.head() > after);
    let now = today(&w, 5);
    assert_eq!(visits(&now), Outcome::Nothing);
    assert_eq!(now.current("Robin", "visits"), None);
    // The rules refuse the claim by `taken-back`, and the answer names
    // the retraction.
    assert_eq!(
        fate(&now, "Élan", Some(2)),
        (Fate::Overturned, by(&["taken-back"]))
    );
    let topic = now.topic("Robin", "visits").unwrap();
    let [back] = topic.retractions.as_slice() else {
        panic!("one retraction")
    };
    assert_eq!((back.says, back.from), (Says::TakesBack, Some(2)));
    assert_eq!(topic.claims[0].taken_back_by, [back.id()]);
    let line = format!(
        "retraction {} from 2 known {} grade {} value Élan\n",
        back.id(),
        back.known,
        back.grade.name()
    );
    assert!(now.text().contains(&line));
    assert!(!answer(&w, 5, before).text().contains("retraction "));
    let [old] = claims(&w, FIRST).try_into().unwrap();
    assert!(!now.is_current(&old.fact) && !now.superseded(&old.fact));
    assert!(now.taken_back(&old.fact) && !answer(&w, 5, before).taken_back(&old.fact));
    // Before it was known, the answer names no retraction.
    let then = answer(&w, 5, before);
    let topic = then.topic("Robin", "visits").unwrap();
    assert!(topic.retractions.is_empty() && topic.claims[0].taken_back_by.is_empty());
    // Rebuilt from the log alone, each answer is the same.
    replay(&mut w);
    assert_eq!(visits(&answer(&w, 5, before)), held("Élan"));
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
}

#[test]
fn a_retraction_takes_back_the_claims_it_names_and_no_other() {
    // It names a subject, a predicate, a value and a day, and takes back
    // the claims that say exactly that.
    for (back, left) in [
        (BACK, Outcome::Nothing),
        ("Retracted: From day 3, Robin visits Élan.", held("Élan")),
        ("Retracted: Robin visits Élan.", held("Élan")),
        ("Retracted: From day 2, Robin visits Cove.", held("Élan")),
        ("Retracted: From day 2, Wren visits Élan.", held("Élan")),
        ("Retracted: From day 2, Robin leaves Élan.", held("Élan")),
    ] {
        let mut w = World::of(chat("a", "where", FIRST));
        w.events(chat("b", "sorry", back));
        assert_eq!(visits(&today(&w, 5)), left, "{back}");
    }
    // One with no day takes back the claim with no day, and leaves a
    // dated one.
    let mut w = World::of(chat("a", "where", PLAIN));
    w.events(chat("b", "update", "From day 7, Robin visits Élan."));
    w.events(chat("c", "sorry", "Retracted: Robin visits Élan."));
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
    let late = today(&w, 7);
    assert_eq!(visits(&late), held("Élan"));
    assert_eq!(
        fate(&late, "Élan", None),
        (Fate::Overturned, by(&["taken-back"]))
    );
    assert_eq!(fate(&late, "Élan", Some(7)), (Fate::Held, by(&[])));
    // It takes back every record's claim of the same thing.
    let again = "So. From day 2, Robin visits Élan.";
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "again", again));
    assert_eq!(
        today(&w, 5).topic("Robin", "visits").unwrap().claims.len(),
        2
    );
    w.events(chat("c", "sorry", BACK));
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
}

#[test]
fn a_change_taken_back_gives_the_older_value_back() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    assert_eq!(visits(&today(&w, 8)), held("Cove"));
    w.events(chat(
        "c",
        "sorry",
        "Retracted: From day 7, Robin visits Cove.",
    ));
    // The claim taken back replaces nothing, so Élan holds on.
    let now = today(&w, 8);
    assert_eq!(visits(&now), held("Élan"));
    assert_eq!(fate(&now, "Élan", Some(2)), (Fate::Held, by(&[])));
    assert_eq!(
        fate(&now, "Cove", Some(7)),
        (Fate::Overturned, by(&["taken-back"]))
    );
    // Taken back and not yet started, both are named.
    let early = today(&w, 3);
    assert_eq!(
        fate(&early, "Cove", Some(7)),
        (Fate::Overturned, by(&["not-yet", "taken-back"]))
    );
}

#[test]
fn a_retraction_holds_whichever_was_captured_first_until_it_is_withdrawn() {
    // The retraction is captured before the claim it names: the value is
    // still taken back once both are known.
    let mut w = World::of(chat("a", "sorry", BACK));
    let first = w.state.head();
    w.events(chat("b", "where", FIRST));
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
    assert_eq!(visits(&answer(&w, 5, first)), Outcome::Nothing);
    let topic = answer(&w, 5, first);
    let topic = topic.topic("Robin", "visits").unwrap();
    assert!(topic.claims.is_empty() && topic.retractions.len() == 1);
    // The retraction is a record too: when the person withdraws it, it
    // supports nothing, and the claim stands again.
    let back = w.reply(BACK);
    act(&mut w, "a", &back, ActKind::Withdraw);
    let now = today(&w, 5);
    assert_eq!(visits(&now), held("Élan"));
    assert!(now.topic("Robin", "visits").unwrap().retractions.is_empty());
    act(&mut w, "a", &back, ActKind::Restore);
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
}

#[test]
fn a_withdrawn_or_erased_source_is_gone_from_every_answer_at_every_position() {
    // Epic 58's finding 03: an answer read as of an earlier position
    // still respects what is withdrawn or erased now.
    let mut w = World::of(chat("a", "where", FIRST));
    let record = w.reply(FIRST);
    let cut = w.state.head();
    let historical = |w: &World| visits(&answer(w, 2, cut));
    assert_eq!(historical(&w), held("Élan"));
    assert!(answer(&w, 2, cut).left_out.is_empty());
    act(&mut w, "a", &record, ActKind::Withdraw);
    assert!(w.state.head() > cut);
    // Its bytes still verify: the person's act is what removes it.
    assert!(pneuma_recall::Verifier::verified(w.vault(), &record).unwrap());
    assert_eq!(historical(&w), Outcome::Nothing);
    assert_eq!(visits(&today(&w, 2)), Outcome::Nothing);
    // The answer holds no claim of it and none of its words, only that
    // the record is left out and why.
    let gone = answer(&w, 2, cut);
    assert!(gone.topics.is_empty() && !gone.text().contains("Élan"));
    let [left] = gone.left_out.as_slice() else {
        panic!("one record left out")
    };
    assert_eq!(
        (&left.record, left.why.as_slice()),
        (&record, &[Why::Withdrawn][..])
    );
    assert!(gone
        .text()
        .ends_with(&format!("left-out {record} {} withdrawn\n", left.seq)));
    replay(&mut w);
    assert_eq!(historical(&w), Outcome::Nothing);
    act(&mut w, "a", &record, ActKind::Restore);
    assert_eq!(historical(&w), held("Élan"));
    assert!(answer(&w, 2, cut).left_out.is_empty());
    w.erase(&record);
    assert_eq!(historical(&w), Outcome::Nothing);
    assert_eq!(visits(&today(&w, 2)), Outcome::Nothing);
    assert_eq!(answer(&w, 2, cut).left_out[0].why, [Why::Erased]);
    replay(&mut w);
    assert_eq!(historical(&w), Outcome::Nothing);
    assert_eq!(answer(&w, 2, cut).left_out[0].why, [Why::Erased]);
}

#[test]
fn a_withdrawn_change_gives_the_older_value_back() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    let cut = w.state.head();
    assert_eq!(visits(&answer(&w, 8, cut)), held("Cove"));
    let moved = w.reply(NEXT);
    act(&mut w, "b", &moved, ActKind::Withdraw);
    assert_eq!(visits(&answer(&w, 8, cut)), held("Élan"));
    assert_eq!(visits(&today(&w, 8)), held("Élan"));
    act(&mut w, "b", &moved, ActKind::Restore);
    assert_eq!(visits(&today(&w, 8)), held("Cove"));
    w.erase(&moved);
    assert_eq!(visits(&answer(&w, 8, cut)), held("Élan"));
    assert_eq!(visits(&today(&w, LAST_DAY)), held("Élan"));
}

#[test]
fn standing_is_read_from_the_fold_given_so_it_must_be_the_newest() {
    // The seam: what is withdrawn, erased or tainted is read from the fold
    // the caller gives, and the position asked only says which records
    // count. A fold stopped at an earlier position does not hold a later
    // withdrawal, so it is not the way to ask about the past.
    let mut w = World::of(chat("a", "where", FIRST));
    let record = w.reply(FIRST);
    let cut = w.state.head();
    act(&mut w, "a", &record, ActKind::Withdraw);
    let mut early = State::new(pneuma_decide::shipped().unwrap());
    for item in w.vault().facts().upto(cut) {
        early.apply(item).unwrap();
    }
    let ask = |known: &Known| {
        let at = Question { day: 2, known: cut };
        visits(&resolve(known, at, &rules()).unwrap())
    };
    let stale = known_in(&w, &early, &DATED);
    assert_eq!((stale.read, ask(&stale)), (cut, held("Élan")));
    let fresh = known(&w);
    assert_eq!(
        (fresh.read, ask(&fresh)),
        (w.state.head(), Outcome::Nothing)
    );
    // Each answer names the position its standing was read at.
    let at = Question { day: 2, known: cut };
    assert_eq!(resolve(&stale, at, &rules()).unwrap().read, cut);
    // Erased bytes are gone whichever fold is given.
    act(&mut w, "a", &record, ActKind::Restore);
    w.erase(&record);
    assert_eq!(ask(&known_in(&w, &early, &DATED)), Outcome::Nothing);
}

// -- Two equal claims

#[test]
fn two_values_from_the_same_day_are_undecided() {
    // Epic 58's finding 03: another subject or predicate cannot resolve
    // the tie.
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "where", "From day 3, Wren visits Elm."));
    w.events(chat("c", "where", "From day 4, Robin leaves Port."));
    let before = w.state.head();
    w.events(chat("d", "where", RIVAL));
    assert_eq!(visits(&answer(&w, 5, before)), held("Élan"));
    let now = today(&w, 5);
    assert_eq!(visits(&now), undecided(&["Bay", "Élan"]));
    // Neither is held, and neither is the current value.
    assert_eq!(now.current("Robin", "visits"), None);
    assert_eq!(
        fate(&now, "Élan", Some(2)),
        (Fate::Undecided, by(&["by-dated"]))
    );
    assert_eq!(
        fate(&now, "Bay", Some(2)),
        (Fate::Undecided, by(&["by-dated"]))
    );
    let [old] = claims(&w, FIRST).try_into().unwrap();
    assert!(!now.is_current(&old.fact) && !now.superseded(&old.fact));
    // It is the one open conflict; the other topics hold their values.
    let [open] = now.open_conflicts().try_into().unwrap();
    assert_eq!(
        (open.subject.as_str(), open.predicate.as_str()),
        ("Robin", "visits")
    );
    assert_eq!(now.current("Wren", "visits"), Some("Elm"));
    assert_eq!(now.current("Robin", "leaves"), Some("Port"));
    assert_eq!(now.topics.len(), 3);
    // The day before, neither had started; nothing is open.
    assert_eq!(visits(&today(&w, 1)), Outcome::Nothing);
    assert!(today(&w, 1).open_conflicts().is_empty());
    // A later value settles the days from its own on, and leaves the
    // earlier days undecided.
    w.events(chat("e", "update", NEXT));
    assert_eq!(visits(&today(&w, 8)), held("Cove"));
    assert_eq!(visits(&today(&w, 6)), undecided(&["Bay", "Élan"]));
    assert!(today(&w, 8).open_conflicts().is_empty());
    // An earlier value does not: the two still stand against each other.
    w.events(chat("f", "earlier", "From day 1, Robin visits Port."));
    assert_eq!(visits(&today(&w, 1)), held("Port"));
    assert_eq!(visits(&today(&w, 6)), undecided(&["Bay", "Élan"]));
    // Taking one back leaves the other.
    w.events(chat(
        "g",
        "sorry",
        "Retracted: From day 2, Robin visits Bay.",
    ));
    assert_eq!(visits(&today(&w, 6)), held("Élan"));
}

#[test]
fn the_same_value_from_two_records_is_one_value() {
    let again = "So. From day 2, Robin visits Élan.";
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "again", again));
    let now = today(&w, 5);
    assert_eq!(visits(&now), held("Élan"));
    let topic = now.topic("Robin", "visits").unwrap();
    assert_eq!(topic.claims.len(), 2);
    assert!(topic.claims.iter().all(|j| j.current()));
    assert!(now.open_conflicts().is_empty());
    // The same value from a later day replaces the older claim, though
    // the value is the same: superseded says a later claim took over.
    let mut later = World::of(chat("a", "where", FIRST));
    later.events(chat("b", "still", "From day 9, Robin visits Élan."));
    let [old] = claims(&later, FIRST).try_into().unwrap();
    for (day, superseded) in [(8, false), (9, true)] {
        let now = today(&later, day);
        assert_eq!(visits(&now), held("Élan"));
        assert_eq!(
            (now.superseded(&old.fact), now.is_current(&old.fact)),
            (superseded, !superseded)
        );
    }
    // Three values are undecided together, in byte order.
    w.events(chat("c", "or", RIVAL));
    w.events(chat("d", "or", "From day 2, Robin visits Cove."));
    assert_eq!(visits(&today(&w, 5)), undecided(&["Bay", "Cove", "Élan"]));
    // Values are compared byte for byte: another spelling is another
    // value.
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "or", "From day 2, Robin visits élan."));
    assert_eq!(visits(&today(&w, 5)), undecided(&["Élan", "élan"]));
}

// -- A statement with no day

#[test]
fn a_statement_with_no_day_holds_until_a_dated_one_is_in_force() {
    let mut w = World::of(chat("a", "where", PLAIN));
    for day in [0, 5, LAST_DAY] {
        assert_eq!(visits(&today(&w, day)), held("Élan"));
    }
    assert_eq!(fate(&today(&w, 5), "Élan", None), (Fate::Held, by(&[])));
    w.events(chat("b", "update", NEXT));
    // Before the dated claim starts, the undated one holds. From its day
    // the dated claim outranks it.
    assert_eq!(visits(&today(&w, 6)), held("Élan"));
    let late = today(&w, 7);
    assert_eq!(visits(&late), held("Cove"));
    assert_eq!(
        fate(&late, "Élan", None),
        (Fate::Outranked, by(&["by-dated"]))
    );
    assert_eq!(fate(&late, "Cove", Some(7)), (Fate::Held, by(&[])));
    // The undated claim is E52-T02's own fact, so a sibling prototype
    // asks about the fact it holds.
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let [plain] = derive(&w.reply(PLAIN), &PREDICATES, &from)
        .unwrap()
        .try_into()
        .unwrap();
    assert!(late.superseded(&plain.fact) && !late.is_current(&plain.fact));
    let early = today(&w, 6);
    assert!(early.is_current(&plain.fact) && !early.superseded(&plain.fact));
    assert!(late.judged(&plain.fact).is_some());
    // A fact that is no claim known is neither.
    let mut other = plain.fact.clone();
    other.value = "Cove".into();
    assert!(late.judged(&other).is_none());
    assert!(!late.is_current(&other) && !late.superseded(&other));
    // Said with no day and from a day, the same value is one value.
    w.events(chat("c", "again", "From day 7, Robin visits Élan."));
    assert_eq!(visits(&today(&w, 7)), undecided(&["Cove", "Élan"]));
    let mut w = World::of(chat("a", "where", PLAIN));
    w.events(chat("b", "again", "From day 7, Robin visits Élan."));
    let both = today(&w, 7);
    assert_eq!(visits(&both), held("Élan"));
    assert!(both
        .topic("Robin", "visits")
        .unwrap()
        .claims
        .iter()
        .all(|j| j.current()));
}

#[test]
fn two_values_with_no_day_are_undecided_whichever_came_first() {
    for (first, second) in [(PLAIN, "Robin visits Cove."), ("Robin visits Cove.", PLAIN)] {
        let mut w = World::of(chat("a", "where", first));
        let cut = w.state.head();
        w.events(chat("b", "or", second));
        // The later record does not win by arriving later.
        let now = today(&w, 5);
        assert_eq!(visits(&now), undecided(&["Cove", "Élan"]));
        assert_eq!(
            fate(&now, "Élan", None),
            (Fate::Undecided, by(&["by-undated"]))
        );
        assert_eq!(now.open_conflicts().len(), 1);
        let value = first
            .trim_start_matches("Robin visits ")
            .trim_end_matches('.');
        assert_eq!(visits(&answer(&w, 5, cut)), held(value));
        // A dated claim in force outranks both, and nothing stays open.
        w.events(chat("c", "update", NEXT));
        assert_eq!(visits(&today(&w, 6)), undecided(&["Cove", "Élan"]));
        let late = today(&w, 7);
        assert_eq!(visits(&late), held("Cove"));
        assert_eq!(
            fate(&late, "Élan", None),
            (Fate::Outranked, by(&["by-dated"]))
        );
        assert_eq!(fate(&late, "Cove", None), (Fate::Held, by(&[])));
        assert!(late.open_conflicts().is_empty());
    }
}

#[test]
fn a_fact_e52_t02_accepted_joins_as_a_claim_with_no_day() {
    // A model's proposal that E52-T02's check accepted is no statement
    // plain code derives here: the caller adds it.
    let two = "Robin visits Élan. So it goes.";
    let mut w = World::of(chat("a", "where", PLAIN));
    w.events(chat("b", "again", two));
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: w.vault(),
    };
    let accept = |record: &RecordId| -> Accepted {
        let [a] = derive(record, &PREDICATES, &from)
            .unwrap()
            .try_into()
            .unwrap();
        a
    };
    let (a, b) = (accept(&w.reply(PLAIN)), accept(&w.reply(two)));
    let mut both = a.fact.clone();
    both.rests_on.extend(b.fact.rests_on.clone());
    let proposed = check(&both, Proposer::Model, &PREDICATES, &from)
        .unwrap()
        .unwrap();
    let mut all = known(&w);
    assert_eq!(all.claims.len(), 2);
    assert!(all.add(&proposed));
    assert_eq!(all.claims.len(), 3);
    // Added twice, it is one claim; one that plain code read already is
    // the claim it was.
    assert!(all.add(&proposed) && all.add(&a));
    assert_eq!(all.claims.len(), 3);
    let mut ids: Vec<String> = all.claims.iter().map(Claim::id).collect();
    assert!(ids.is_sorted());
    ids.dedup();
    assert_eq!(ids.len(), 3);
    // It is known only where every record it rests on is known.
    let claim = Claim::of(&proposed);
    let (first, second) = (a.cited[0].seq, b.cited[0].seq);
    assert!(first < second);
    assert_eq!((claim.known, claim.by), (second, Proposer::Model));
    assert_eq!(
        (claim.says, claim.from, &claim.day),
        (Says::Holds, None, &None)
    );
    let ask = |known: Seq| resolve(&all, Question { day: 5, known }, &rules()).unwrap();
    assert!(ask(first).judged(&proposed.fact).is_none());
    assert!(ask(second).is_current(&proposed.fact));
    // One checked against an older log is not taken.
    let mut early = State::new(pneuma_decide::shipped().unwrap());
    for item in w.vault().facts().upto(first) {
        early.apply(item).unwrap();
    }
    let then = Sources {
        standing: &early,
        texts: &texts,
        verify: w.vault(),
    };
    let stale = check(&a.fact, Proposer::Model, &PREDICATES, &then)
        .unwrap()
        .unwrap();
    assert!(stale.read < all.read);
    let before = all.clone();
    assert!(!all.add(&stale));
    assert_eq!(all, before);
}

// -- A tainted claim

#[test]
fn a_tainted_claim_supports_nothing() {
    let mut w = World::of(chat("a", "where", FIRST));
    let early = w.state.head();
    w.events(chat("b", "update", NEXT));
    let cut = w.state.head();
    assert_eq!(visits(&today(&w, 8)), held("Cove"));
    let moved = w.reply(NEXT);
    flag(&mut w, "b", &moved);
    assert!(w.state.record(&moved).unwrap().tainted);
    // An answer as of a position before the record lists nothing of it.
    assert!(answer(&w, 8, early).left_out.is_empty());
    // The tainted statement gives no value and replaces none, at the
    // newest position and at the one before it was flagged.
    for at in [cut, w.state.head()] {
        let now = answer(&w, 8, at);
        assert_eq!(visits(&now), held("Élan"));
        let topic = now.topic("Robin", "visits").unwrap();
        assert_eq!(topic.claims.len(), 1);
        assert_eq!(fate(&now, "Élan", Some(2)), (Fate::Held, by(&[])));
        // The answer says which records are left out and why: the
        // flagged reply and the reply after it in its chat, which the
        // taint reaches too.
        let left: Vec<&RecordId> = now.left_out.iter().map(|l| &l.record).collect();
        assert_eq!(left.len(), 2);
        assert!(left.contains(&&moved));
        assert!(now.left_out.iter().all(|l| l.why == [Why::Tainted]));
        assert!(!now.text().contains("Cove"));
    }
    // A tainted rival opens no conflict.
    w.events(chat("c", "or", RIVAL));
    assert_eq!(visits(&today(&w, 5)), undecided(&["Bay", "Élan"]));
    let rival = w.reply(RIVAL);
    flag(&mut w, "c", &rival);
    let now = today(&w, 5);
    assert_eq!(visits(&now), held("Élan"));
    assert!(now.open_conflicts().is_empty());
    // A tainted retraction takes nothing back.
    w.events(chat("d", "sorry", BACK));
    assert_eq!(visits(&today(&w, 5)), Outcome::Nothing);
    let back = w.reply(BACK);
    flag(&mut w, "d", &back);
    let now = today(&w, 5);
    assert_eq!(visits(&now), held("Élan"));
    assert!(now.topic("Robin", "visits").unwrap().retractions.is_empty());
    assert_eq!(now.left_out.len(), 6);
    assert!(now.left_out.iter().all(|l| l.why == [Why::Tainted]));
    // Rebuilt from the log alone, the answer is the same bytes.
    let text = now.text();
    replay(&mut w);
    assert_eq!(today(&w, 5).text(), text);
    // Tainted and withdrawn, both reasons are given.
    act(&mut w, "d", &back, ActKind::Withdraw);
    let now = today(&w, 5);
    let left = now.left_out.iter().find(|l| l.record == back).unwrap();
    assert_eq!(left.why, [Why::Withdrawn, Why::Tainted]);
}

#[test]
fn a_record_the_vault_does_not_stand_behind_supports_nothing() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    let moved = w.reply(NEXT);
    let checks = w.checks(&[&moved]);
    let texts = Texts(w.vault());
    let from = Sources {
        standing: &w.state,
        texts: &texts,
        verify: &checks,
    };
    assert_eq!(read(&moved, &DATED, &from).unwrap(), []);
    let found = Known::read(&records(&w), &DATED, &from).unwrap();
    let [left] = found.left_out.as_slice() else {
        panic!("one record left out")
    };
    assert_eq!(
        (&left.record, left.why.as_slice()),
        (&moved, &[Why::Unverified][..])
    );
    let at = Question {
        day: 8,
        known: w.state.head(),
    };
    assert_eq!(
        visits(&resolve(&found, at, &rules()).unwrap()),
        held("Élan")
    );
    // The person's own prompt is no source through the fold, as in
    // E52-T02: a statement only a prompt holds is no claim.
    let w = World::of(chat("a", FIRST, "noted"));
    assert_eq!(known(&w).claims, []);
    assert!(known(&w).left_out.is_empty());
}

/// A text source that notes each record whose text it is asked for.
struct Watched<'v>(Texts<'v>, std::cell::RefCell<BTreeSet<RecordId>>);

impl pneuma_recall::TextSource for Watched<'_> {
    fn parts(
        &self,
        record: &RecordId,
    ) -> Result<Option<Vec<(pneuma_match::Form, String)>>, pneuma_recall::RecallError> {
        self.1.borrow_mut().insert(record.clone());
        self.0.parts(record)
    }
}

#[test]
fn the_text_of_a_record_that_supports_nothing_is_not_read() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    w.events(chat("c", "or", RIVAL));
    w.events(chat("d", "sorry", BACK));
    let (first, moved, rival, back) =
        (w.reply(FIRST), w.reply(NEXT), w.reply(RIVAL), w.reply(BACK));
    flag(&mut w, "b", &moved);
    act(&mut w, "c", &rival, ActKind::Withdraw);
    w.erase(&back);
    let watched = Watched(Texts(w.vault()), Default::default());
    let from = Sources {
        standing: &w.state,
        texts: &watched,
        verify: w.vault(),
    };
    let all = records(&w);
    let found = Known::read(&all, &DATED, &from).unwrap();
    assert_eq!(found.claims, claims(&w, FIRST));
    for id in &all {
        let alone = read(id, &DATED, &from).unwrap();
        assert_eq!(alone.is_empty(), *id != first);
    }
    let asked = watched.1.borrow();
    assert!(asked.contains(&first));
    let left: BTreeSet<&RecordId> = found.left_out.iter().map(|l| &l.record).collect();
    assert!([&moved, &rival, &back].iter().all(|id| left.contains(id)));
    for id in &all {
        let unfit = left.contains(id) || w.state.record(id).is_none();
        assert!(!(unfit && asked.contains(id)), "{id}");
    }
}

// -- Every order

/// One step of a scripted case.
#[derive(Clone, Copy, Debug)]
enum Step {
    /// A chat of this name whose reply says this.
    Say(&'static str, &'static str),
    /// The model flags the reply of this chat that says this.
    Flag(&'static str, &'static str),
    /// The person withdraws it.
    Withdraw(&'static str, &'static str),
    /// The person restores it.
    Restore(&'static str, &'static str),
    /// The person erases it.
    Erase(&'static str),
}

use Step::{Erase, Flag as Flagged, Restore, Say, Withdraw};

/// A case: events, each a run of steps that stay together and in order.
type Case = &'static [&'static [Step]];

/// The world after the events in this order.
fn played(case: Case, order: &[usize]) -> World {
    let mut w = World::new();
    for &n in order {
        for step in case[n] {
            match *step {
                Say(name, text) => {
                    w.events(chat(name, "tell me", text));
                }
                Flagged(name, text) => {
                    let record = w.reply(text);
                    flag(&mut w, name, &record);
                }
                Withdraw(name, text) => {
                    let record = w.reply(text);
                    act(&mut w, name, &record, ActKind::Withdraw);
                }
                Restore(name, text) => {
                    let record = w.reply(text);
                    act(&mut w, name, &record, ActKind::Restore);
                }
                Erase(text) => {
                    let record = w.reply(text);
                    w.erase(&record);
                }
            }
        }
    }
    w
}

/// Every order of `n` things.
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![Vec::new()];
    }
    let mut out = Vec::new();
    for rest in orders(n - 1) {
        for at in 0..n {
            let mut order = rest.clone();
            order.insert(at, n - 1);
            out.push(order);
        }
    }
    out
}

/// An answer without what the order of capture sets: record ids, seqs and
/// the ids made from them. What is left is what the answer says: each
/// topic's outcome, each claim's value, day, fate and what decided it,
/// each retraction, and why each record is left out.
type Said = (
    Vec<(String, String, Outcome, Vec<String>, Vec<String>)>,
    Vec<Vec<Why>>,
);

fn what(r: &Resolution) -> Said {
    let topics = r
        .topics
        .iter()
        .map(|t| {
            let mut claims: Vec<String> = t
                .claims
                .iter()
                .map(|j| {
                    format!(
                        "{} from {:?}: {} by {:?}, taken back by {}",
                        j.claim.fact.value,
                        j.claim.from,
                        j.fate,
                        j.by,
                        j.taken_back_by.len()
                    )
                })
                .collect();
            claims.sort();
            let mut back: Vec<String> = t
                .retractions
                .iter()
                .map(|c| format!("{} from {:?}", c.fact.value, c.from))
                .collect();
            back.sort();
            (
                t.subject.clone(),
                t.predicate.clone(),
                t.outcome.clone(),
                claims,
                back,
            )
        })
        .collect();
    let mut left: Vec<Vec<Why>> = r.left_out.iter().map(|l| l.why.clone()).collect();
    left.sort();
    (topics, left)
}

const DAYS: [u64; 9] = [0, 1, 2, 3, 6, 7, 8, 9, LAST_DAY];

/// The cases of the ticket, and what Robin visits on day 3 and on day 8
/// in each.
const CASES: [(&str, Case, [Option<&str>; 2]); 9] = [
    (
        "a move",
        &[&[Say("a", FIRST)], &[Say("b", NEXT)]],
        [Some("Élan"), Some("Cove")],
    ),
    (
        "a move and a third value",
        &[
            &[Say("a", FIRST)],
            &[Say("b", NEXT)],
            &[Say("c", "From day 9, Robin visits Port.")],
            &[Say("d", "From day 1, Wren visits Elm.")],
        ],
        [Some("Élan"), Some("Cove")],
    ),
    (
        "a stated retraction",
        &[&[Say("a", FIRST)], &[Say("b", NEXT)], &[Say("c", BACK)]],
        [None, Some("Cove")],
    ),
    (
        "a retraction of the change",
        &[
            &[Say("a", FIRST)],
            &[Say("b", NEXT)],
            &[Say("c", "Retracted: From day 7, Robin visits Cove.")],
        ],
        [Some("Élan"), Some("Élan")],
    ),
    (
        "a withdrawal and an erasure",
        &[
            &[Say("a", FIRST), Withdraw("a", FIRST), Restore("a", FIRST)],
            &[Say("b", NEXT), Withdraw("b", NEXT)],
            &[
                Say("c", "From day 8, Robin visits Port."),
                Erase("From day 8, Robin visits Port."),
            ],
        ],
        [Some("Élan"), Some("Élan")],
    ),
    (
        "two equal claims",
        &[
            &[Say("a", FIRST)],
            &[Say("b", RIVAL)],
            &[Say("c", NEXT)],
            &[Say("d", "From day 4, Robin leaves Port.")],
        ],
        [None, Some("Cove")],
    ),
    (
        "a tainted claim",
        &[
            &[Say("a", FIRST)],
            &[Say("b", NEXT), Flagged("b", NEXT)],
            &[Say("c", RIVAL), Flagged("c", RIVAL)],
            &[Say("d", BACK), Flagged("d", BACK)],
        ],
        [Some("Élan"), Some("Élan")],
    ),
    (
        "statements with no day",
        &[
            &[Say("a", PLAIN)],
            &[Say("b", "Robin visits Bay.")],
            &[Say("c", NEXT)],
        ],
        [None, Some("Cove")],
    ),
    (
        "a retraction with no day",
        &[
            &[Say("a", PLAIN)],
            &[Say("b", "Retracted: Robin visits Élan.")],
            &[Say("c", NEXT)],
            &[Say("d", "So. Robin visits Élan.")],
        ],
        [None, Some("Cove")],
    ),
];

#[test]
fn every_order_of_the_same_events_gives_the_same_answer() {
    let mut worlds = 0;
    for (name, case, [early, late]) in CASES {
        let mut first: Option<Vec<Said>> = None;
        for order in orders(case.len()) {
            let w = played(case, &order);
            worlds += 1;
            let found = known(&w);
            let head = w.state.head();
            let answers: Vec<Resolution> = DAYS
                .iter()
                .map(|&day| resolve(&found, Question { day, known: head }, &rules()).unwrap())
                .collect();
            // What the case is about, so the comparison is not of empty
            // answers.
            let value = |r: &Resolution| r.current("Robin", "visits").map(str::to_string);
            assert_eq!(value(&answers[3]).as_deref(), early, "{name} {order:?}");
            assert_eq!(value(&answers[6]).as_deref(), late, "{name} {order:?}");
            let said: Vec<Said> = answers.iter().map(what).collect();
            match &first {
                None => first = Some(said),
                Some(first) => assert_eq!(&said, first, "{name} {order:?}"),
            }
            // In one world, the order the records are read in and the
            // order the claims are held in change no byte of an answer.
            let mut ids = records(&w);
            ids.reverse();
            ids.rotate_left(order[0]);
            let texts = Texts(w.vault());
            let from = Sources {
                standing: &w.state,
                texts: &texts,
                verify: w.vault(),
            };
            assert_eq!(Known::read(&ids, &DATED, &from).unwrap(), found);
            let mut turned = found.clone();
            turned.claims.reverse();
            let by = order[0].min(turned.claims.len());
            turned.claims.rotate_left(by);
            turned.claims.extend(found.claims.iter().take(1).cloned());
            for (day, a) in DAYS.iter().zip(&answers) {
                let at = Question {
                    day: *day,
                    known: head,
                };
                let again = resolve(&turned, at, &rules()).unwrap();
                assert_eq!(&again, a, "{name} {order:?} day {day}");
                assert_eq!(again.text(), a.text());
            }
        }
    }
    // Every order of each case was played: 2, 24, 6, 6, 6, 24, 24, 6 and
    // 24 of them.
    assert_eq!(worlds, 122);
    assert_eq!(orders(3).iter().collect::<BTreeSet<_>>().len(), 6);
    assert_eq!(orders(4).iter().collect::<BTreeSet<_>>().len(), 24);
}

#[test]
fn the_same_log_gives_the_same_bytes() {
    let (_, case, _) = CASES[5];
    let mut w = played(case, &[0, 1, 2, 3]);
    let cut = w.state.record(&w.reply(RIVAL)).unwrap().seq;
    let texts = |w: &World| -> Vec<String> {
        let mut out = Vec::new();
        for day in DAYS {
            for at in [Seq(cut.0 - 1), cut, w.state.head()] {
                out.push(answer(w, day, at).text());
            }
        }
        out
    };
    let first = texts(&w);
    assert_eq!(first.iter().collect::<BTreeSet<_>>().len(), first.len());
    assert_eq!(texts(&w), first);
    replay(&mut w);
    assert_eq!(texts(&w), first);
    // A second vault given the same events holds the same log, and gives
    // the same bytes.
    assert_eq!(texts(&played(case, &[0, 1, 2, 3])), first);
    // An answer's text, line by line.
    let now = today(&w, 3);
    let topic = now.topic("Robin", "visits").unwrap();
    let id = |value: &str| {
        let j = topic.claims.iter().find(|j| j.claim.fact.value == value);
        let c = &j.unwrap().claim;
        (c.id(), c.known, c.grade.name())
    };
    let (bay, cove, elan) = (id("Bay"), id("Cove"), id("Élan"));
    let mut lines = [
        format!(
            "claim {} undecided by by-dated back - from 2 known {} grade {} value Bay",
            bay.0, bay.1, bay.2
        ),
        format!(
            "claim {} overturned by not-yet back - from 7 known {} grade {} value Cove",
            cove.0, cove.1, cove.2
        ),
        format!(
            "claim {} undecided by by-dated back - from 2 known {} grade {} value Élan",
            elan.0, elan.1, elan.2
        ),
    ];
    lines.sort();
    let port = &now.topic("Robin", "leaves").unwrap().claims[0].claim;
    let set = rules();
    let expected = format!(
        "{ANSWER}\nrules {} {}\nlist {}\nday 3\nknown {head}\nread {head}\nfacts 8 candidates 6\n\
         topic leaves Robin\nnothing\n\
         claim {} overturned by not-yet back - from 4 known {} grade {} value Port\n\
         topic visits Robin\nundecided\nbetween Bay\nbetween Élan\n{}\n",
        set.id(),
        set.hash(),
        DATED.version,
        port.id(),
        port.known,
        port.grade.name(),
        lines.join("\n"),
        head = w.state.head(),
    );
    assert_eq!(now.text(), expected);
    assert_eq!(ANSWER, "valid-time/0");
}

// -- The rule set's parts

/// Each case's log as read, with the questions asked of it.
fn asked_cases() -> Vec<(Known, Vec<Question>)> {
    CASES
        .iter()
        .map(|(_, case, _)| {
            let order: Vec<usize> = (0..case.len()).collect();
            let w = played(case, &order);
            let head = w.state.head();
            let questions = DAYS
                .iter()
                .map(|&day| Question { day, known: head })
                .collect();
            (known(&w), questions)
        })
        .collect()
}

/// What a rule set says of every case: each answer without the set's own
/// id and hash, or why there is none.
fn says(set: &Compiled, cases: &[(Known, Vec<Question>)]) -> Vec<Result<Said, Failed>> {
    let mut out = Vec::new();
    for (known, questions) in cases {
        for at in questions {
            out.push(resolve(known, *at, set).map(|r| what(&r)));
        }
    }
    out
}

#[test]
fn removing_any_part_of_the_rule_set_changes_some_answer() {
    let cases = asked_cases();
    let set = rules();
    let as_written = says(&set, &cases);
    assert!(as_written.iter().all(Result::is_ok));
    let parts = set.rule_set().parts();
    let names: Vec<String> = parts.iter().map(ToString::to_string).collect();
    assert_eq!(
        names,
        [
            "conflict:one-value",
            "outranks:by-dated>by-undated",
            "overturn:not-yet",
            "overturn:replaced",
            "overturn:taken-back",
            "rule:by-dated",
            "rule:by-undated",
            "rule:later-replaces",
        ]
    );
    let mut refused = Vec::new();
    for part in &parts {
        match compile(set.rule_set().without(part)) {
            Err(found) => {
                let found: Vec<String> = found.iter().map(ToString::to_string).collect();
                refused.push((part.to_string(), found.join(", ")));
            }
            Ok(less) => assert_ne!(says(&less, &cases), as_written, "{part}"),
        }
    }
    // The checker refuses two of the removals, and each is judged on its
    // repair, as the shipped sets' removals are.
    let pair = "outranks:by-dated>by-undated";
    assert_eq!(
        refused,
        [
            (pair, "unranked-conflict conflict:one-value"),
            ("rule:later-replaces", "unknown-predicate overturn:replaced"),
        ]
        .map(|(part, found)| (part.to_string(), found.to_string()))
    );
    // Without the rule that replaces, nothing concludes `replaced`, so the
    // overturn condition that reads it goes too.
    let rs = set.rule_set();
    let find = |name: &str| parts.iter().find(|p| p.to_string() == name).unwrap();
    let less = rs.without(find("rule:later-replaces"));
    let less = compile(less.without(find("overturn:replaced"))).unwrap();
    assert_ne!(says(&less, &cases), as_written);
    // Without the pair, the conflict has to say that two values may stand
    // undecided.
    let block = "[[outranks]]\nhigher = \"by-dated\"\nlower = \"by-undated\"\n";
    let key = "predicate = \"value\"\nkey = [0]\n";
    assert_eq!(
        (RULES.matches(block).count(), RULES.matches(key).count()),
        (1, 1)
    );
    let text =
        RULES
            .replacen(block, "", 1)
            .replacen(key, &format!("{key}may_be_undecided = true\n"), 1);
    let less = load(&text).unwrap();
    assert_eq!(less.rule_set().parts().len(), parts.len() - 1);
    assert_ne!(says(&less, &cases), as_written);
}

#[test]
fn each_change_to_the_rule_text_changes_some_answer() {
    let cases = asked_cases();
    let as_written = says(&rules(), &cases);
    // The changes a removal cannot make: a default rule made fixed, the
    // outranking pair reversed, the conflict's key widened, each target of
    // each overturn condition dropped, and a rule's two claims swapped.
    let changes: [(&str, &str, &str); 12] = [
        (
            "by-undated made fixed",
            "id = \"by-undated\"\nkind = \"default\"",
            "id = \"by-undated\"\nkind = \"fixed\"",
        ),
        (
            "the outranking pair reversed",
            "higher = \"by-dated\"\nlower = \"by-undated\"",
            "higher = \"by-undated\"\nlower = \"by-dated\"",
        ),
        (
            "the conflict's key widened",
            "predicate = \"value\"\nkey = [0]",
            "predicate = \"value\"\nkey = [0, 1]",
        ),
        (
            "not-yet no longer refuses a value",
            "targets = [\"by-dated\", \"later-replaces\"]\nbody = [[\"starts_after\", \"?c\"]]",
            "targets = [\"later-replaces\"]\nbody = [[\"starts_after\", \"?c\"]]",
        ),
        (
            "not-yet no longer stops a replacement",
            "targets = [\"by-dated\", \"later-replaces\"]\nbody = [[\"starts_after\", \"?c\"]]",
            "targets = [\"by-dated\"]\nbody = [[\"starts_after\", \"?c\"]]",
        ),
        (
            "taken-back no longer refuses a dated value",
            "targets = [\"by-dated\", \"by-undated\", \"later-replaces\"]",
            "targets = [\"by-undated\", \"later-replaces\"]",
        ),
        (
            "taken-back no longer refuses a value with no day",
            "targets = [\"by-dated\", \"by-undated\", \"later-replaces\"]",
            "targets = [\"by-dated\", \"later-replaces\"]",
        ),
        (
            "taken-back no longer stops a replacement",
            "targets = [\"by-dated\", \"by-undated\", \"later-replaces\"]",
            "targets = [\"by-dated\", \"by-undated\"]",
        ),
        (
            "replaced reads the later claim",
            "head = [\"replaced\", \"?e\"]",
            "head = [\"replaced\", \"?c\"]",
        ),
        (
            "not-yet reads the earlier claim",
            "body = [[\"starts_after\", \"?c\"]]",
            "body = [[\"starts_after\", \"?e\"]]",
        ),
        (
            "taken-back reads the earlier claim",
            "body = [[\"taken_back\", \"?c\"]]",
            "body = [[\"taken_back\", \"?e\"]]",
        ),
        (
            "a value with no day read from a dated claim",
            "body = [[\"undated\", \"?c\", \"?t\", \"?v\"]]",
            "body = [[\"dated\", \"?c\", \"?t\", \"?v\"]]",
        ),
    ];
    for (name, old, new) in changes {
        assert_eq!(RULES.matches(old).count(), 1, "{name}");
        let text = RULES.replacen(old, new, 1);
        match load(&text) {
            // A text the checker refuses is no rule set to run.
            Err(found) => assert!(!found.is_empty(), "{name}"),
            Ok(changed) => assert_ne!(says(&changed, &cases), as_written, "{name}"),
        }
    }
    // A comment changes nothing: the text is not what is compared.
    let noted = format!("# A note.\n{RULES}");
    let same = load(&noted).unwrap();
    assert_eq!(same.hash(), rules().hash());
    assert_eq!(says(&same, &cases), as_written);
}

#[test]
fn a_run_that_cannot_conclude_gives_no_answer() {
    let mut w = World::of(chat("a", "where", FIRST));
    w.events(chat("b", "update", NEXT));
    let found = known(&w);
    let at = Question {
        day: 8,
        known: w.state.head(),
    };
    // A limit of the set passed: no partial answer.
    let small = load(&RULES.replacen("max_facts = 100000", "max_facts = 2", 1)).unwrap();
    let Err(Failed::Run(limit)) = resolve(&found, at, &small) else {
        panic!("a limit")
    };
    assert_eq!((limit.code(), limit.stage()), ("limit", 0));
    // A set that is not this module's: one that does not know its facts,
    // and one whose conclusions are not ones this module's set gives.
    let other = "id = \"pneuma-rules-other/0\"\nengine = \"pneuma-reason/0\"\n\
                 [limits]\nmax_facts = 9\nmax_candidates = 9\nmax_held = 9\n";
    let other = load(other).unwrap();
    assert_eq!(
        resolve(&found, at, &other),
        Err(Failed::Fact(pneuma_rules::FactError::UnknownPredicate))
    );
    let set = rules();
    let parts = set.rule_set().parts();
    let conflict = parts.iter().find(|p| p.to_string() == "conflict:one-value");
    let loose = compile(set.rule_set().without(conflict.unwrap())).unwrap();
    assert_eq!(visits(&resolve(&found, at, &loose).unwrap()), held("Cove"));
    w.events(chat("c", "or", RIVAL));
    let tied = known(&w);
    let at = Question {
        day: 5,
        known: w.state.head(),
    };
    assert_eq!(
        resolve(&tied, at, &loose),
        Err(Failed::Unread("two values held"))
    );
    assert_eq!(
        visits(&resolve(&tied, at, &set).unwrap()),
        undecided(&["Bay", "Élan"])
    );
    // A conflict this module does not know.
    let renamed = RULES.replacen("id = \"one-value\"", "id = \"single\"", 1);
    assert_eq!(
        resolve(&tied, at, &load(&renamed).unwrap()),
        Err(Failed::Unread("another conflict"))
    );
    // A second rule that reads a claim for a value, and a rule that gives
    // a value from no claim.
    let ranked = "[[outranks]]\nhigher = \"by-dated\"\nlower = \"by-undated\"\n";
    let rule = |id: &str, body: &str| {
        let over =
            |lower: &str| format!("[[outranks]]\nhigher = \"{id}\"\nlower = \"{lower}\"\n\n");
        format!(
            "[[rule]]\nid = \"{id}\"\nkind = \"default\"\nhead = [\"value\", \"?t\", \"?v\"]\n\
             body = [[{body}]]\n\n{}{}{ranked}",
            over("by-dated"),
            over("by-undated")
        )
    };
    assert_eq!(RULES.matches(ranked).count(), 1);
    let twice = rule("again", "\"dated\", \"?c\", \"?t\", \"?v\"");
    assert_eq!(
        resolve(
            &tied,
            at,
            &load(&RULES.replacen(ranked, &twice, 1)).unwrap()
        ),
        Err(Failed::Unread("a claim read twice"))
    );
    let odd = rule("odd", "\"later\", \"?t\", \"?v\"");
    assert_eq!(
        resolve(&found, at, &load(&RULES.replacen(ranked, &odd, 1)).unwrap()),
        Err(Failed::Unread("a value from no claim"))
    );
    // A rule that gives a claim's id for its value: one such value held,
    // and two left undecided.
    let head = "head = [\"value\", \"?t\", \"?v\"]\nbody = [[\"dated\"";
    assert_eq!(RULES.matches(head).count(), 1);
    let named = load(&RULES.replacen(head, &head.replacen("?v", "?c", 1), 1)).unwrap();
    for known in [&found, &tied] {
        assert_eq!(
            resolve(known, at, &named),
            Err(Failed::Unread("a value no claim gives"))
        );
    }
    // A set with no rule for a claim that names no day.
    w.events(chat("d", "and", PLAIN));
    let plain = known(&w);
    let later = Question {
        day: 5,
        known: w.state.head(),
    };
    let rule = parts.iter().find(|p| p.to_string() == "rule:by-undated");
    let less = compile(set.rule_set().without(rule.unwrap())).unwrap();
    assert_eq!(
        resolve(&plain, later, &less),
        Err(Failed::Unread("a claim with no candidate"))
    );
    assert_eq!(
        visits(&resolve(&tied, at, &less).unwrap()),
        undecided(&["Bay", "Élan"])
    );
}

// -- What it costs

fn now_of(w: &World) -> Resolution {
    today(w, LAST_DAY)
}

#[test]
fn the_facts_grow_with_the_square_of_one_topics_dated_claims() {
    // The engine compares no two values and has no recursion, so plain
    // code writes one `later` fact for each two dated claims of a topic
    // that start on different days. Other topics add nothing to it.
    let mut w = World::new();
    let mut counts = Vec::new();
    for n in 1..=8u64 {
        let text = format!("From day {n}, Robin visits Port{n}.");
        w.events(chat(&format!("r{n}"), "where", &text));
        let other = format!("From day {n}, Wren{n} visits Elm.");
        w.events(chat(&format!("w{n}"), "where", &other));
        let now = today(&w, LAST_DAY);
        assert_eq!(visits(&now), held(&format!("Port{n}")));
        counts.push((now.facts as u64, now.candidates as u64));
        // n claims of one topic, n of n other topics, and each pair of the
        // first: as facts, and as candidates.
        let pairs = n * (n - 1) / 2;
        assert_eq!(counts[n as usize - 1], (2 * n + pairs, 2 * n + pairs));
    }
    assert_eq!(counts[7], (44, 44));
    // A claim given twice is one claim.
    let mut twice = known(&w);
    let again = twice.claims.clone();
    twice.claims.extend(again);
    let at = Question {
        day: LAST_DAY,
        known: w.state.head(),
    };
    assert_eq!(resolve(&twice, at, &rules()).unwrap(), now_of(&w));
    // Asked about an early day, each claim that has not started adds one
    // fact more.
    let early = today(&w, 2);
    assert_eq!(visits(&early), held("Port2"));
    assert_eq!(early.facts, 44 + 12);
    // Two claims of the same day are no pair.
    w.events(chat("x", "where", "From day 8, Robin visits Bay."));
    let tied = today(&w, LAST_DAY);
    assert_eq!(visits(&tied), undecided(&["Bay", "Port8"]));
    assert_eq!(tied.facts, 44 + 1 + 7);
}

// -- No stored byte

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
fn reading_and_resolving_change_no_stored_byte() {
    let (_, case, _) = CASES[6];
    let mut w = played(case, &[0, 1, 2, 3]);
    w.events(chat("e", "or", "From day 2, Robin visits Port."));
    w.events(chat("f", "gone", "From day 5, Wren leaves Cove."));
    let gone = w.reply("From day 5, Wren leaves Cove.");
    w.erase(&gone);
    let withdrawn = w.reply("From day 2, Robin visits Port.");
    act(&mut w, "e", &withdrawn, ActKind::Withdraw);
    let stored = |w: &World| {
        let mut held = BTreeMap::new();
        files(w.folder(), &mut held);
        (held, w.vault().facts().upto(Seq(u64::MAX)).to_vec())
    };
    let before = stored(&w);
    assert!(before.0.len() > 1 && before.1.len() > 10);
    let head = w.state.head();
    // Every record read, claims made and left out, the rule set loaded,
    // and every day asked at every position.
    let found = known(&w);
    assert_eq!((found.claims.len(), found.left_out.len()), (1, 8));
    for id in records(&w) {
        let texts = Texts(w.vault());
        let from = Sources {
            standing: &w.state,
            texts: &texts,
            verify: w.vault(),
        };
        let _ = read(&id, &DATED, &from).unwrap();
    }
    let mut asked = 0;
    for day in DAYS {
        for at in 0..=head.0 {
            let at = Question {
                day,
                known: Seq(at),
            };
            let r = resolve(&found, at, &rules()).unwrap();
            let _ = (r.text(), r.open_conflicts(), r.current("Robin", "visits"));
            asked += 1;
        }
    }
    assert!(asked > 100);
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
