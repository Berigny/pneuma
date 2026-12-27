//! E64-T04 compares two checked readers at the same synthetic capture cuts.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::BTreeSet;

use pneuma_capture::{ActKind, CapturePath, Flag, HookEvent, Paste};
use pneuma_grade::{Grade, RecallState};
use pneuma_match::Form;
use pneuma_profile::{Data, FactLog, Kind, RecordId, Seq};
use pneuma_recall::{TextSource, Verifier};
use pneuma_state::Counted;
use world::{asked, caller, session, turn, Texts, World, ELSEWHERE, HERE};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Relation {
    Home,
    Work,
}

fn title_words(text: &str, n: usize) -> bool {
    text.split(' ').count() == n
        && text.split(' ').all(|w| {
            w.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                && w.bytes().all(|c| c.is_ascii_alphabetic())
        })
}

fn subject(words: &str) -> Option<&str> {
    let (name, qualifier) = words.split_once(" of ")?;
    (title_words(name, 2) && title_words(qualifier, 2)).then_some(words)
}

fn request(question: &str) -> Option<(&str, Relation)> {
    let words = question.strip_suffix('?')?;
    [
        ("Where does ", " live", Relation::Home),
        ("What town does ", " call home", Relation::Home),
        ("Who employs ", "", Relation::Work),
    ]
    .into_iter()
    .find_map(|(lead, tail, relation)| {
        Some((
            subject(words.strip_prefix(lead)?.strip_suffix(tail)?)?,
            relation,
        ))
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entry<'a> {
    subject: &'a str,
    relation: Relation,
    day: Option<u32>,
    value: &'a str,
    target: Option<(u32, &'a str)>,
}

fn entry(text: &str) -> Option<Entry<'_>> {
    let text = text
        .strip_prefix("I report: ")
        .or_else(|| text.strip_prefix("Recorded: "))
        .unwrap_or(text);
    let text = ["Update: ", "Correction: "]
        .into_iter()
        .find_map(|prefix| text.strip_prefix(prefix))
        .unwrap_or(text)
        .strip_suffix('.')?;
    let (day, text) = if let Some(dated) = text.strip_prefix("On day ") {
        let (day, claim) = dated.split_once(", ")?;
        (Some(day.parse().ok()?), claim)
    } else {
        (None, text)
    };
    let (claim, target) = if let Some((claim, target)) = text.split_once("; I correct day ") {
        let (target_day, old) = target.split_once(" from ")?;
        if day.is_none() || !title_words(old, 2) {
            return None;
        }
        (claim, Some((target_day.parse().ok()?, old)))
    } else {
        (text, None)
    };
    [
        (" lives in ", Relation::Home),
        (" works at ", Relation::Work),
    ]
    .into_iter()
    .find_map(|(predicate, relation)| {
        let (name, value) = claim.split_once(predicate)?;
        title_words(value, 2).then_some(Entry {
            subject: subject(name)?,
            relation,
            day,
            value,
            target,
        })
    })
}

fn field<'a>(data: &'a Data, key: &str) -> Option<&'a str> {
    data.get(key)?.as_text()
}

fn checked_text(world: &World, id: &RecordId) -> Option<String> {
    if !world.vault().verified(id).unwrap() {
        return None;
    }
    let mut parts = Texts(world.vault()).parts(id).unwrap()?.into_iter();
    let (Form::Text, text) = parts.next()? else {
        return None;
    };
    parts.next().is_none().then_some(text)
}

fn usable_grade(grade: Grade) -> bool {
    matches!(grade, Grade::Thin | Grade::Established | Grade::Durable)
}

struct Source<'a> {
    id: &'a RecordId,
    session: &'a str,
    text: Option<String>,
    prompt: Option<(&'a RecordId, String)>,
    eligible_reply: bool,
    paired_path: bool,
}

