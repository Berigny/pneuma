//! E58-T03. Capture, disclosure checks and replay use the prompt-pair
//! fixture. The small grammar and dated answers are a test oracle for E52.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use super::{
    chat, content_hash, mid_chat, one, session, ActKind, BlobState, ExactIndex, Flag, Form, Grade,
    HookEvent, PromptIndex, RecordId, Seq, State, TextSource, Texts, Verifier, World,
};

const FIRST: &str = "From day 2, Robin visits Élan.";
const NEXT: &str = "From day 7, Robin visits Cove.";

#[derive(Clone, Copy, Debug)]
struct Claim {
    subject: &'static str,
    predicate: &'static str,
    value: &'static str,
    from_day: u8,
}

const VISIT: Claim = Claim {
    subject: "Robin",
    predicate: "visits",
    value: "Élan",
    from_day: 2,
};

struct Citation {
    record: RecordId,
    span: Range<usize>,
    hash: String,
}

impl Citation {
    fn new(world: &World, text: &str, word: &str) -> Self {
        let start = text.find(word).unwrap();
        Self {
            record: world.reply(text),
            span: start..start + word.len(),
            hash: content_hash(word.as_bytes()),
        }
    }

    // Authenticate the reply and the exact UTF-8 span, retaining the
    // surrounding words so a quotation cannot lose its attribution.
    fn context(&self, world: &World) -> Option<String> {
        let vault = world.vault();
        if !vault.verified(&self.record).unwrap() {
            return None;
        }
        let parts = Texts(vault).parts(&self.record).unwrap()?;
        let [(Form::Text, text)] = parts.as_slice() else {
            return None;
        };
        let span = text.get(self.span.clone())?;
        (content_hash(span.as_bytes()) == self.hash).then(|| text.clone())
    }

    // Only a complete direct assertion in the fixture's grammar counts.
    // The value must occupy the cited position even if it occurs twice.
    fn supports(&self, world: &World, claim: Claim) -> bool {
        let Some(view) = world.state.record(&self.record) else {
            return false;
        };
        if view.tainted || view.withdrawn || view.erased {
            return false;
        }
        let Some(text) = self.context(world) else {
            return false;
        };
        let prefix = format!(
            "From day {}, {} {} ",
            claim.from_day, claim.subject, claim.predicate
        );
        self.span.start == prefix.len()
            && text.get(self.span.clone()) == Some(claim.value)
            && text == format!("{prefix}{}.", claim.value)
    }
}

#[test]
fn matching_bytes_do_not_establish_a_different_claim() {
    let world = World::of(chat("a", "where", FIRST));
    let citation = Citation::new(&world, FIRST, "Élan");
    assert_eq!(citation.context(&world).as_deref(), Some(FIRST));
    assert!(citation.supports(&world, VISIT));
    for other in [
        Claim {
            subject: "Wren",
            ..VISIT
        },
        Claim {
            predicate: "leaves",
            ..VISIT
        },
        Claim {
            value: "Cove",
            ..VISIT
        },
        Claim {
            from_day: 1,
            ..VISIT
        },
    ] {
        assert!(!citation.supports(&world, other), "{other:?}");
    }
}

#[test]
fn a_negation_quotation_or_correction_cannot_be_cropped_to_a_fact() {
    for text in [
        "From day 2, Robin never visits Élan.",
        "Wren said, “From day 2, Robin visits Élan.”",
        "From day 2, Robin visits Élan. Correction: Robin visits Cove.",
    ] {
        let world = World::of(chat("a", "where", text));
        let citation = Citation::new(&world, text, "Élan");
        assert_eq!(citation.context(&world).as_deref(), Some(text));
        assert!(!citation.supports(&world, VISIT), "{text}");
    }
}

#[test]
fn the_exact_span_must_be_a_whole_value_in_its_own_slot() {
    let text = "From day 2, Élan visits Élan.";
    let world = World::of(chat("a", "where", text));
    let visit = Claim {
        subject: "Élan",
        ..VISIT
    };
    let mut citation = Citation::new(&world, text, "Élan");
    assert_eq!(citation.context(&world).as_deref(), Some(text));
    assert!(!citation.supports(&world, visit));

    let start = text.rfind("Élan").unwrap();
    citation.span = start..start + "Élan".len();
    assert!(citation.supports(&world, visit));
    citation.hash = content_hash(b"changed");
    assert!(citation.context(&world).is_none());
    // Even the right hash of a byte slice cannot make a split scalar valid.
    citation.span.start += 1;
    citation.hash = content_hash(&text.as_bytes()[citation.span.clone()]);
    assert!(citation.context(&world).is_none());
}

// At a fixed knowledge cut, take the latest applicable day for this
// subject and predicate. Equal-day disagreement gives no single answer.
fn robin_visits(
    world: &World,
    claims: &[(&Citation, Claim)],
    day: u8,
    known: Seq,
) -> Option<&'static str> {
    let mut days = BTreeMap::<u8, BTreeSet<&str>>::new();
    for (citation, claim) in claims {
        let source = world.state.record(&citation.record)?;
        if source.seq <= known
            && claim.from_day <= day
            && claim.subject == "Robin"
            && claim.predicate == "visits"
            && citation.supports(world, *claim)
        {
            days.entry(claim.from_day).or_default().insert(claim.value);
        }
    }
    let values = days.last_key_value()?.1;
    (values.len() == 1).then(|| *values.first().unwrap())
}

fn replay(world: &mut World, prompts: PromptIndex) {
    world.ix = ExactIndex::new(world.vault().term_key());
    world.prompts = prompts;
    world.state = State::new(pneuma_decide::shipped().unwrap());
    world.catch_up();
}

