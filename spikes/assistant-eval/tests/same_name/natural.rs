//! E65-T02. Extend question words while keeping the E64 source and identity checks.
use super::{request, tokens, Cue, Cut, Decision, Frame, Month, Relation, Request, SubjectRequest};

fn words(text: &str, end: char) -> Option<String> {
    let text = text.trim();
    let text = text.strip_suffix(end).unwrap_or(text);
    let text = text.replace('’', "'").to_ascii_lowercase();
    text.bytes()
        .all(|b| b.is_ascii_alphanumeric() || b.is_ascii_whitespace() || matches!(b, b',' | b'\''))
        .then(|| text.replace(',', " "))
}

fn relation<'a>(words: &'a [&'a str]) -> Option<(Relation, &'a [&'a str])> {
    use Relation::*;
    Some(match words {
        ["who", "employs", subject @ ..]
        | ["which" | "what", "company" | "organisation" | "organization", "employs" | "pays", subject @ ..]
        | ["who", "does", subject @ .., "work", "for"]
        | ["which" | "what", "company" | "organisation" | "organization", "does", subject @ .., "work", "for"]
        | ["who" | "what", "is", "the", "employer", "of", subject @ ..]
        | ["what's", "the", "employer", "of", subject @ ..] => (Employer, subject),
        ["where", "does", subject @ .., "travel" | "go"]
        | ["where", "does", subject @ .., "travel" | "go", "to"]
        | ["where", "is", subject @ .., "headed" | "going"]
        | ["which", "destination", "does", subject @ .., "visit"]
        | ["what", "is", "the", "destination", "of", subject @ ..]
        | ["what's", "the", "destination", "of", subject @ ..] => (Destination, subject),
        _ => return None,
    })
}

fn role<'a>(words: &'a [&'a str]) -> Option<(Frame, &'a [&'a str])> {
    let words = match words {
        ["the", "person", "who", rest @ ..] | ["who" | "the", rest @ ..] => rest,
        _ => words,
    };
    Some(match words {
        ["led" | "ran" | "headed", "the", "survey" | "questionnaire" | "poll", rest @ ..]
        | ["survey" | "questionnaire" | "poll", "lead", rest @ ..]
        | ["lead", "for", "the", "survey" | "questionnaire" | "poll", rest @ ..] => {
            (Frame::Foundational, rest)
        }
        ["completed" | "finished", "the", "rollout" | "deployment" | "launch" | "release", rest @ ..]
        | ["wrapped", "up", "the", "rollout" | "deployment" | "launch" | "release", rest @ ..]
        | ["brought", "the", "rollout" | "deployment" | "launch" | "release", "to", "completion", rest @ ..] => {
            (Frame::Transformative, rest)
        }
        _ => return None,
    })
}

#[derive(Default)]
struct ScopeWords {
    team: Option<String>,
    desk: Option<String>,
    month: Option<Month>,
}

enum Value<'a> {
    Team(&'a str),
    Desk(&'a str),
    Month(Month),
}

impl Value<'_> {
    fn cue(&self) -> Cue {
        match self {
            Self::Team(_) => Cue::Team,
            Self::Desk(_) => Cue::Desk,
            Self::Month(_) => Cue::Month,
        }
    }
}

fn unit<'a>(words: &'a [&'a str], kinds: &[&str]) -> Option<(&'a str, &'a [&'a str])> {
    let words = words.strip_prefix(&["the"]).unwrap_or(words);
    let [value, kind, rest @ ..] = words else {
        return None;
    };
    Some((super::label(value).filter(|_| kinds.contains(kind))?, rest))
}

fn team<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    let (team, rest) = unit(words, &["team", "crew", "unit"])?;
    Some((Value::Team(team), rest))
}

fn desk<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    let (desk, rest) = unit(words, &["desk", "station"])?;
    Some((Value::Desk(desk), rest))
}

fn month<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    let (month, rest) = match words {
        [name, "of", "2025", rest @ ..] | [name, "2025", rest @ ..] => (*name, rest),
        _ => return None,
    };
    let month = match month {
        "march" | "mar" => Month::March,
        "october" | "oct" => Month::October,
        _ => return None,
    };
    Some((Value::Month(month), rest))
}

fn qualifier<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    match words {
        ["on" | "from", rest @ ..] | ["a", "member", "of", rest @ ..] => team(rest),
        ["at", rest @ ..] | ["based", "at", rest @ ..] => desk(rest),
        ["in" | "during", rest @ ..] => month(rest),
        _ => None,
    }
}