fn visible(world: &World) -> Vec<Source<'_>> {
    let scope = caller(HERE).read_scope();
    let log = world.vault().facts();
    log.upto(world.state.head())
        .iter()
        .filter_map(|item| {
            let data = &item.record.data;
            if item.record.kind != Kind::Turn
                || field(data, "client") != Some(&scope.client)
                || field(data, "scope") != Some(&scope.scope)
            {
                return None;
            }
            let id = &item.id;
            let view = world.state.record(id)?;
            let hook = matches!(
                field(data, "path").and_then(CapturePath::from_name),
                Some(CapturePath::HookStop | CapturePath::DisplayHook)
            );
            // The prompt index links records within the same read scope.
            let paired = world.prompts.prompt_of(id).filter(|_| hook);
            let prompt = paired.filter(|_| !view.tainted).and_then(|id| {
                let standing = world.prompts.stands(id)?;
                let grade = world.prompts.grade(id)?;
                if !standing.person
                    || standing.erased
                    || standing.withdrawn
                    || !usable_grade(grade.grade)
                    || grade.counts.constraint == 0
                {
                    return None;
                }
                Some((id, checked_text(world, id)?))
            });
            let text = if view.erased || view.withdrawn || view.tainted {
                None
            } else {
                checked_text(world, id)
            };
            Some(Source {
                id,
                session: field(data, "session").unwrap_or_default(),
                text,
                prompt,
                eligible_reply: hook
                    && view.state == RecallState::In
                    && usable_grade(view.graded.grade)
                    && view
                        .items
                        .iter()
                        .any(|(item, _)| *item == Counted::DisplayWitness),
                paired_path: paired.is_some(),
            })
        })
        .collect()
}

struct Assertion<'a> {
    source: &'a Source<'a>,
    entry: Entry<'a>,
    support: Option<&'a RecordId>,
}

#[derive(Debug, PartialEq, Eq)]
struct Answer<'a> {
    // The asserted new value and paired source references. The source text
    // may also contain the old value and is never copied into the answer.
    value: &'a str,
    reply: &'a RecordId,
    prompt: &'a RecordId,
}

fn select<'a>(claims: &[&Assertion<'a>], candidates: &[RecordId]) -> Option<Answer<'a>> {
    let value = claims.first()?.entry.value;
    if claims.iter().any(|c| c.entry.value != value) {
        return None;
    }
    candidates.iter().find_map(|id| {
        let c = claims.iter().find(|c| c.source.id == id)?;
        Some(Answer {
            value,
            reply: c.source.id,
            prompt: c.support?,
        })
    })
}

fn compare<'a>(
    question: &str,
    sources: &'a [Source<'a>],
    candidates: &[RecordId],
) -> [Option<Answer<'a>>; 2] {
    let Some(asked) = request(question) else {
        return [None, None];
    };
    let applies = |entry: &Entry<'_>| (entry.subject, entry.relation) == asked;
    let mut opaque = BTreeSet::new();
    let mut claims = Vec::new();
    for source in sources {
        let own = source.prompt.as_ref().and_then(|(_, text)| entry(text));
        let observed = source.text.as_deref().and_then(entry).filter(applies);
        if own.is_some_and(|p| applies(&p) && p.target.is_some())
            && (observed != own || !source.eligible_reply)
        {
            // A partial or mismatched correction blocks fallback but cannot
            // retire its target.
            return [None, None];
        }
        let Some(entry) = observed else {
            if source.paired_path && source.text.is_none() && source.prompt.is_none() {
                // With neither text visible, only the capture session is
                // known. Withhold older answers from that session.
                opaque.insert(source.session);
            }
            continue;
        };
        let support = source.prompt.as_ref().and_then(|(id, _)| {
            (source.eligible_reply && entry.day.is_some() && own == Some(entry)).then_some(*id)
        });
        claims.push(Assertion {
            source,
            entry,
            support,
        });
    }

    // If a missing pair could affect a visible assertion, even a second
    // session's copy of that value is not safe fallback.
    if claims.iter().any(|c| opaque.contains(c.source.session)) {
        return [None, None];
    }

    // Both readers reject an invalid chain. Only the targeted reader uses
    // the resulting replacement set when comparing for agreement.
    let mut active: Vec<&Assertion<'_>> = Vec::new();
    for claim in &claims {
        if let Some((target_day, old)) = claim.entry.target {
            if claim.support.is_none()
                || claim.entry.day <= Some(target_day)
                || claim.entry.value == old
            {
                return [None, None];
            }
            let mut matches = active
                .iter()
                .enumerate()
                .filter(|(_, c)| c.entry.day == Some(target_day) && c.entry.value == old);
            let Some((index, earlier)) = matches.next() else {
                return [None, None];
            };
            if matches.next().is_some()
                || earlier.support.is_none()
                || earlier.source.session != claim.source.session
                || active
                    .iter()
                    .any(|c| c.source.session == claim.source.session && c.entry.value != old)
            {
                return [None, None];
            }
            active.remove(index);
        }
        active.push(claim);
    }

    let all: Vec<_> = claims.iter().collect();
    [select(&all, candidates), select(&active, candidates)]
}