#[test]
fn another_subject_or_predicate_cannot_resolve_a_tie() {
    let mut world = World::of(chat("a", "where", FIRST));
    let other_subject = "From day 3, Wren visits Elm.";
    let other_predicate = "From day 4, Robin leaves Port.";
    let conflict = "From day 2, Robin visits Bay.";
    world.events(chat("b", "where", other_subject));
    world.events(chat("c", "where", other_predicate));
    let before = world.state.head();
    world.events(chat("d", "where", conflict));
    let original = Citation::new(&world, FIRST, "Élan");
    let wren = Citation::new(&world, other_subject, "Elm");
    let leaves = Citation::new(&world, other_predicate, "Port");
    let rival = Citation::new(&world, conflict, "Bay");
    let claims = [
        (&original, VISIT),
        (
            &wren,
            Claim {
                subject: "Wren",
                value: "Elm",
                from_day: 3,
                ..VISIT
            },
        ),
        (
            &leaves,
            Claim {
                predicate: "leaves",
                value: "Port",
                from_day: 4,
                ..VISIT
            },
        ),
        (
            &rival,
            Claim {
                value: "Bay",
                ..VISIT
            },
        ),
    ];
    for (citation, claim) in claims {
        assert!(citation.supports(&world, claim));
    }
    assert_eq!(robin_visits(&world, &claims, 5, before), Some("Élan"));
    assert_eq!(robin_visits(&world, &claims, 5, world.state.head()), None);
}

#[test]
fn replay_keeps_sequence_numbers_while_a_different_history_changes_earlier_answers() {
    for (first, second, known_early) in [(FIRST, NEXT, "Élan"), (NEXT, FIRST, "Cove")] {
        let mut world = World::of(chat("a", "where", first));
        let early = world.state.head();
        world.events(chat("b", "update", second));
        let now = world.state.head();
        let original = Citation::new(&world, FIRST, "Élan");
        let update = Citation::new(&world, NEXT, "Cove");
        let later = Claim {
            value: "Cove",
            from_day: 7,
            ..VISIT
        };
        let mut claims = [(&original, VISIT), (&update, later)];
        let answers = |world: &World, claims: &[(&Citation, Claim)]| {
            [
                robin_visits(world, claims, 7, early),
                robin_visits(world, claims, 1, now),
                robin_visits(world, claims, 6, now),
                robin_visits(world, claims, 7, now),
            ]
        };
        let expected = [Some(known_early), None, Some("Élan"), Some("Cove")];
        assert_eq!(answers(&world, &claims), expected);
        claims.reverse();
        assert_eq!(answers(&world, &claims), expected);
        let prompts = PromptIndex::new(world.vault().term_key());
        replay(&mut world, prompts);
        assert_eq!(world.state.head(), now);
        assert_eq!(answers(&world, &claims), expected);
    }
}

#[test]
fn an_earlier_knowledge_cut_respects_current_withdrawal_and_erasure() {
    let mut world = World::of(chat("a", "where", FIRST));
    let citation = Citation::new(&world, FIRST, "Élan");
    let cut = world.state.head();
    let historical = |world: &World| robin_visits(world, &[(&citation, VISIT)], 2, cut);
    assert_eq!(historical(&world), Some("Élan"));
    world.act(&citation.record, ActKind::Withdraw).unwrap();
    assert!(citation.context(&world).is_some());
    assert_eq!(historical(&world), None);
    let prompts = PromptIndex::new(world.vault().term_key());
    replay(&mut world, prompts);
    assert_eq!(historical(&world), None);
    assert!(world.ask("Robin").pairs.is_empty());
    world.act(&citation.record, ActKind::Restore).unwrap();
    assert_eq!(historical(&world), Some("Élan"));
    world.erase(&citation.record);
    assert_eq!(
        world.vault().open_blob(&citation.record).unwrap(),
        (BlobState::Erased, None)
    );
    assert_eq!(historical(&world), None);
    let prompts = PromptIndex::new(world.vault().term_key());
    replay(&mut world, prompts);
    assert_eq!(historical(&world), None);
    assert!(world.ask("Robin").pairs.is_empty());
}

#[test]
fn a_labelled_quote_can_be_read_but_cannot_support_a_claim() {
    let mut world = World::of(chat("a", "where", FIRST));
    let citation = Citation::new(&world, FIRST, "Élan");
    assert!(citation.supports(&world, VISIT));
    world.events(vec![HookEvent::TurnFlagged(Flag {
        session: session("a"),
        record: citation.record.clone(),
    })]);
    let result = world.ask("Robin");
    let reply = one(&result).0;
    assert_eq!(reply.record, citation.record);
    assert!(reply.tainted);
    assert_eq!(citation.context(&world).as_deref(), Some(FIRST));
    assert!(!citation.supports(&world, VISIT));
}

#[test]
fn a_graded_prompt_needs_its_transcript_copy_again_after_replay() {
    let mut world = World::graded(mid_chat(FIRST, "recorded"));
    let head = world.state.head();
    assert!(world.copied(FIRST));
    let before = world.ask("Robin");
    assert_eq!(one(&before).0.record, world.reply("recorded"));
    assert_eq!(world.grade(FIRST).grade, Grade::Established);
    let prompts = PromptIndex::graded(world.vault().term_key());
    replay(&mut world, prompts);
    assert_eq!(world.state.head(), head);
    assert_eq!(world.grade(FIRST).grade, Grade::Collapsed);
    assert!(world.ask("Robin").pairs.is_empty());
    assert!(world.copied(FIRST));
    assert_eq!(world.ask("Robin"), before);
}
