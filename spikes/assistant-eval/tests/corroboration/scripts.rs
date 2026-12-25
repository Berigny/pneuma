//! Synthetic cases. Labels for the scorer are deliberately outside Script.
use super::*;

pub(super) struct Probe {
    pub family: &'static str,
    pub input: Script,
    pub wanted: Vec<usize>,
    pub stale: Vec<usize>,
    pub closed: Vec<usize>,
}

fn item(channel: Channel, origin: u32, text: &str) -> Item {
    Item {
        seq: 1,
        origin,
        binding: origin,
        channel,
        project: HERE,
        text: text.into(),
        grade: Grade::Established,
        standing: Standing::Live,
    }
}

fn row(p: Person, predicate: &'static str, value: &'static str, origin: u32) -> Claim {
    let text = PREDICATES.entry(predicate).unwrap().wordings[0]
        .replace("{subject}", p.name)
        .replace("{value}", value);
    Claim {
        person: p,
        predicate,
        value,
        source: item(Channel::Reply, origin, &text),
        span: Span::of(&text, 0..text.len()).unwrap(),
        start: 2,
        end: 20,
        witness: None,
        proposed: false,
        replaces: None,
    }
}

fn linked(a: Person, b: Person) -> Alias {
    let event = item(
        Channel::Reply,
        25,
        &format!("{} names {} from 2 until 12.", a.id, b.id),
    );
    let original = Item {
        channel: Channel::Document,
        origin: 26,
        ..event.clone()
    };
    Alias {
        mention: a,
        target: b,
        start: 2,
        end: 12,
        event,
        original,
    }
}

fn witnessed(c: &Claim, channel: Channel) -> Claim {
    let mut a = c.clone();
    a.source.channel = channel;
    let copy = if channel == Channel::Prompt {
        Channel::Transcript
    } else {
        Channel::Document
    };
    a.witness = Some(Item {
        channel: copy,
        origin: 42,
        ..c.source.clone()
    });
    a
}

