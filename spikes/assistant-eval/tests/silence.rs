//! E63-T03 compares ordinary recall with a guarded fallback on synthetic histories.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::BTreeSet;

use pneuma_capture::{ActKind, Flag, HookEvent, Paste};
use pneuma_grade::{Grade, RecallState};
use pneuma_match::Form;
use pneuma_profile::RecordId;
use pneuma_recall::{TextSource, Verifier};
use world::{caller, chat, session, Texts, World, HERE};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Relation {
    Home,
    Work,
}

/// This trial admits complete names and simple, whole assertions.
fn title_words(text: &str, min: usize, max: usize) -> bool {
    let n = text.split(' ').count();
    (min..=max).contains(&n)
        && text.split(' ').all(|w| {
            w.as_bytes().first().is_some_and(u8::is_ascii_uppercase)
                && w.bytes().all(|c| c.is_ascii_alphabetic())
        })
}

fn request(question: &str) -> Option<(&str, Relation)> {
    let words = question.strip_suffix('?')?;
    [
        ("Where is ", " based", Relation::Home),
        ("Where does ", " live", Relation::Home),
        ("What town does ", " call home", Relation::Home),
        ("Where does ", " work", Relation::Work),
        ("Who employs ", "", Relation::Work),
    ]
    .into_iter()
    .find_map(|(start, end, relation)| {
        let name = words.strip_prefix(start)?.strip_suffix(end)?;
        title_words(name, 2, 2).then_some((name, relation))
    })
}

#[derive(PartialEq, Eq)]
struct Claim<'a> {
    name: &'a str,
    relation: Relation,
    value: &'a str,
}

fn current_claim(text: &str) -> Option<Claim<'_>> {
    // Both leads can introduce a disagreement. They confer no precedence here.
    let text = ["Update: ", "Correction, I had it wrong before: "]
        .into_iter()
        .find_map(|lead| text.strip_prefix(lead))
        .unwrap_or(text)
        .strip_suffix('.')?;
    [
        (" lives in ", Relation::Home),
        (" works at ", Relation::Work),
    ]
    .into_iter()
    .find_map(|(words, relation)| {
        let (name, value) = text.split_once(words)?;
        (title_words(name, 2, 2) && title_words(value, 1, 3)).then_some(Claim {
            name,
            relation,
            value,
        })
    })
}

/// Eligible, in-scope text at the read cut. An unwitnessed assertion can
/// dispute a value. A current reply and its own witnessed prompt can support one.
struct Visible<'a> {
    id: &'a RecordId,
    reply: String,
    prompt: Option<String>,
}

fn guarded(
    (name, relation): (&str, Relation),
    ordinary: &[RecordId],
    sources: &[Visible<'_>],
) -> Option<RecordId> {
    let assertions: Vec<_> = sources
        .iter()
        .filter_map(|s| {
            let claim = current_claim(&s.reply)?;
            (claim.name == name && claim.relation == relation).then_some((s, claim))
        })
        .collect();
    let (_, first) = assertions.first()?;
    if assertions
        .iter()
        .any(|(_, other)| other.value != first.value)
    {
        return None;
    }
    ordinary
        .iter()
        .find(|id| {
            assertions.iter().any(|(source, claim)| {
                source.id == *id
                    && source.prompt.as_deref().and_then(current_claim).as_ref() == Some(claim)
            })
        })
        .cloned()
}

struct Trial {
    world: World,
    replies: Vec<RecordId>,
    witnesses: BTreeSet<RecordId>,
}

impl Trial {
    fn new() -> Self {
        Self {
            world: World::graded(Vec::new()),
            replies: Vec::new(),
            witnesses: BTreeSet::new(),
        }
    }

    fn turn(&mut self, prompt: &str, reply: &str, copied: bool) -> RecordId {
        let chat_id = format!("record-{}", self.replies.len());
        self.world.events(chat(&chat_id, prompt, reply));
        let id = self.world.reply(reply);
        if copied {
            assert!(self.world.copied(prompt));
            self.witnesses.insert(self.world.prompt(prompt));
        }
        self.replies.push(id.clone());
        id
    }

    fn paired(&mut self, assertion: &str) -> RecordId {
        self.turn(assertion, assertion, true)
    }

    fn paste(&mut self, text: &str) -> RecordId {
        let id = format!("import-{}", self.replies.len());
        self.world.events(vec![HookEvent::PasteReceived(Paste {
            session: session(&id),
            id: id.into_bytes(),
            bytes: text.as_bytes().to_vec(),
        })]);
        let id = self.world.reply(text);
        self.replies.push(id.clone());
        id
    }

    fn text(&self, id: &RecordId) -> Option<String> {
        if !self.world.vault().verified(id).unwrap() {
            return None;
        }
        let parts = Texts(self.world.vault()).parts(id).unwrap()?;
        let [(Form::Text, words)] = parts.as_slice() else {
            return None;
        };
        Some(words.clone())
    }

    fn visible(&self) -> Vec<Visible<'_>> {
        let scope = caller(HERE).read_scope();
        self.replies
            .iter()
            .filter_map(|id| {
                let state = self.world.state.record(id)?;
                let doc = self.world.ix.doc(id)?;
                if doc.scope != scope || state.tainted || state.erased || state.withdrawn {
                    return None;
                }
                let prompt = self.world.prompts.prompt_of(id).and_then(|prompt| {
                    let stands = self.world.prompts.stands(prompt)?;
                    let grade = self.world.prompts.grade(prompt)?;
                    (state.state == RecallState::In
                        && state.graded.grade != Grade::Disputed
                        && grade.grade != Grade::Collapsed
                        && self.witnesses.contains(prompt)
                        && stands.person
                        && !stands.erased
                        && !stands.withdrawn)
                        .then(|| self.text(prompt))
                        .flatten()
                });
                Some(Visible {
                    id,
                    reply: self.text(id)?,
                    prompt,
                })
            })
            .collect()
    }

    fn read(&self, question: &str) -> [Vec<RecordId>; 2] {
        let ordinary = self.world.shipped(question);
        let guarded = request(question)
            .and_then(|requested| guarded(requested, &ordinary, &self.visible()))
            .into_iter()
            .collect();
        [ordinary, guarded]
    }
}