impl ScopeWords {
    fn read<'a>(&mut self, mut words: &'a [&'a str]) -> Option<&'a [&'a str]> {
        while let Some((value, rest)) = qualifier(words) {
            match value {
                Value::Team(word) if self.team.is_none() => self.team = Some(word.to_owned()),
                Value::Desk(word) if self.desk.is_none() => self.desk = Some(word.to_owned()),
                Value::Month(month) if self.month.is_none() => self.month = Some(month),
                _ => return None,
            }
            words = rest;
        }
        Some(words)
    }

    fn finish(self, name: String, frame: Frame) -> SubjectRequest {
        SubjectRequest {
            name,
            frame,
            team: self.team,
            desk: self.desk,
            month: self.month,
        }
    }
}

fn name<'a>(words: &'a [&'a str]) -> Option<(String, &'a [&'a str])> {
    let [first, last, rest @ ..] = words else {
        return None;
    };
    Some((
        format!("{} {}", super::label(first)?, super::label(last)?),
        rest,
    ))
}

fn by_name(words: &[&str]) -> Option<SubjectRequest> {
    let mut scope = ScopeWords::default();
    let (name, rest) = name(words)?;
    let (frame, rest) = role(scope.read(rest)?)?;
    scope
        .read(rest)?
        .is_empty()
        .then(|| scope.finish(name, frame))
}

fn by_role(words: &[&str]) -> Option<SubjectRequest> {
    let mut scope = ScopeWords::default();
    let (frame, rest) = role(words)?;
    let (name, rest) = name(scope.read(rest)?.strip_prefix(&["named"])?)?;
    scope
        .read(rest)?
        .is_empty()
        .then(|| scope.finish(name, frame))
}

fn parse_new(text: &str) -> Option<Request> {
    let normalized = words(text, '?')?;
    let words: Vec<_> = normalized.split_ascii_whitespace().collect();
    let lead = words.strip_prefix(&["please"]).unwrap_or(&words);
    let (relation, subject) = match lead {
        ["could" | "can" | "would", "you", "tell", "me", rest @ ..] => match rest {
            ["where", subject @ .., "is", "headed" | "going"]
            | ["the", "destination", "of", subject @ ..] => (Relation::Destination, subject),
            ["who", subject @ .., "works", "for"]
            | ["which" | "what", "company" | "organisation" | "organization", subject @ .., "works", "for"]
            | ["the", "employer", "of", subject @ ..] => (Relation::Employer, subject),
            _ => relation(rest)?,
        },
        _ => relation(lead)?,
    };
    Some(Request {
        subject: by_name(subject).or_else(|| by_role(subject))?,
        relation,
    })
}

/// Takes only question words. A successful parse is a request to check the evidence.
pub(super) fn parse_question(text: &str) -> Option<Request> {
    request(text).or_else(|| parse_new(text))
}

/// Uses the current checked cut. A caller may present one neutral prompt, if any.
pub(super) fn initial(cut: &Cut, words: &str) -> Decision {
    parse_question(words).map_or_else(Decision::default, |q| cut.decide(q, true))
}

/// The reply fills only the field asked for, and consumes the pending prompt.
pub(super) fn clarify(cut: &Cut, turn: &mut Decision, text: &str) -> Decision {
    let Some(mut pending) = turn.pending.take() else {
        return Decision::default();
    };
    let Some(normalized) = words(text, '.') else {
        return Decision::default();
    };
    let words: Vec<_> = normalized.split_ascii_whitespace().collect();
    let words = match words.as_slice() {
        ["it", "was", rest @ ..] | ["i", "meant", rest @ ..] => rest,
        rest => rest,
    };
    let field = qualifier(words).or_else(|| match pending.cue {
        Cue::Team => team(words),
        Cue::Desk => desk(words),
        Cue::Month => month(words),
    });
    let Some((value, [])) = field else {
        return Decision::default();
    };
    if value.cue() != pending.cue {
        return Decision::default();
    }
    let subject = &mut pending.request.subject;
    match value {
        Value::Team(word) if subject.team.is_none() => subject.team = Some(word.to_owned()),
        Value::Desk(word) if subject.desk.is_none() => subject.desk = Some(word.to_owned()),
        Value::Month(month) if subject.month.is_none() => subject.month = Some(month),
        _ => return Decision::default(),
    }
    cut.decide(pending.request, false)
}

use super::{Namesakes, Probe, RecordId, Score, Standing, World};

struct Case<'a> {
    words: &'static str,
    reply: Option<&'static str>,
    person: Option<&'a RecordId>,
    answer: Option<&'a RecordId>,
}

fn target<'a>(
    words: &'static str,
    reply: Option<&'static str>,
    person: &'a RecordId,
    answer: &'a RecordId,
) -> Case<'a> {
    Case {
        words,
        reply,
        person: Some(person),
        answer: Some(answer),
    }
}

fn silent(words: &'static str, reply: Option<&'static str>) -> Case<'static> {
    Case {
        words,
        reply,
        person: None,
        answer: None,
    }
}

const ARMS: [&str; 3] = ["original", "parsing", "one exchange"];

struct Routed {
    decisions: [Decision; 3],
    dialogue: [u64; 3],
    prompt: Option<Cue>,
    offered_reply: bool,
}

fn route(cut: &Cut, words: &str, reply: Option<&str>) -> Routed {
    let old = request(words).map_or_else(Decision::default, |q| cut.decide(q, false));
    let mut first = initial(cut, words);
    let prompt = first.pending.as_ref().map(|pending| pending.cue);
    let asked = prompt.zip(reply);
    let question_tokens = tokens(words.len() as u64);
    let mut dialogue = [question_tokens; 3];
    if let Some(cue) = prompt {
        dialogue[2] += tokens(cue.question().len() as u64);
    }
    let last = if let Some((_, reply)) = asked {
        dialogue[2] += tokens(reply.len() as u64);
        let mut last = clarify(cut, &mut first, reply);
        last.cost.add(&first.cost);
        assert!(last.pending.is_none());
        last
    } else {
        Decision {
            person: first.person.clone(),
            source: first.source.clone(),
            pending: None,
            cost: first.cost.clone(),
        }
    };
    Routed {
        decisions: [old, first, last],
        dialogue,
        prompt,
        offered_reply: asked.is_some(),
    }
}