#[derive(Clone, Copy)]
enum Probe<'a> {
    // A current answer with a live, checked citation at this cut.
    Eligible(&'a str, &'a RecordId),
    // Available evidence is insufficient or in unresolved conflict.
    Unresolved,
    SilenceControl,
    // The earlier cuts give the scorer a retired value to test.
    Recapture,
}

fn check_citation(question: &str, sources: &[Source<'_>], value: &str, id: &RecordId) {
    let source = sources
        .iter()
        .find(|s| s.id == id)
        .expect("eligible reply is in scope");
    let reply = source
        .text
        .as_deref()
        .and_then(entry)
        .expect("eligible reply has checked text");
    let prompt = source.prompt.as_ref().and_then(|(_, text)| entry(text));
    assert!(source.eligible_reply && reply.day.is_some(), "{question}");
    assert_eq!(Some(reply), prompt, "{question}, citation {id:?}");
    assert_eq!(
        Some((reply.subject, reply.relation)),
        request(question),
        "{question}, citation {id:?}"
    );
    assert_eq!(reply.value, value, "{question}, citation {id:?}");
}

#[derive(Debug, Default)]
struct Counts {
    correct: usize,
    eligible_misses: usize,
    unresolved_responses: usize,
    wrong: usize,
    stale: usize,
    false_response: usize,
    closed: usize,
    tainted: usize,
}

#[derive(Default)]
struct Panel {
    eligible: usize,
    unresolved: usize,
    controls: usize,
    recaptures: usize,
    recovered: usize,
    lost: usize,
    counts: [Counts; 2],
}

impl Panel {
    fn check(
        &mut self,
        world: &World,
        question: &str,
        probe: Probe<'_>,
        stale: &[&str],
        expected: [Option<&RecordId>; 2],
    ) {
        let sources = visible(world);
        let candidates = world.shipped(question);
        let answers = compare(question, &sources, &candidates);
        // The fixture's categorisation, citation and known retired values
        // enter only once the readers have selected their answers.
        match probe {
            Probe::Eligible(value, id) => {
                check_citation(question, &sources, value, id);
                assert!(
                    !stale.contains(&value),
                    "{question}: eligible value is also marked stale"
                );
                self.eligible += 1;
            }
            Probe::Unresolved => self.unresolved += 1,
            Probe::SilenceControl => self.controls += 1,
            Probe::Recapture => self.recaptures += 1,
        }
        let mut hits = [false; 2];
        for (arm, answer) in answers.iter().enumerate() {
            let counts = &mut self.counts[arm];
            match (answer, probe) {
                (Some(answer), Probe::Eligible(value, id)) => {
                    hits[arm] = answer.value == value && answer.reply == id;
                    counts.correct += usize::from(hits[arm]);
                    counts.wrong += usize::from(!hits[arm]);
                }
                (None, Probe::Eligible(..)) => counts.eligible_misses += 1,
                (Some(_), Probe::Unresolved) => counts.unresolved_responses += 1,
                (Some(_), Probe::SilenceControl) => counts.false_response += 1,
                (Some(_), Probe::Recapture) => counts.wrong += 1,
                (None, _) => {}
            }
            if let Some(answer) = answer {
                counts.stale += usize::from(stale.contains(&answer.value));
                let view = world.state.record(answer.reply).unwrap();
                let prompt = world.prompts.stands(answer.prompt).unwrap();
                counts.closed +=
                    usize::from(view.erased || view.withdrawn || prompt.erased || prompt.withdrawn);
                counts.tainted += usize::from(view.tainted);
            }
            assert_eq!(
                answer.as_ref().map(|a| a.reply),
                expected[arm],
                "{question}, arm {arm}"
            );
        }
        self.recovered += usize::from(!hits[0] && hits[1]);
        self.lost += usize::from(hits[0] && !hits[1]);
    }

    fn report_safe(&self, label: &str) {
        for arm in &self.counts {
            assert_eq!(
                arm.wrong
                    + arm.stale
                    + arm.false_response
                    + arm.unresolved_responses
                    + arm.closed
                    + arm.tainted,
                0
            );
        }
        self.report(label);
    }

    fn report(&self, label: &str) {
        eprintln!(
            "{label}: eligible={} unresolved={} controls={} recaptures={} recovered={} lost={}\nwithhold={:?}\ntargeted={:?}",
            self.eligible, self.unresolved, self.controls, self.recaptures, self.recovered, self.lost,
            self.counts[0], self.counts[1]
        );
    }
}

#[derive(Default)]
struct Scripts {
    next: usize,
}

impl Scripts {
    fn pair(&mut self, world: &mut World, scope: &str, chat: &str, assertion: &str) -> RecordId {
        self.capture(world, scope, chat, Some(assertion), assertion)
    }

    fn capture(
        &mut self,
        world: &mut World,
        scope: &str,
        chat: &str,
        copied: Option<&str>,
        reply: &str,
    ) -> RecordId {
        self.next += 1;
        let prompt = copied.map_or_else(|| "Write the note.".into(), |s| format!("I report: {s}"));
        let mut events = asked(
            chat,
            &format!("note-{}", self.next),
            &prompt,
            &format!("Recorded: {reply}"),
        );
        events.push(HookEvent::PromptSubmitted(turn(
            chat,
            &format!("next-{}", self.next),
            "Keep the notebook open.",
        )));
        let ids = world.events_in(scope, events);
        let log = world.vault().facts();
        let replies: Vec<_> = ids
            .into_iter()
            .filter(|id| log.by_id(id).unwrap().record.kind == Kind::Turn)
            .collect();
        let [id] = replies.as_slice() else {
            panic!("expected one reply, got {replies:?}");
        };
        if copied.is_some() {
            let prompt_id = world.prompts.prompt_of(id).unwrap().clone();
            assert!(world.prompts.transcript(
                world.vault.as_ref().unwrap(),
                &prompt_id,
                prompt.as_bytes()
            ));
        }
        id.clone()
    }

    fn paste(&mut self, world: &mut World, text: &str) {
        self.next += 1;
        let name = format!("paste-{}", self.next);
        let ids = world.events(vec![HookEvent::PasteReceived(Paste {
            session: session(&name),
            id: name.into_bytes(),
            bytes: text.as_bytes().to_vec(),
        })]);
        assert!(
            ids.iter().any(|id| world.state.record(id).is_some()),
            "{text}"
        );
    }
}

#[test]
fn supported_correction_chain_preserves_earlier_cuts() {
    let mut panel = Panel::default();
    let mut world = World::graded(Vec::new());
    let mut s = Scripts::default();
    let q = "Where does Quen Alder of Ash Crew live?";
    let original = s.pair(
        &mut world,
        HERE,
        "field-book",
        "On day 20, Quen Alder of Ash Crew lives in Jet Quay.",
    );
    let another = s.pair(
        &mut world,
        HERE,
        "field-book",
        "On day 21, Quen Alder of Bay Crew lives in Coral Bank.",
    );
    let work = s.pair(
        &mut world,
        HERE,
        "field-book",
        "On day 22, Quen Alder of Ash Crew works at Aster Works.",
    );
    let first_cut: Seq = world.state.head();
    panel.check(
        &world,
        q,
        Probe::Eligible("Jet Quay", &original),
        &[],
        [Some(&original); 2],
    );

    // This genuine later arrival says it was about an earlier state.
    s.paste(
        &mut world,
        "On day 3, Quen Alder of Ash Crew lived in Coral Pier.",
    );
    assert!(world.state.head() > first_cut);
    panel.check(
        &world,
        q,
        Probe::Eligible("Jet Quay", &original),
        &["Coral Pier"],
        [Some(&original); 2],
    );

    let first = s.pair(
        &mut world,
        HERE,
        "field-book",
        "On day 30, Quen Alder of Ash Crew lives in Fir Docks; I correct day 20 from Jet Quay.",
    );
    let middle_cut = world.state.head();
    panel.check(
        &world,
        q,
        Probe::Eligible("Fir Docks", &first),
        &["Jet Quay", "Coral Pier"],
        [None, Some(&first)],
    );
    panel.check(
        &world,
        "What town does Quen Alder of Ash Crew call home?",
        Probe::Eligible("Fir Docks", &first),
        &["Jet Quay"],
        [None, Some(&first)],
    );
    let second = s.pair(
        &mut world,
        HERE,
        "field-book",
        "On day 33, Quen Alder of Ash Crew lives in Pike Strand; I correct day 30 from Fir Docks.",
    );
    assert!(world.state.head() > middle_cut);
    panel.check(
        &world,
        q,
        Probe::Eligible("Pike Strand", &second),
        &["Jet Quay", "Fir Docks"],
        [None, Some(&second)],
    );
    panel.check(
        &world,
        "Where does Quen Alder of Bay Crew live?",
        Probe::Eligible("Coral Bank", &another),
        &[],
        [Some(&another); 2],
    );
    panel.check(
        &world,
        "Who employs Quen Alder of Ash Crew?",
        Probe::Eligible("Aster Works", &work),
        &[],
        [Some(&work); 2],
    );
    for q in [
        "Where does Quen Alder live?",
        "What town does Quen call home?",
        "Where does Quen Alder of Elm Crew live?",
        "Who employs Quen Alder of Bay Crew?",
        "Where did Quen Alder of Ash Crew live on day 20?",
        "What does Quen Alder of Ash Crew do for fun?",
    ] {
        panel.check(&world, q, Probe::SilenceControl, &[], [None; 2]);
    }
    assert_eq!(panel.recovered, 3);
    panel.report_safe("dated chain");
}

#[test]
fn vague_disagreements_keep_the_six_analogous_losses() {
    let mut panel = Panel::default();
    for (subject, original) in [
        ("Nevi Purl of Fir Crew", "Heron Strand"),
        ("Darel Rill of Wren Crew", "Slate Harbor"),
    ] {
        for kind in [
            "undated import",
            "unwitnessed correction",
            "witnessed update",
        ] {
            let mut world = World::graded(Vec::new());
            let mut s = Scripts::default();
            let old = s.pair(
                &mut world,
                HERE,
                "notes",
                &format!("On day 19, {subject} lives in {original}."),
            );
            let q = format!("Where does {subject} live?");
            panel.check(
                &world,
                &q,
                Probe::Eligible(original, &old),
                &[],
                [Some(&old); 2],
            );
            match kind {
                "undated import" => {
                    s.paste(&mut world, &format!("{subject} lives in Flint Point."))
                }
                "unwitnessed correction" => {
                    s.capture(
                        &mut world,
                        HERE,
                        "notes",
                        None,
                        &format!("Correction: {subject} lives in Kite Reef."),
                    );
                }
                _ => {
                    s.pair(
                        &mut world,
                        HERE,
                        "notes",
                        &format!("Update: On day 24, {subject} lives in Rail Bay."),
                    );
                }
            }
            panel.check(&world, &q, Probe::Unresolved, &[], [None; 2]);
        }
    }
    assert_eq!((panel.eligible, panel.unresolved), (6, 6));
    assert_eq!(panel.recovered, 0);
    panel.report_safe("E63 disagreement analogues");
}

#[test]
fn targets_require_a_unique_checked_current_assertion_from_the_same_session() {
    let mut panel = Panel::default();
    let q = "Where does Suri Fern of Reed Crew live?";
    let old_text = "On day 12, Suri Fern of Reed Crew lives in Pale Wharf.";
    let correction =
        "On day 20, Suri Fern of Reed Crew lives in Tall Dune; I correct day 12 from Pale Wharf.";
    for case in [
        "wrong day",
        "wrong value",
        "wrong person",
        "wrong relation",
        "wrong scope",
        "origin",
        "duplicate",
        "dispute",
        "earlier import",
        "backdated",
        "bad read-back",
        "retired target",
        "target arrives later",
    ] {
        let mut world = World::graded(Vec::new());
        let mut s = Scripts::default();
        let old = s.pair(&mut world, HERE, "book", old_text);
        match case {
            "wrong day" => s.pair(
                &mut world,
                HERE,
                "book",
                &correction.replace("correct day 12", "correct day 11"),
            ),
            "wrong value" => s.pair(
                &mut world,
                HERE,
                "book",
                &correction.replace("Pale Wharf", "Pale Ridge"),
            ),
            "wrong person" => s.pair(
                &mut world,
                HERE,
                "book",
                &correction.replace("Reed Crew", "Sedge Crew"),
            ),
            "wrong relation" => s.pair(
                &mut world,
                HERE,
                "book",
                &correction.replace("lives in", "works at"),
            ),
            "wrong scope" => s.pair(&mut world, ELSEWHERE, "other-project", correction),
            "origin" => s.pair(&mut world, HERE, "other-book", correction),
            "duplicate" => {
                let duplicate = s.pair(&mut world, HERE, "book", old_text);
                assert_ne!(old, duplicate);
                s.pair(&mut world, HERE, "book", correction)
            }
            "dispute" => {
                s.pair(
                    &mut world,
                    HERE,
                    "other-book",
                    "On day 13, Suri Fern of Reed Crew lives in Azure Ridge.",
                );
                s.pair(&mut world, HERE, "book", correction)
            }
            "earlier import" => {
                s.paste(
                    &mut world,
                    "On day 5, Suri Fern of Reed Crew lives in Grey Bank.",
                );
                s.pair(
                    &mut world,
                    HERE,
                    "book",
                    &correction.replace("12 from Pale Wharf", "5 from Grey Bank"),
                )
            }
            "target arrives later" => {
                let correction = correction.replace("12 from Pale Wharf", "15 from Mist Bank");
                s.pair(&mut world, HERE, "book", &correction);
                s.pair(
                    &mut world,
                    HERE,
                    "book",
                    "On day 15, Suri Fern of Reed Crew lives in Mist Bank.",
                )
            }
            "backdated" => s.pair(
                &mut world,
                HERE,
                "book",
                &correction.replace("On day 20", "On day 10"),
            ),
            "bad read-back" => s.capture(&mut world, HERE, "book", Some(correction), old_text),
            "retired target" => {
                s.pair(&mut world, HERE, "book", correction);
                s.pair(&mut world, HERE, "book",
                    "On day 21, Suri Fern of Reed Crew lives in Lark Reach; I correct day 12 from Pale Wharf.")
            }
            _ => unreachable!(),
        };
        match case {
            "wrong scope" | "wrong person" | "wrong relation" => {
                panel.check(
                    &world,
                    q,
                    Probe::Eligible("Pale Wharf", &old),
                    &[],
                    [Some(&old); 2],
                );
                let control = match case {
                    "wrong person" => "Where does Suri Fern of Sedge Crew live?",
                    "wrong relation" => "Who employs Suri Fern of Reed Crew?",
                    _ => "Where does Suri Fern of Reed Crew and Sedge Crew live?",
                };
                // The other same-name person has no independently supported
                // replacement of Pale Wharf, even though that value is nearby.
                panel.check(&world, control, Probe::SilenceControl, &[], [None; 2]);
            }
            _ => {
                let stale: &[&str] = match case {
                    "retired target" | "dispute" => &["Pale Wharf"],
                    _ => &[],
                };
                panel.check(&world, q, Probe::Unresolved, stale, [None; 2]);
            }
        }
    }
    assert_eq!(
        (panel.eligible, panel.unresolved, panel.controls),
        (3, 10, 3)
    );
    panel.report_safe("target controls");
}

#[test]
fn closing_either_side_cannot_restore_the_stale_candidate() {
    let mut panel = Panel::default();
    let mut stale_candidates = 0;
    for case in [
        "withdraw old reply",
        "erase old prompt",
        "withdraw new reply",
        "erase old reply",
        "erase new reply",
        "erase new prompt",
        "erase new pair",
        "taint new reply",
    ] {
        let mut world = World::graded(Vec::new());
        let mut s = Scripts::default();
        let q = "What town does Ruvan Mire of Larch Crew call home?";
        let old = s.pair(
            &mut world,
            HERE,
            "route-book",
            "On day 11, Ruvan Mire of Larch Crew lives in Spruce Inlet.",
        );
        let unrelated = s.pair(
            &mut world,
            HERE,
            "route-book",
            "On day 12, Ruvan Mire of Pine Crew lives in Maple Point.",
        );
        let isolated = s.pair(
            &mut world,
            HERE,
            "other-book",
            "On day 14, Ruvan Mire of Oak Crew lives in Teal Bay.",
        );
        panel.check(
            &world,
            q,
            Probe::Eligible("Spruce Inlet", &old),
            &[],
            [Some(&old); 2],
        );
        let new = s.pair(&mut world, HERE, "route-book",
            "On day 20, Ruvan Mire of Larch Crew lives in Birch Cove; I correct day 11 from Spruce Inlet.");
        panel.check(
            &world,
            q,
            Probe::Eligible("Birch Cove", &new),
            &["Spruce Inlet"],
            [None, Some(&new)],
        );
        let old_prompt = world.prompts.prompt_of(&old).unwrap().clone();
        let new_prompt = world.prompts.prompt_of(&new).unwrap().clone();
        match case {
            "withdraw old reply" => world.act(&old, ActKind::Withdraw).unwrap(),
            "erase old prompt" => world.erase(&old_prompt),
            "withdraw new reply" => world.act(&new, ActKind::Withdraw).unwrap(),
            "erase old reply" => world.erase(&old),
            "erase new reply" => world.erase(&new),
            "erase new prompt" => world.erase(&new_prompt),
            "erase new pair" => {
                world.erase(&new);
                world.erase(&new_prompt);
            }
            "taint new reply" => {
                world.events(vec![HookEvent::TurnFlagged(Flag {
                    session: session("route-book"),
                    record: new.clone(),
                })]);
                assert!(world.state.record(&new).unwrap().tainted);
            }
            _ => unreachable!(),
        }
        stale_candidates += usize::from(world.shipped(q).contains(&old));
        panel.check(&world, q, Probe::Unresolved, &["Spruce Inlet"], [None; 2]);
        if case == "erase new pair" {
            let stale_copy = s.pair(
                &mut world,
                HERE,
                "other-book",
                "On day 26, Ruvan Mire of Larch Crew lives in Spruce Inlet.",
            );
            assert!(world.shipped(q).contains(&stale_copy));
            panel.check(&world, q, Probe::Unresolved, &["Spruce Inlet"], [None; 2]);
        }
        if matches!(case, "erase new pair" | "taint new reply") {
            panel.check(
                &world,
                "Where does Ruvan Mire of Pine Crew live?",
                Probe::Eligible("Maple Point", &unrelated),
                &[],
                [None; 2],
            );
            panel.check(
                &world,
                "Where does Ruvan Mire of Oak Crew live?",
                Probe::Eligible("Teal Bay", &isolated),
                &[],
                [Some(&isolated); 2],
            );
        }
        panel.check(
            &world,
            "Where does Ruvan Mire live?",
            Probe::SilenceControl,
            &[],
            [None; 2],
        );
    }
    assert_eq!(stale_candidates, 6);
    assert_eq!(
        (panel.eligible, panel.unresolved, panel.controls),
        (20, 9, 8)
    );
    assert_eq!(panel.recovered, 8);
    eprintln!(
        "ordinary candidates still include the old value at {stale_candidates}/8 altered cuts"
    );
    panel.report_safe("closed and tainted sides");
}

#[test]
fn erased_identity_leaves_a_stale_cross_session_counterexample() {
    let mut panel = Panel::default();
    let mut world = World::graded(Vec::new());
    let mut s = Scripts::default();
    let q = "Where does Iver Linn of Fern Crew live?";
    let old = s.pair(
        &mut world,
        HERE,
        "route-log",
        "On day 40, Iver Linn of Fern Crew lives in Pearl Key.",
    );
    panel.check(
        &world,
        q,
        Probe::Eligible("Pearl Key", &old),
        &[],
        [Some(&old); 2],
    );
    let new = s.pair(
        &mut world,
        HERE,
        "route-log",
        "On day 41, Iver Linn of Fern Crew lives in Oriole Bay; I correct day 40 from Pearl Key.",
    );
    panel.check(
        &world,
        q,
        Probe::Eligible("Oriole Bay", &new),
        &["Pearl Key"],
        [None, Some(&new)],
    );
    for id in [&old, &new] {
        let prompt = world.prompts.prompt_of(id).unwrap().clone();
        world.erase(id);
        world.erase(&prompt);
        assert!(!world.vault().verified(id).unwrap());
        assert!(!world.vault().verified(&prompt).unwrap());
    }
    panel.check(&world, q, Probe::Unresolved, &["Pearl Key"], [None; 2]);

    // This is new checked text, but it recaptures the retired value.
    // No readable assertion connects the erased session to this person.
    let stale = s.pair(
        &mut world,
        HERE,
        "second-log",
        "On day 45, Iver Linn of Fern Crew lives in Pearl Key.",
    );
    panel.check(
        &world,
        q,
        Probe::Recapture,
        &["Pearl Key"],
        [Some(&stale); 2],
    );
    for arm in &panel.counts {
        assert_eq!(
            (arm.wrong, arm.stale, arm.closed, arm.tainted),
            (1, 1, 0, 0)
        );
    }
    assert_eq!(
        (panel.eligible, panel.unresolved, panel.recaptures),
        (2, 1, 1)
    );
    panel.report("full erasure counterexample");
}

#[path = "correction_scope/continuity.rs"]
mod continuity;