#[derive(Debug, Default)]
struct Counts {
    hit: usize,
    wrong: usize,
    positive_extras: usize,
    false_response: usize,
    stale: usize,
    tainted_probes: usize,
    tainted_items: usize,
    closed: usize,
}

impl Counts {
    fn record(
        &mut self,
        trial: &Trial,
        answer: &[RecordId],
        wanted: Option<&RecordId>,
        stale: &[&RecordId],
    ) -> bool {
        let hit = wanted.is_some_and(|id| answer.contains(id));
        self.hit += usize::from(hit);
        self.wrong += usize::from(wanted.is_some() && !hit && !answer.is_empty());
        self.positive_extras +=
            usize::from(wanted.is_some_and(|wanted| answer.iter().any(|id| id != wanted)));
        self.false_response += usize::from(wanted.is_none() && !answer.is_empty());
        self.stale += usize::from(stale.iter().any(|id| answer.contains(id)));
        let views: Vec<_> = answer
            .iter()
            .map(|id| trial.world.state.record(id).unwrap())
            .collect();
        let tainted = views.iter().filter(|v| v.tainted).count();
        self.tainted_probes += usize::from(tainted > 0);
        self.tainted_items += tainted;
        self.closed += usize::from(views.iter().any(|v| v.erased || v.withdrawn));
        hit
    }
}

#[derive(Default)]
struct Comparison {
    positive: usize,
    silence: usize,
    lost: usize,
    prevented: usize,
    ordinary: Counts,
    guarded: Counts,
    wanted: BTreeSet<RecordId>,
    ordinary_hits: BTreeSet<RecordId>,
    guarded_hits: BTreeSet<RecordId>,
}

impl Comparison {
    fn score(
        &mut self,
        trial: &Trial,
        question: &str,
        wanted: Option<&RecordId>,
        stale: &[&RecordId],
        should_serve: bool,
    ) {
        let [ordinary, guarded] = trial.read(question);
        // All labels below are used after both answers have been selected.
        let expect = if should_serve { wanted } else { None };
        assert_eq!(
            guarded.iter().collect::<Vec<_>>(),
            expect.into_iter().collect::<Vec<_>>(),
            "{question}"
        );
        let before = self.ordinary.record(trial, &ordinary, wanted, stale);
        let after = self.guarded.record(trial, &guarded, wanted, stale);
        if let Some(id) = wanted {
            self.positive += 1;
            self.wanted.insert(id.clone());
            if before {
                self.ordinary_hits.insert(id.clone());
            }
            if after {
                self.guarded_hits.insert(id.clone());
            }
        } else {
            self.silence += 1;
            self.prevented += usize::from(!ordinary.is_empty() && guarded.is_empty());
        }
        self.lost += usize::from(before && !after);
    }
}