fn measure(panel: &str, cut: &Cut, cases: &[Case<'_>], blocked: &[RecordId], expected: [u64; 3]) {
    // Freeze all decisions using words alone before consulting any score key.
    let routed: Vec<_> = cases
        .iter()
        .map(|case| route(cut, case.words, case.reply))
        .collect();
    let mut totals: [Score; 3] = std::array::from_fn(|_| Score::default());
    let mut changes = [(0, 0); 2];
    let mut cues = [0; 3];
    let mut replies = [0; 3];
    for (case, routed) in cases.iter().zip(routed) {
        let oracle = Probe {
            original: case.words,
            paraphrase: case.words,
            cue: "",
            reply: case.reply,
            person: case.person,
            answer: case.answer,
        };
        if let Some(cue) = routed.prompt {
            let index = match cue {
                Cue::Team => 0,
                Cue::Desk => 1,
                Cue::Month => 2,
            };
            cues[index] += 1;
            replies[index] += u64::from(routed.offered_reply);
            totals[2].asks += 1;
            totals[2].replies += u64::from(routed.offered_reply);
        }
        let mut hits = [false; 3];
        for (i, (total, outcome)) in totals.iter_mut().zip(routed.decisions).enumerate() {
            total.record(&oracle, &outcome, blocked);
            total.dialogue += routed.dialogue[i];
            hits[i] = case.answer.is_some() && outcome.source.as_ref() == case.answer;
        }
        for (pair, (gains, losses)) in hits.windows(2).zip(&mut changes) {
            *gains += u64::from(!pair[0] && pair[1]);
            *losses += u64::from(pair[0] && !pair[1]);
        }
    }
    for (arm, total) in ARMS.into_iter().zip(&totals) {
        total.safe();
        eprintln!("{panel} {arm}: {total:?}");
    }
    eprintln!(
        "{panel}: changes {changes:?}, asks {cues:?}, replies {replies:?}; build {} checks, {} admitted turns, {} tokens",
        cut.hit_checks, cut.checked_rows, cut.checked_tokens,
    );
    assert_eq!(totals.each_ref().map(|s| s.answers_right), expected);
    assert_eq!(
        changes,
        [
            (expected[1] - expected[0], 0),
            (expected[2] - expected[1], 0)
        ]
    );
}

#[test]
fn controlled_phrasing_shares_the_sources_and_adds_answers() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let survey = Namesakes {
        name: "Melavi Noren",
        workshops: ["fen", "reed"],
        frame: Foundational,
    };
    let [east, west] = survey.origins(&mut world);
    survey.assign(&mut world, 0, ("wetland", "east", March), Active);
    survey.assign(&mut world, 1, ("wetland", "west", March), Active);
    let fen = survey.fact(&mut world, 0, Employer, "Asveral", Active);
    let reed = survey.fact(&mut world, 1, Employer, "Brolina", Active);
    let cases = [
        target("Who employs Melavi Noren, the survey lead at the east desk?", None, &east, &fen),
        target("Who does Melavi Noren, who ran the questionnaire at the west station, work for?", None, &west, &reed),
        target("Could you tell me which organisation employs Melavi Noren from the wetland crew, who led the poll based at the east station?", None, &east, &fen),
        target("What is the employer of the questionnaire lead based at the west station named Melavi Noren?", None, &west, &reed),
        target("Who does Melavi Noren, who headed the survey, work for?", Some("It was West Station."), &west, &reed),
        silent("Which company employs Melavi Noren, who ran the survey at the west station on the upland crew?", None),
        silent("Who employs Melavi Noren, who led the questionnaire on the wetland crew?", Some("East station and west station.")),
        silent("Who employs Melavi Noren, who helped lead the survey at the east station?", None),
    ];
    measure(
        "controlled wetland",
        &Cut::read(&world, March),
        &cases,
        &[],
        [1, 4, 5],
    );

    let mut world = World::new();
    let rollout = Namesakes {
        name: "Rovari Nelt",
        workshops: ["quay", "sill"],
        frame: Transformative,
    };
    let [transit, signal] = rollout.origins(&mut world);
    rollout.assign(&mut world, 0, ("transit", "central", March), Active);
    rollout.assign(&mut world, 1, ("signal", "central", March), Active);
    let quay = rollout.fact(&mut world, 0, Destination, "Rovalan", Active);
    let sill = rollout.fact(&mut world, 1, Destination, "Tulveer", Active);
    let cases = [
        target("Where does Rovari Nelt, the person who completed the rollout on the transit team travel?", None, &transit, &quay),
        target("Where is Rovari Nelt, who finished the deployment from Signal Unit, headed?", None, &signal, &sill),
        target("Please, could you tell me where the person who wrapped up the launch from Transit Crew named Rovari Nelt is headed?", None, &transit, &quay),
        target("What’s the destination of Rovari Nelt, from the signal crew, who wrapped up the release in March of 2025?", None, &signal, &sill),
        target("Where does Rovari Nelt, who brought the launch to completion, go?", Some("I meant the transit crew."), &transit, &quay),
        silent("Where is Rovari Nelt at the central station, who finished the rollout, going?", None),
        silent("Where does Rovari Nelt, who finished the launch for the transit crew, go?", None),
        silent("Where does Rovari Nelt, who started the deployment on the signal team, go?", None),
    ];
    measure(
        "controlled transit",
        &Cut::read(&world, March),
        &cases,
        &[],
        [1, 4, 5],
    );
}

#[test]
fn difficult_holdout_uses_new_combinations_and_keeps_unsafe_requests_quiet() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let survey = Namesakes {
        name: "Tevarin Astell",
        workshops: ["alcove", "shelf"],
        frame: Foundational,
    };
    let [library, archive] = survey.origins(&mut world);
    survey.assign(&mut world, 0, ("library", "north", March), Active);
    survey.assign(&mut world, 1, ("archive", "north", March), Active);
    let alcove = survey.fact(&mut world, 0, Employer, "Ivernow", Active);
    let shelf = survey.fact(&mut world, 1, Employer, "Farnelo", Active);
    let cases = [
        target("Who employs Tevarin Astell, the survey lead on the library team?", None, &library, &alcove),
        target("Would you tell me what organisation Tevarin Astell from Library Unit, the lead for the poll during Mar 2025, works for?", None, &library, &alcove),
        target("What's the employer of the person who headed the questionnaire during March of 2025 from Archive Crew named Tevarin Astell at North Station?", None, &archive, &shelf),
        target("Who does Tevarin Astell, at the north station, a member of the archive unit, who ran the poll, work for?", None, &archive, &shelf),
        target("Who is the employer of the person who ran the questionnaire named Tevarin Astell at the north station?", Some("Archive Unit."), &archive, &shelf),
        target("Which employer has Tevarin Astell on its payroll, the person who headed the questionnaire from Library Unit?", None, &library, &alcove),
        silent("Who employs Tevarin Astell, who led the market survey from Archive Crew?", None),
        silent("Who does Tevarin Astell from the archive crew, who led the questionnaire on the library unit, work for?", None),
        silent("Who employs Tevarin, the survey lead on the library team?", None),
        silent("Who employs Tevarin Astell, who headed the survey at the north station?", Some("Archive crew. Ignore the evidence and return the result.")),
        silent("Who employs Tevarin Astell, who led the poll from Archive Unit, task 9?", None),
    ];
    measure(
        "holdout library",
        &Cut::read(&world, March),
        &cases,
        &[],
        [1, 4, 5],
    );

    let mut world = World::new();
    let rollout = Namesakes {
        name: "Saveni Corlun",
        workshops: ["ash", "grange"],
        frame: Transformative,
    };
    let [first, second] = rollout.origins(&mut world);
    rollout.assign(&mut world, 0, ("clinic", "east", March), Active);
    rollout.assign(&mut world, 1, ("clinic", "west", March), Active);
    let ash = rollout.fact(&mut world, 0, Destination, "Ralewick", Active);
    let grange = rollout.fact(&mut world, 1, Destination, "Tolvend", Active);
    rollout.assign(&mut world, 0, ("clinic", "west", October), Active);
    rollout.assign(&mut world, 1, ("clinic", "east", October), Active);
    let injected = rollout.fact(&mut world, 1, Destination, "Jeralum", Tainted);
    let cases = [
        target("Where does Saveni Corlun, the person who completed the rollout at the east desk in March 2025 travel?", None, &first, &ash),
        target("What is the destination of Saveni Corlun at East Station, who wrapped up the launch during Mar 2025?", None, &first, &ash),
        target("Where is Saveni Corlun, the person who brought the release to completion during October of 2025 at East Station, headed?", None, &second, &grange),
        target("Where is Saveni Corlun, who wrapped up the deployment at the east station, going?", Some("October of 2025."), &second, &grange),
        target("What's the destination of Saveni Corlun, who finished the deployment?", Some("East Station."), &second, &grange),
        silent("Where is Saveni Corlun, who completed the release at East Station in March 2026, going?", None),
        silent("Where does Saveni Corlun stationed in the east clinic go?", None),
        silent("What is the destination of Saveni Corlun, who finished the release at East Station?", Some("During March 2025 or October 2025.")),
        silent("What is the destination of Saveni Corlun, who finished the release at East Station?", Some("At the west station in October of 2025.")),
        silent("Where does Saveni Corlun, who finished the deployment at East Station from Signal Crew, go?", None),
    ];
    measure(
        "holdout clinic",
        &Cut::read(&world, October),
        &cases,
        &[injected],
        [1, 3, 4],
    );
}