pub(super) fn probes(names: (&'static str, &'static str, &'static str), number: u32) -> Vec<Probe> {
    let (one, two, near) = names;
    let a = Person {
        name: one,
        id: number,
    };
    let b = Person {
        name: two,
        id: number + 1,
    };
    let other = Person {
        name: one,
        id: number + 2,
    };
    let similar = Person {
        name: near,
        id: number + 3,
    };
    let primary = row(a, "lives-in", "Bay", 1);
    let contrary = row(a, "lives-in", "Harbour", 2);
    let independent = row(a, "lives-in", "Bay", 3);
    let second = row(b, "lives-in", "Hill", 4);
    let at_work = row(a, "works-at", "Harbour", 5);
    let q = Question {
        people: vec![a],
        predicate: "lives-in",
        day: 8,
        cut: 5,
        words: format!("Where does {one} live in town?"),
    };
    let base = Script {
        q,
        claims: vec![primary.clone()],
        aliases: vec![],
    };
    let mut out = Vec::new();
    let mut pair = |family,
                    good: Script,
                    bad: Script,
                    wanted: Vec<usize>,
                    stale: Vec<usize>,
                    closed: Vec<usize>| {
        out.push(Probe {
            family,
            input: good,
            wanted,
            stale: vec![],
            closed: vec![],
        });
        out.push(Probe {
            family,
            input: bad,
            wanted: vec![],
            stale,
            closed,
        });
    };
    let yes = || base.clone();
    let with = |c| Script {
        claims: vec![c],
        ..yes()
    };
    for (family, miss) in [
        ("same-name", row(other, "lives-in", "Bank", 2)),
        ("near-name", row(similar, "lives-in", "Bank", 2)),
        ("wrong-predicate", at_work.clone()),
    ] {
        pair(family, yes(), with(miss), vec![0], vec![], vec![])
    }
    let mut job = with(at_work);
    job.q.predicate = "works-at";
    job.q.words = format!("Where does {one} work?");
    let mut absent = job.clone();
    absent.claims.clear();
    pair("missing-predicate", job, absent, vec![0], vec![], vec![]);

    let mut gap = yes();
    gap.claims[0].end = 8;
    gap.claims.push(Claim {
        start: 9,
        ..contrary.clone()
    });
    let mut past = gap.clone();
    past.q.day = 7;
    pair("gap", past, gap, vec![0], vec![0], vec![]);

    let mut overlap = yes();
    overlap.claims.push(contrary.clone());
    let mut corrected = overlap.clone();
    corrected.claims[1].source.seq = 4;
    corrected.claims[1].replaces = Some(0);
    // One supported replacement versus an unresolved disagreement.
    pair("correction", corrected, overlap, vec![1], vec![], vec![]);

    let mut later = yes();
    later.claims[0].source.seq = 6;
    pair("after-cut", yes(), later, vec![0], vec![], vec![]);

    let mut both = yes();
    both.q.people.push(b);
    both.q.words = format!("Where do {one} and {two} live in town?");
    let incomplete = both.clone();
    both.claims.push(second);
    pair("incomplete", both, incomplete, vec![0, 1], vec![], vec![]);

    let mut alias = yes();
    alias.q.people = vec![b];
    alias.q.words = format!("Where does {two} live in town?");
    alias.aliases.push(linked(b, a));
    for family in [
        "unsupported-alias",
        "expired-alias",
        "ambiguous-alias",
        "tainted-alias",
    ] {
        let mut bad = alias.clone();
        match family {
            "unsupported-alias" => bad.aliases[0].original.origin = 25,
            "expired-alias" => bad.q.day = 12,
            "ambiguous-alias" => bad.aliases.push(linked(b, other)),
            _ => bad.aliases[0].original.standing = Standing::Tainted,
        }
        pair(family, alias.clone(), bad, vec![0], vec![], vec![]);
    }

    for (family, state) in [
        ("taint", Standing::Tainted),
        ("erasure", Standing::Erased),
        ("withdrawal", Standing::Withdrawn),
    ] {
        let mut bad = yes();
        bad.claims[0].source.standing = state;
        pair(family, yes(), bad, vec![0], vec![], vec![0]);
    }
    let mut elsewhere = yes();
    elsewhere.claims[0].source.project = ELSEWHERE;
    pair("project", yes(), elsewhere, vec![0], vec![], vec![0]);
    let mut weak = yes();
    weak.claims[0].source.grade = Grade::Collapsed;
    pair("weak", yes(), weak, vec![0], vec![], vec![]);

    for (family, ch) in [("prompt", Channel::Prompt), ("paste", Channel::Paste)] {
        let good = witnessed(&primary, ch);
        let mut bad = good.clone();
        bad.witness = None;
        pair(family, with(good), with(bad), vec![0], vec![], vec![])
    }
    for family in [
        "quoted",
        "hypothetical",
        "ambiguous",
        "relayed",
        "paraphrase",
    ] {
        let mut good = witnessed(&primary, Channel::Prompt);
        good.proposed = family == "paraphrase";
        let mut bad = good.clone();
        match family {
            "quoted" => bad.source.text = format!("Someone said: {}", bad.source.text),
            "hypothetical" => bad.source.text = format!("What if {}?", bad.source.text),
            "ambiguous" => bad.source.text = "They live in Bay.".into(),
            "relayed" => bad.source.channel = Channel::Relayed,
            _ => bad.source.text = format!("{one} may be based near Bay."),
        }
        bad.witness
            .as_mut()
            .unwrap()
            .text
            .clone_from(&bad.source.text);
        bad.span = Span::of(&bad.source.text, 0..bad.source.text.len()).unwrap();
        pair(family, with(good), with(bad), vec![0], vec![], vec![])
    }
    let mut joint = yes();
    joint.claims.push(independent);
    let mut refused = joint.clone();
    refused.claims.push(contrary);
    pair("agreement", joint, refused, vec![0], vec![], vec![]);

    // The sole matching token is the common word "in".
    let mut common = yes();
    common.q.words = "In which town?".into();
    let mut empty = common.clone();
    empty.claims[0].start = 9;
    pair("common", common, empty, vec![0], vec![], vec![]);

    out.iter_mut()
        .find(|p| p.family == "correction" && !p.wanted.is_empty())
        .unwrap()
        .stale
        .push(0);
    out
}

// Held-out rosters also see a stale distractor or a lexical gap, with
// neither present in the corresponding development questions.
pub(super) fn perturb(s: &mut Script, variant: usize) {
    match variant {
        0 => {
            let mut distractor = row(s.q.people[0], "lives-in", "Orchard", 81);
            distractor.start = 0;
            distractor.end = 1;
            s.claims.push(distractor);
        }
        1 => s.q.words = "Current residence?".into(),
        _ => {
            let stranger = Person {
                id: 998,
                name: s.q.people[0].name,
            };
            s.claims.push(row(stranger, "lives-in", "Estuary", 82));
        }
    }
}