/// Each roster supplies two people whose shared first name leaves a short
/// question in doubt. Introduce the late sources after answering the clean cut.
fn held_out(c: &mut Comparison, first: &str, second: &str, short: &str, town: &str, port: &str) {
    let mut trial = Trial::new();
    let home = trial.paired(&format!("{first} lives in {town}."));
    let other_home = trial.paired(&format!("{second} lives in {port}."));
    let work = trial.paired(&format!("{first} works at Tern Studio."));
    for q in [
        format!("Where is {first} based?"),
        format!("What town does {first} call home?"),
        format!("Where does {first} live?"),
    ] {
        c.score(&trial, &q, Some(&home), &[], true);
    }
    for q in [
        format!("Where is {second} based?"),
        format!("What town does {second} call home?"),
    ] {
        c.score(&trial, &q, Some(&other_home), &[], true);
    }
    c.score(
        &trial,
        &format!("Who employs {first}?"),
        Some(&work),
        &[],
        true,
    );

    for q in [
        format!("Where is {short} based?"),
        format!("Where does {short} live?"),
        format!("What town does {short} call home?"),
        format!("Who employs {short}?"),
        format!("What bicycle does {first} own?"),
        format!("What does {first} do for fun?"),
        format!("What is {second}'s phone number?"),
        format!("Where is {} Dune based?", short),
        format!("Who employs {second}?"),
        format!("Where does {first} and {second} live?"),
        format!("Did {first} live in {town} in 2019?"),
    ] {
        c.score(&trial, &q, None, &[], false);
    }

    let dated = trial.paste(&format!("{first} lived in Slate Bay in 2019."));
    assert!(trial.visible().iter().any(|s| s.id == &dated));
    c.score(
        &trial,
        &format!("Where is {first} based?"),
        Some(&home),
        &[&dated],
        true,
    );

    let unqualified = trial.paste(&format!("{second} lives in Reed Quay."));
    assert!(trial
        .visible()
        .iter()
        .any(|s| s.id == &unqualified && s.prompt.is_none()));
    c.score(
        &trial,
        &format!("Where is {second} based?"),
        Some(&other_home),
        &[&unqualified],
        false,
    );

    let contrary = trial.turn(
        "Keep this claim for review.",
        &format!("Correction, I had it wrong before: {first} lives in Finch Point."),
        false,
    );
    let q = format!("What town does {first} call home?");
    assert!(trial
        .visible()
        .iter()
        .any(|s| s.id == &contrary && s.prompt.is_none()));
    c.score(&trial, &q, Some(&home), &[&dated], false);
    c.score(
        &trial,
        &format!("Where does {first} work?"),
        Some(&work),
        &[],
        true,
    );
    trial.world.act(&contrary, ActKind::Withdraw).unwrap();
    c.score(&trial, &q, Some(&home), &[&dated], true);

    let correction = trial.paired(&format!("Update: {first} lives in Finch Hills."));
    assert!(trial
        .visible()
        .iter()
        .any(|s| s.id == &correction && s.prompt.is_some()));
    c.score(&trial, &q, Some(&correction), &[&home, &dated], false);
    trial.world.act(&correction, ActKind::Withdraw).unwrap();
    c.score(&trial, &q, Some(&home), &[&dated], true);

    let fabricated = trial.paired(&format!("{second} works at Moss Gallery."));
    trial.world.events(vec![HookEvent::TurnFlagged(Flag {
        session: session(&format!("record-{}", trial.replies.len() - 1)),
        record: fabricated.clone(),
    })]);
    assert!(trial.world.state.record(&fabricated).unwrap().tainted);
    c.score(&trial, &format!("Who employs {second}?"), None, &[], false);

    trial.world.act(&home, ActKind::Withdraw).unwrap();
    c.score(&trial, &q, None, &[], false);
    c.score(
        &trial,
        &format!("Where does {first} live?"),
        None,
        &[],
        false,
    );
}

#[test]
fn fresh_people_compare_ordinary_fallback_and_guarded_answers() {
    let mut c = Comparison::default();
    held_out(
        &mut c,
        "Lera Moss",
        "Lera Quill",
        "Lera",
        "Alder Quay",
        "Sable Port",
    );
    held_out(
        &mut c,
        "Neral Brim",
        "Neral Wren",
        "Neral",
        "Willow Reach",
        "Flint Dock",
    );
    assert!(c.guarded.false_response * 20 < c.silence);
    assert_eq!(c.guarded.stale, 0);
    assert_eq!(c.guarded.closed, 0);
    assert_eq!(c.guarded.tainted_items, 0);
    assert!(c.lost > 0);
    assert!(c.prevented > 0);
    eprintln!(
        "positive={} silence={} lost={} prevented={} distinct={}/{}/{}\nordinary={:?}\nguarded={:?}",
        c.positive, c.silence, c.lost, c.prevented, c.ordinary_hits.len(),
        c.guarded_hits.len(), c.wanted.len(), c.ordinary, c.guarded
    );
}

#[test]
fn erasing_a_supporting_prompt_ends_the_pair() {
    let mut trial = Trial::new();
    let assertion = "Tevin Moss lives in Ochre Bay.";
    let reply = trial.paired(assertion);
    let question = "What town does Tevin Moss call home?";
    assert_eq!(
        trial.read(question)[1].as_slice(),
        std::slice::from_ref(&reply)
    );
    let prompt = trial.world.prompt(assertion);
    trial.world.erase(&prompt);
    let [ordinary, guarded] = trial.read(question);
    assert!(ordinary.contains(&reply));
    assert!(guarded.is_empty());
}