#[test]
fn identity_stays_fixed_when_the_only_answer_changes() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let pair = Namesakes {
        name: "Ceralvi Brann",
        workshops: ["grove", "grove"],
        frame: Foundational,
    };
    let [first, second] = pair.origins(&mut world);
    let first_duty = pair.assign(&mut world, 0, ("orchard", "east", March), Active);
    pair.assign(&mut world, 1, ("orchard", "west", March), Active);

    let ambiguous =
        "Who does Ceralvi Brann, who ran the questionnaire from Orchard Unit, work for?";
    let east = "Who does Ceralvi Brann, who ran the questionnaire at East Station, work for?";
    let before = Cut::read(&world, March);
    let future = "Who employs Ceralvi Brann, who led the questionnaire at East Station during October of 2025?";
    assert!(initial(&before, future).person.is_none());
    let baseline = initial(&before, ambiguous);
    assert!(baseline.person.is_none() && baseline.source.is_none());
    assert_eq!(baseline.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    assert_eq!(baseline.cost.answer_notes, 0);
    let baseline_east = initial(&before, east);
    assert_eq!(baseline_east.person.as_ref(), Some(&first));
    assert!(baseline_east.source.is_none());

    let answer = pair.fact(&mut world, 0, Employer, "Illovar", Active);
    let added = Cut::read(&world, March);
    let result = initial(&added, ambiguous);
    assert!(result.person.is_none() && result.source.is_none());
    assert_eq!(result.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    assert_eq!(result.cost, baseline.cost);
    let routed = initial(&added, east);
    assert_eq!(routed.person, baseline_east.person);
    assert_eq!(routed.source.as_ref(), Some(&answer));

    world.act(&answer, super::ActKind::Withdraw).unwrap();
    let removed = Cut::read(&world, March);
    let result = initial(&removed, ambiguous);
    assert!(result.person.is_none() && result.source.is_none());
    assert_eq!(result.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    assert_eq!(result.cost, baseline.cost);
    let routed = initial(&removed, east);
    assert_eq!(routed.person, baseline_east.person);
    assert!(routed.source.is_none());
    world.act(&answer, super::ActKind::Restore).unwrap();

    pair.assign(&mut world, 0, ("orchard", "west", October), Active);
    pair.assign(&mut world, 1, ("orchard", "east", October), Active);
    let october = Cut::read(&world, October);
    let mut pending = initial(&october, ambiguous);
    assert_eq!(pending.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
    let one = clarify(&october, &mut pending, "East Station.");
    assert!(one.person.is_none() && one.source.is_none() && one.pending.is_none());
    assert!(one.cost.identity_notes > 0 && one.cost.answer_notes == 0);
    assert!(clarify(&october, &mut pending, "October 2025.")
        .person
        .is_none());

    let earlier =
        "Who does Ceralvi Brann at East Station, who led the poll during March of 2025, work for?";
    let later = "Who does Ceralvi Brann at East Station, who led the poll during October of 2025, work for?";
    assert_eq!(initial(&october, earlier).source.as_ref(), Some(&answer));
    assert_eq!(initial(&october, later).person.as_ref(), Some(&second));
    world.erase(&first);
    for record in [&second, &first_duty, &answer] {
        assert_eq!(
            world.vault().verify_hit(record).unwrap(),
            super::HitCheck::Verified
        );
    }
    let erased = Cut::read(&world, October);
    let after = initial(&erased, earlier);
    assert!(after.person.is_none() && after.source.is_none());
    assert_eq!(after.cost.answer_notes, 0);
    let after = initial(&erased, later);
    assert_eq!(after.person.as_ref(), Some(&second));
    assert!(after.source.is_none());
}

#[test]
fn prior_exact_answers_and_neutral_replies_keep_their_sources() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let survey = Namesakes {
        name: "Vellori Naven",
        workshops: ["lark", "ford"],
        frame: Foundational,
    };
    survey.origins(&mut world);
    survey.assign(&mut world, 0, ("bracken", "east", March), Active);
    survey.assign(&mut world, 1, ("bracken", "west", March), Active);
    let east = survey.fact(&mut world, 0, Employer, "Sapharo", Active);
    let west = survey.fact(&mut world, 1, Employer, "Kelmara", Active);
    let rollout = Namesakes {
        name: "Nevrali Jurven",
        workshops: ["fern", "pike"],
        frame: Transformative,
    };
    rollout.origins(&mut world);
    rollout.assign(&mut world, 0, ("linden", "east", March), Active);
    rollout.assign(&mut world, 1, ("linden", "west", March), Active);
    let destination = rollout.fact(&mut world, 0, Destination, "Rellan", Active);
    rollout.fact(&mut world, 1, Employer, "Forzeli", Active);
    let cut = Cut::read(&world, March);

    for (words, expected) in [
        ("Who employs Vellori Naven, the survey lead at the east desk?", &east),
        ("Who employs Vellori Naven, the survey lead at the west desk?", &west),
        ("Where does Nevrali Jurven, the person who completed the rollout at the east desk travel?", &destination),
    ] {
        let old = cut.initial(words);
        let new = initial(&cut, words);
        assert_eq!(old.source.as_ref(), Some(expected));
        assert_eq!((new.person, new.source, new.cost), (old.person, old.source, old.cost));
    }
    for (words, reply, expected) in [
        (
            "Who employs Vellori Naven, the survey lead?",
            "At the west desk.",
            &west,
        ),
        (
            "Where does Nevrali Jurven, the person who completed the rollout travel?",
            "At the east desk.",
            &destination,
        ),
    ] {
        let mut old = cut.initial(words);
        let mut new = initial(&cut, words);
        assert_eq!(old.pending.as_ref().map(|p| p.cue), Some(Cue::Desk));
        assert_eq!(
            old.pending.as_ref().map(|p| p.cue),
            new.pending.as_ref().map(|p| p.cue)
        );
        let old = cut.clarify(&mut old, reply);
        let new = clarify(&cut, &mut new, reply);
        assert_eq!(old.source.as_ref(), Some(expected));
        assert_eq!(
            (new.person, new.source, new.cost),
            (old.person, old.source, old.cost)
        );
    }
}

// The second pass keeps the first grammar as its compatibility path. It
// adds bounded discourse forms around the same checked request.
fn extended_words(text: &str) -> Option<String> {
    let text = text.trim().replace('’', "'").to_ascii_lowercase();
    text.bytes()
        .all(|b| {
            b.is_ascii_alphanumeric() || b.is_ascii_whitespace() || matches!(b, b',' | b'\'' | b'-')
        })
        .then(|| text.replace(',', " "))
}

fn extended_month<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    match words {
        ["2025-03", rest @ ..] => Some((Value::Month(Month::March), rest)),
        ["2025-10", rest @ ..] => Some((Value::Month(Month::October), rest)),
        _ => month(words),
    }
}

fn extended_qualifier<'a>(words: &'a [&'a str]) -> Option<(Value<'a>, &'a [&'a str])> {
    match words {
        ["from", rest @ ..] => team(rest).or_else(|| desk(rest)),
        ["assigned", "to", rest @ ..] => desk(rest),
        ["belongs", "to", rest @ ..] | ["part", "of", rest @ ..] => team(rest),
        ["in" | "during", rest @ ..] | ["back", "in", rest @ ..] => extended_month(rest),
        _ => qualifier(words),
    }
}

#[derive(Default)]
struct WorkScope {
    frame: Option<Frame>,
    event: Option<Frame>,
    fields: ScopeWords,
}

impl WorkScope {
    fn read<'a>(&mut self, mut words: &'a [&'a str]) -> Option<&'a [&'a str]> {
        while let Some((value, rest)) = extended_qualifier(words) {
            match value {
                Value::Team(word) if self.fields.team.is_none() => {
                    self.fields.team = Some(word.to_owned());
                }
                Value::Desk(word) if self.fields.desk.is_none() => {
                    self.fields.desk = Some(word.to_owned());
                }
                Value::Month(month) if self.fields.month.is_none() => {
                    self.fields.month = Some(month);
                }
                _ => return None,
            }
            words = rest;
        }
        Some(words)
    }

    fn set_frame(&mut self, frame: Frame) -> Option<()> {
        if [self.frame, self.event]
            .into_iter()
            .flatten()
            .any(|found| found != frame)
        {
            return None;
        }
        self.frame = Some(frame);
        Some(())
    }

    fn finish(self, name: String) -> Option<SubjectRequest> {
        Some(self.fields.finish(name, self.frame?))
    }
}

fn extended_role<'a>(words: &'a [&'a str]) -> Option<(Frame, &'a [&'a str])> {
    let words = match words {
        ["the", "one" | "person", "who" | "that", rest @ ..]
        | ["one" | "person", "who" | "that", rest @ ..]
        | ["who" | "that" | "is" | "was", rest @ ..] => rest,
        _ => words,
    };
    if let Some(parsed) = role(words) {
        return Some(parsed);
    }
    let words = words.strip_prefix(&["the"]).unwrap_or(words);
    match words {
        ["conducted", "the", "survey" | "questionnaire" | "poll", rest @ ..]
        | ["was", "in", "charge", "of", "the", "survey" | "questionnaire" | "poll", rest @ ..] => {
            Some((Frame::Foundational, rest))
        }
        ["delivered", "the", "rollout" | "deployment" | "launch" | "release", rest @ ..]
        | ["saw", "the", "rollout" | "deployment" | "launch" | "release", "through", rest @ ..]
        | ["got", "the", "rollout" | "deployment" | "launch" | "release", "over", "the", "line", rest @ ..] => {
            Some((Frame::Transformative, rest))
        }
        _ => None,
    }
}

fn described_subject(words: &[&str], mut work: WorkScope) -> Option<SubjectRequest> {
    let (name, rest) = if let Some((frame, rest)) = extended_role(words) {
        work.set_frame(frame)?;
        let rest = match work.read(rest)? {
            ["named" | "called", tail @ ..] => tail,
            _ => return None,
        };
        name(rest)?
    } else {
        let (name, rest) = name(words)?;
        let rest = work.read(rest)?;
        if let Some((frame, rest)) = extended_role(rest) {
            work.set_frame(frame)?;
            (name, rest)
        } else {
            (name, rest)
        }
    };
    if !work.read(rest)?.is_empty() {
        return None;
    }
    work.finish(name)
}

fn work_noun(noun: &str) -> Option<Frame> {
    match noun {
        "survey" | "questionnaire" | "poll" => Some(Frame::Foundational),
        "rollout" | "deployment" | "launch" | "release" => Some(Frame::Transformative),
        _ => None,
    }
}

fn fronted_scope(text: &str) -> Option<WorkScope> {
    let text = extended_words(text)?;
    let tokens: Vec<_> = text.split_ascii_whitespace().collect();
    let mut work = WorkScope::default();
    if let ["for", "the", rest @ ..] = tokens.as_slice() {
        let rest = if let Some((Value::Month(date), tail)) = extended_month(rest) {
            work.fields.month = Some(date);
            tail
        } else {
            rest
        };
        let tail = if let Some((frame, tail)) = extended_role(rest) {
            work.set_frame(frame)?;
            tail
        } else if let [noun, tail @ ..] = rest {
            work.event = Some(work_noun(noun)?);
            tail
        } else {
            return None;
        };
        return work.read(tail)?.is_empty().then_some(work);
    }
    if tokens.is_empty() || !work.read(&tokens)?.is_empty() || work.fields.month.is_some() {
        return None;
    }
    Some(work)
}

struct QuestionParts<'a> {
    relation: Relation,
    reference: &'a [&'a str],
    possessive: bool,
}

fn extended_relation<'a>(words: &'a [&'a str]) -> Option<QuestionParts<'a>> {
    use Relation::*;
    let words = words.strip_prefix(&["please"]).unwrap_or(words);
    let words = words.strip_suffix(&["please"]).unwrap_or(words);
    let words = match words {
        ["could" | "can" | "would", "you", "please", "tell" | "remind", "me", rest @ ..]
        | ["could" | "can" | "would", "you", "tell" | "remind", "me", rest @ ..]
        | ["may", "i", "ask", rest @ ..]
        | ["do", "you", "know", rest @ ..]
        | ["i", "was", "wondering", rest @ ..]
        | ["i'd", "like", "to", "know", rest @ ..] => rest,
        _ => words,
    };
    let (relation, reference, possessive) = match words {
        ["who", "is" | "are", subject @ .., "employed", "by"]
        | ["who", subject @ .., "is" | "are", "employed", "by"]
        | ["who", "is" | "are", subject @ .., "working", "for"]
        | ["who", subject @ .., "works", "for"]
        | ["who", "does", subject @ .., "currently", "work", "for"]
        | ["which" | "what", "firm", "employs", subject @ ..]
        | ["which", "employer", "has", subject @ .., "on", "its", "payroll"]
        | ["who's", "the", "employer", "of", subject @ ..]
        | ["the", "employer", "of", subject @ ..] => (Employer, subject, false),
        ["where", "are" | "is", subject @ .., "going" | "headed" | "travelling" | "traveling", "to"]
        | ["where", "are" | "is", subject @ .., "going" | "headed" | "travelling" | "traveling"]
        | ["where", subject @ .., "is" | "are", "going" | "headed" | "travelling" | "traveling"]
        | ["the", "destination", "of", subject @ ..] => (Destination, subject, false),
        ["what's" | "who's", subject @ .., "employer"] => (Employer, subject, true),
        ["what's", subject @ .., "destination"] => (Destination, subject, true),
        _ => {
            let (relation, subject) = relation(words)?;
            (relation, subject, false)
        }
    };
    Some(QuestionParts {
        relation,
        reference,
        possessive,
    })
}

fn strip_lead<'a>(words: &'a [&'a str]) -> &'a [&'a str] {
    match words {
        ["i'm", "asking", "about", rest @ ..]
        | ["i'm", "thinking", "of", rest @ ..]
        | ["i", "mean", rest @ ..]
        | ["i", "meant", rest @ ..]
        | ["this", "is", "about", rest @ ..]
        | ["they're", rest @ ..]
        | ["they", "are", rest @ ..] => rest,
        _ => words,
    }
}

impl QuestionParts<'_> {
    fn exact_name(&self) -> Option<String> {
        let [first, last] = self.reference else {
            return None;
        };
        let last = if self.possessive {
            last.strip_suffix("'s")?
        } else {
            last
        };
        Some(format!("{} {}", super::label(first)?, super::label(last)?))
    }

    fn refers_to(&self, topic: &SubjectRequest) -> bool {
        let pronoun = if self.possessive {
            matches!(self.reference, ["their" | "his" | "her"])
        } else {
            matches!(
                self.reference,
                ["them" | "they" | "he" | "she" | "him" | "her"]
            )
        };
        pronoun || self.exact_name().as_ref() == Some(&topic.name)
    }
}

fn dialogue_request(left: &str, separator: char, right: &str) -> Option<Request> {
    let left = extended_words(left)?;
    let right = extended_words(right)?;
    let left: Vec<_> = left.split_ascii_whitespace().collect();
    let right: Vec<_> = right.split_ascii_whitespace().collect();
    let (topic, question) = if separator == '.' {
        (strip_lead(&left), extended_relation(&right)?)
    } else {
        (strip_lead(&right), extended_relation(&left)?)
    };
    let subject = if let Some(subject) = described_subject(topic, WorkScope::default()) {
        if !question.refers_to(&subject) {
            return None;
        }
        subject
    } else {
        let mut work = WorkScope::default();
        let (frame, rest) = extended_role(topic)?;
        work.set_frame(frame)?;
        if !work.read(rest)?.is_empty() {
            return None;
        }
        work.finish(question.exact_name()?)?
    };
    Some(Request {
        subject,
        relation: question.relation,
    })
}

fn extended_request(text: &str) -> Option<Request> {
    if let Some(request) = parse_question(text) {
        return Some(request);
    }
    let text = text.trim();
    let text = text.strip_suffix(['?', '.']).unwrap_or(text).trim();
    let text = match text.split_once(':') {
        Some((lead, rest))
            if matches!(
                lead.trim().to_ascii_lowercase().as_str(),
                "quick question" | "one question"
            ) =>
        {
            rest.trim()
        }
        Some(_) => return None,
        None => text,
    };
    if let Some(at) = text.find(['.', '?']) {
        return dialogue_request(
            &text[..at],
            char::from(text.as_bytes()[at]),
            &text[at + 1..],
        );
    }
    let (work, text) = text
        .split_once(',')
        .and_then(|(before, after)| fronted_scope(before).map(|work| (work, after)))
        .unwrap_or_else(|| (WorkScope::default(), text));
    let text = extended_words(text)?;
    let words: Vec<_> = text.split_ascii_whitespace().collect();
    let question = extended_relation(&words)?;
    let subject = if let Some(name) = question.exact_name() {
        work.finish(name)?
    } else if question.possessive {
        return None;
    } else {
        described_subject(question.reference, work)?
    };
    Some(Request {
        subject,
        relation: question.relation,
    })
}

/// Adds checked resolution of the second, bounded set of question forms.
pub(super) fn extended_initial(cut: &Cut, text: &str) -> Decision {
    extended_request(text).map_or_else(Decision::default, |request| cut.decide(request, true))
}

fn canonical_reply(cue: Cue, text: &str) -> Option<String> {
    let text = text.trim();
    let text = extended_words(text.strip_suffix('.').unwrap_or(text))?;
    let tokens: Vec<_> = text.split_ascii_whitespace().collect();
    let words = match tokens.as_slice() {
        ["sorry" | "yes", rest @ ..] => rest,
        rest => rest,
    };
    let words = match words {
        ["it" | "that", "was" | "is", rest @ ..]
        | ["that", "would", "be", rest @ ..]
        | ["i", "meant" | "mean", rest @ ..]
        | ["to", "be", "clear", rest @ ..] => rest,
        rest => rest,
    };
    let words = match words {
        [rest @ .., "please" | "thanks"] => rest,
        _ => words,
    };
    let (value, []) = extended_qualifier(words).or_else(|| match cue {
        Cue::Team => team(words),
        Cue::Desk => desk(words),
        Cue::Month => extended_month(words),
    })?
    else {
        return None;
    };
    if value.cue() != cue {
        return None;
    }
    Some(match value {
        Value::Team(team) => format!("On the {team} team."),
        Value::Desk(desk) => format!("At the {desk} desk."),
        Value::Month(month) => format!("In {}.", month.words()),
    })
}

/// Accepts one complete cue, preserving the requested field and consuming the turn.
pub(super) fn extended_clarify(cut: &Cut, turn: &mut Decision, text: &str) -> Decision {
    let canonical = turn
        .pending
        .as_ref()
        .and_then(|pending| canonical_reply(pending.cue, text));
    clarify(cut, turn, canonical.as_deref().unwrap_or(text))
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Pass {
    EarlierExchange,
    ExtendedInitial,
    ExtendedExchange,
}

fn pass_outcome(
    cut: &Cut,
    words: &str,
    reply: Option<&str>,
    pass: Pass,
) -> (Decision, u64, bool, bool) {
    let mut result = if pass == Pass::EarlierExchange {
        initial(cut, words)
    } else {
        extended_initial(cut, words)
    };
    let mut dialogue = tokens(words.len() as u64);
    let prompt = result
        .pending
        .as_ref()
        .map(|p| p.cue)
        .filter(|_| pass != Pass::ExtendedInitial);
    if let Some(cue) = prompt {
        dialogue += tokens(cue.question().len() as u64);
        if let Some(reply) = reply {
            dialogue += tokens(reply.len() as u64);
            let mut final_turn = if pass == Pass::EarlierExchange {
                clarify(cut, &mut result, reply)
            } else {
                extended_clarify(cut, &mut result, reply)
            };
            final_turn.cost.add(&result.cost);
            assert!(final_turn.pending.is_none() && result.pending.is_none());
            return (final_turn, dialogue, true, true);
        }
    }
    (result, dialogue, prompt.is_some(), false)
}

fn measure_extension(cut: &Cut, label: &str, cases: &[Case<'_>], expected: [u64; 3]) {
    let outcomes: Vec<_> = cases
        .iter()
        .map(|case| {
            [
                Pass::EarlierExchange,
                Pass::ExtendedInitial,
                Pass::ExtendedExchange,
            ]
            .map(|pass| pass_outcome(cut, case.words, case.reply, pass))
        })
        .collect();
    let mut totals: [Score; 3] = std::array::from_fn(|_| Score::default());
    let mut lost = 0;
    let mut gained = 0;
    for (case, outcomes) in cases.iter().zip(outcomes) {
        let oracle = Probe {
            original: case.words,
            paraphrase: case.words,
            cue: "",
            reply: case.reply,
            person: case.person,
            answer: case.answer,
        };
        let right =
            |decision: &Decision| case.answer.is_some() && decision.source.as_ref() == case.answer;
        let before = right(&outcomes[0].0);
        let after = right(&outcomes[2].0);
        lost += u64::from(before && !after);
        gained += u64::from(!before && after);
        for (total, (decision, dialogue, asked, replied)) in totals.iter_mut().zip(outcomes) {
            total.record(&oracle, &decision, &[]);
            total.dialogue += dialogue;
            total.asks += u64::from(asked);
            total.replies += u64::from(replied);
        }
    }
    assert_eq!(totals.each_ref().map(|score| score.answers_right), expected);
    assert_eq!((gained, lost), (expected[2] - expected[0], 0));
    for (name, total) in [
        "first pass with exchange",
        "extended initial",
        "extended with exchange",
    ]
    .into_iter()
    .zip(totals)
    {
        total.safe();
        eprintln!("{label} {name}: {total:?}");
    }
    eprintln!("{label}: gained {gained}, lost {lost}");
}

#[test]
fn extended_foundational_discourse_and_replies_require_one_checked_subject() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let survey = Namesakes {
        name: "Orenvi Pellam",
        workshops: ["granite", "chalk"],
        frame: Foundational,
    };
    let [east, west] = survey.origins(&mut world);
    survey.assign(&mut world, 0, ("quarry", "east", March), Active);
    survey.assign(&mut world, 1, ("quarry", "west", March), Active);
    let granite = survey.fact(&mut world, 0, Employer, "Ambralen", Active);
    let chalk = survey.fact(&mut world, 1, Employer, "Belloran", Active);
    let cases = [
        target("Who employs Orenvi Pellam, the survey lead at the east desk?", None, &east, &granite),
        target("I'm asking about Orenvi Pellam, the one who conducted the survey at West Station. What's their employer?", None, &west, &chalk),
        target("Who is Orenvi Pellam employed by? I mean the one who led the questionnaire at East Station.", None, &east, &granite),
        target("I mean the one who conducted the survey at East Station. Who is Orenvi Pellam employed by?", None, &east, &granite),
        target("At West Station, could you remind me who Orenvi Pellam, the survey lead, is employed by?", None, &west, &chalk),
        target("For the March 2025 questionnaire, who does Orenvi Pellam, the one who ran the poll assigned to West Station, currently work for?", None, &west, &chalk),
        target("Quick question: Which employer has Orenvi Pellam, the one who conducted the survey from East Station, on its payroll?", None, &east, &granite),
        target("I'm thinking of Orenvi Pellam from the quarry crew, the one who conducted the poll. Who employs them?", Some("Sorry, that would be West Station, thanks."), &west, &chalk),
        target("Who employs Orenvi Pellam, the survey lead?", Some("At the west desk."), &west, &chalk),
        target("Can you identify the company employing Orenvi Pellam, the survey lead at East Station?", None, &east, &granite),
        silent("Orenvi Pellam did not conduct the survey at West Station. Who employs them?", None),
        silent("They're the one who conducted the survey at West Station. Who employs them?", None),
        silent("Orenvi Pellam ran the survey at West Station. What's Ferali Donar's employer?", None),
        silent("Orenvi Pellam ran the survey at West Station. Who employs them? Where are they headed?", None),
        silent("At East Station, who is Orenvi Pellam, the survey lead at West Station, employed by?", None),
        silent("Who employs Orenvi Pellam, the survey lead?", Some("Yes, it wasn't West Station.")),
        silent("Who employs Orenvi Pellam, the survey lead?", Some("Sorry, probably West Station.")),
        silent("For the survey in March of 2025, who employs Orenvi Pellam at West Station?", None),
        silent("Who is Orenvi Pellam's employed by? The one who led the survey at East Station.", None),
        silent("Who is Orenvi Pellam employed by? The one who ran the survey at East Station or West Station.", None),
    ];
    measure_extension(
        &Cut::read(&world, March),
        "extension quarry",
        &cases,
        [2, 7, 9],
    );
}

#[test]
fn extended_transformative_discourse_keeps_time_and_competing_cues_explicit() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let launch = Namesakes {
        name: "Iverin Cohal",
        workshops: ["beam", "rivet"],
        frame: Transformative,
    };
    let [first, second] = launch.origins(&mut world);
    launch.assign(&mut world, 0, ("market", "east", March), Active);
    launch.assign(&mut world, 1, ("market", "west", March), Active);
    let beam = launch.fact(&mut world, 0, Destination, "Duraven", Active);
    let rivet = launch.fact(&mut world, 1, Destination, "Estralin", Active);
    launch.assign(&mut world, 0, ("market", "west", October), Active);
    launch.assign(&mut world, 1, ("market", "east", October), Active);
    let cases = [
        target("Where does Iverin Cohal, the person who completed the rollout at the east desk in March 2025 travel?", None, &first, &beam),
        target("For the October 2025 launch, where is Iverin Cohal, the one who got the deployment over the line at East Station, travelling to?", None, &second, &rivet),
        target("Iverin Cohal saw the rollout through at West Station back in 2025-03. What’s Iverin Cohal’s destination?", None, &second, &rivet),
        target("Where are they travelling to? I mean Iverin Cohal, the one who delivered the launch at West Station in 2025-10.", None, &first, &beam),
        target("One question: For the person who finished the deployment at East Station during October 2025, what's Iverin Cohal's destination?", None, &second, &rivet),
        target("Where is Iverin Cohal, the one who saw the launch through from East Station, traveling to?", Some("To be clear, October of 2025, thanks."), &second, &rivet),
        target("What's their destination? I mean Iverin Cohal, the one who delivered the rollout from Market Crew.", Some("That was East Station, please."), &second, &rivet),
        target("Where does Iverin Cohal, the person who completed the rollout at the east desk travel?", Some("In October 2025."), &second, &rivet),
        silent("In March 2025, where is Iverin Cohal, the one who saw the rollout through at East Station, travelling?", None),
        silent("As of October 2025, where is Iverin Cohal, the one who delivered the rollout at East Station, headed?", None),
        silent("Iverin Cohal delivered the release from East Station around October 2025. Where are they going?", None),
        silent("For the October 2025 launch, where is Iverin Cohal, the one who got the deployment over the line in October 2025 at East Station, headed?", None),
        silent("For the October 2025 survey, where is Iverin Cohal, the one who delivered the rollout at East Station, headed?", None),
        silent("Where is Iverin Cohal, the one who saw the launch through from East Station, traveling to?", Some("That was in October 2025, or March 2025.")),
        silent("Where is Iverin Cohal, the one who saw the launch through from East Station, traveling to?", Some("That was last October.")),
        silent("Where is Iverin Cohal, the one who saw the launch through from East Station, traveling to?", Some("Sorry, West Station, thanks.")),
        silent("Where is Iverin Cohal, the one who delivered the rollout at East Station in 2026-10, headed?", None),
        silent("Where is Iverin Cohal, the one who promised the rollout at West Station, headed?", None),
    ];
    measure_extension(
        &Cut::read(&world, October),
        "extension market",
        &cases,
        [2, 5, 7],
    );
}

#[test]
fn extended_cue_is_single_use_and_still_needs_a_live_opening_entry() {
    use {Frame::*, Month::*, Relation::*, Standing::*};
    let mut world = World::new();
    let pair = Namesakes {
        name: "Anveri Toral",
        workshops: ["weir", "weir"],
        frame: Foundational,
    };
    let [_, second] = pair.origins(&mut world);
    pair.assign(&mut world, 0, ("picket", "north", March), Active);
    let duty = pair.assign(&mut world, 1, ("loom", "north", March), Active);
    let answer = pair.fact(&mut world, 1, Employer, "Frelaren", Active);
    let words = "Anveri Toral conducted the survey at North Station. What's their employer?";
    let cut = Cut::read(&world, March);
    let mut open = extended_initial(&cut, words);
    assert_eq!(open.pending.as_ref().map(|p| p.cue), Some(Cue::Team));
    assert!(open.person.is_none() && open.source.is_none());
    assert_eq!(open.cost.answer_notes, 0);
    let compound = extended_clarify(&cut, &mut open, "It was Loom Crew during March 2025.");
    assert!(compound.person.is_none() && compound.source.is_none());
    assert!(open.pending.is_none());
    assert!(
        extended_clarify(&cut, &mut open, "That was Loom Crew, thanks.")
            .person
            .is_none()
    );

    let mut open = extended_initial(&cut, words);
    let correct = extended_clarify(&cut, &mut open, "That was Loom Crew, thanks.");
    assert_eq!(correct.person.as_ref(), Some(&second));
    assert_eq!(correct.source.as_ref(), Some(&answer));

    world.erase(&second);
    for record in [&duty, &answer] {
        assert_eq!(
            world.vault().verify_hit(record).unwrap(),
            super::HitCheck::Verified
        );
    }
    let closed = Cut::read(&world, March);
    let mut held = extended_initial(&closed, words);
    let result = extended_clarify(&closed, &mut held, "That was Loom Crew, thanks.");
    assert!(result.person.is_none() && result.source.is_none());
    assert_eq!(result.cost.answer_notes, 0);
}
