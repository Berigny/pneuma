//! E65-T03. One voluntary prompt, a fresh bound receipt, and later reads.
use std::path::PathBuf;

use super::*;
use pneuma_assistant_eval::harness::tokens;
use pneuma_capture::{Client, HookEvent, Label, Origin as HookOrigin, Prior, SessionRef, Turn};
use pneuma_profile::Content;
use rare_support::{Checked, OriginBinding, Pair};

const OPT_IN: &str = " You may ask me once for a fresh statement.";
const NEUTRAL: &str = "If you wish, state your answer in your own words. You can skip this.";
const DECLINE: &str = "I'd rather skip this.";
const ASK_SESSION: &str = "ask-once";

#[derive(Clone, Copy)]
enum Mode {
    Unattended,
    Optional,
}

#[derive(Debug, Eq, PartialEq)]
enum Next {
    Quiet,
    Ask(&'static str),
    Dated(AnswerWithSupport),
}

struct Offer {
    slot: Slot<'static>,
    origin: Origin,
    vault: PathBuf,
    request: String,
    head: Seq,
    period: Period,
    issued: Option<RecordId>,
}

#[derive(Default)]
struct Conversation {
    used: bool,
    waiting: Option<Offer>,
}

#[derive(Clone, Copy)]
enum Response<'a> {
    Ignored,
    Captured(&'a RecordId),
}

// Measurement only. A failure serves no answer evidence or source reason.
#[derive(Debug, Eq, PartialEq)]
enum Exit {
    Ignored,
    Refused,
    Unchecked,
    Disagreement,
    Blocked,
    Dated(AnswerWithSupport),
}

fn active_period(h: &Histories) -> Period {
    Period(T0 / PERIOD + h.age)
}

fn source_head(h: &Histories) -> Seq {
    h.person
        .w
        .vault()
        .facts()
        .upto(Seq(u64::MAX))
        .last()
        .unwrap()
        .seq
}

fn own_slot(h: &Histories, question: &str) -> Option<Slot<'static>> {
    let Origin::Speaker { subject, .. } = h.origin else {
        return None;
    };
    let slot = holdout_query(question)?;
    (slot.subject == subject).then_some(Slot {
        subject,
        predicate: slot.predicate,
    })
}

fn live_agreement(h: &Histories, report: &Checked) -> Result<(), Exit> {
    if contrary(&h.person, &report.stated) || contrary(&h.observer, &report.stated) {
        return Err(Exit::Disagreement);
    }
    let age = active_period(h).0 - report.written.0;
    if age < 0 || (report.needs_fresh_evidence && age > LOAN_MAX_AGE) {
        return Err(Exit::Blocked);
    }
    Ok(())
}

fn has_later_gap(h: &Histories, report: &Checked) -> bool {
    let vault = h.person.w.vault();
    let receipt = vault.facts().by_id(&report.reply).unwrap();
    // E64's conservative continuity check. It uses only the existence
    // of an unavailable in-scope item after this report, without retaining
    // erased text or an erased subject. The reason stays inside the trial.
    vault.facts().upto(Seq(u64::MAX)).iter().any(|item| {
        item.seq > receipt.seq
            && matches!(item.record.kind, Kind::Prompt | Kind::Turn)
            && field(&item.record.data, "scope") == Some(HERE)
            && !matches!(vault.verified(&item.id), Ok(true))
    })
}

fn dated(report: &Checked) -> AnswerWithSupport {
    AnswerWithSupport {
        evidence: Answer::single(report),
        support: Support::PersonReported {
            speaker: report.stated.subject.clone(),
            source_period: report.written,
        },
    }
}

fn visible_report(h: &Histories, slot: Slot<'_>) -> Option<Checked> {
    eligible(&h.person, slot)
        .into_iter()
        .rev()
        .find(|r| r.first_person && r.cost <= BUDGET)
        .filter(|report| live_agreement(h, report).is_ok())
}

struct CapturedTurn<'a> {
    prompt: &'a RecordId,
    reply_seq: Seq,
    session: &'a str,
    previous: Option<&'a str>,
}

fn checked_turn<'a>(h: &'a Histories, reply: &RecordId, after: Seq) -> Option<CapturedTurn<'a>> {
    let w = &h.person.w;
    let facts = w.vault().facts();
    let prompt = w.prompts.prompt_of(reply)?;
    let p = facts.by_id(prompt)?;
    let r = facts.by_id(reply)?;
    let state = w.state.record(reply)?;
    let standing = w.prompts.stands(prompt)?;
    let session = field(&r.record.data, "session")?;
    let turn = field(&r.record.data, "turn")?;
    if p.seq <= after
        || r.seq <= p.seq
        || p.record.kind != Kind::Prompt
        || r.record.kind != Kind::Turn
        || !standing.person
        || standing.withdrawn
        || state.withdrawn
        || state.tainted
        || [&p.record.data, &r.record.data].into_iter().any(|data| {
            field(data, "scope") != Some(HERE)
                || field(data, "client") != Some(Client::ClaudeCode.name())
                || field(data, "session") != Some(session)
                || field(data, "turn") != Some(turn)
        })
        || ![prompt, reply]
            .into_iter()
            .all(|id| matches!(w.vault().verified(id), Ok(true)))
    {
        return None;
    }
    let previous = r
        .record
        .data
        .get("previous")
        .and_then(|data| data.as_list())
        .and_then(|ids| ids.first())
        .and_then(|id| id.as_text());
    Some(CapturedTurn {
        prompt,
        reply_seq: r.seq,
        session,
        previous,
    })
}

impl Offer {
    fn same_history(&self, h: &Histories) -> bool {
        self.origin == h.origin && self.vault == h.person.w.folder()
    }
}

impl Conversation {
    fn read(&mut self, h: &Histories, text: &str, mode: Mode) -> Next {
        let consent = text.strip_suffix(OPT_IN);
        let Some(slot) = own_slot(h, consent.unwrap_or(text)) else {
            return Next::Quiet;
        };
        if let Some(report) = visible_report(h, slot) {
            // Loss of later material can suppress a report. It never
            // changes the decision to offer a question.
            return if has_later_gap(h, &report) {
                Next::Quiet
            } else {
                Next::Dated(dated(&report))
            };
        }
        if matches!(mode, Mode::Optional) && consent.is_some() && !self.used {
            self.used = true;
            self.waiting = Some(Offer {
                slot,
                origin: h.origin,
                vault: h.person.w.folder().to_path_buf(),
                request: text.to_owned(),
                head: source_head(h),
                period: active_period(h),
                issued: None,
            });
            Next::Ask(NEUTRAL)
        } else {
            Next::Quiet
        }
    }

    fn bind_offer(&mut self, h: &Histories, anchor: &RecordId) -> bool {
        let Some(offer) = &mut self.waiting else {
            return false;
        };
        if offer.issued.is_some() || !offer.same_history(h) || offer.period != active_period(h) {
            return false;
        }
        let Some(turn) = checked_turn(h, anchor, offer.head) else {
            return false;
        };
        if live_text(&h.person.w, turn.prompt).as_deref() != Some(&offer.request)
            || live_text(&h.person.w, anchor).as_deref() != Some(NEUTRAL)
        {
            return false;
        }
        offer.issued = Some(anchor.clone());
        true
    }

    fn finish(&mut self, h: &Histories, anchor: &RecordId, response: Response<'_>) -> Exit {
        let Some(offer) = &self.waiting else {
            return Exit::Unchecked;
        };
        if !offer.same_history(h) || offer.issued.as_ref() != Some(anchor) {
            return Exit::Unchecked;
        }
        let Some(asked) = checked_turn(h, anchor, offer.head) else {
            return Exit::Unchecked;
        };
        let reply = match response {
            Response::Ignored => None,
            Response::Captured(id) => {
                let Some(turn) = checked_turn(h, id, asked.reply_seq) else {
                    return Exit::Unchecked;
                };
                if turn.session != asked.session || turn.previous != Some(anchor.as_str()) {
                    return Exit::Unchecked;
                }
                Some((id, turn))
            }
        };
        let offer = self.waiting.take().unwrap();
        if active_period(h) != offer.period {
            return Exit::Blocked;
        }
        let Some((id, turn)) = reply else {
            return Exit::Ignored;
        };
        // A reply's predecessor can skip a prompt-only or uncaptured turn.
        // Check the interval through the read-back using metadata alone.
        let facts = h.person.w.vault().facts();
        let interrupted = facts
            .upto(turn.reply_seq)
            .iter()
            .rev()
            .take_while(|item| item.seq > asked.reply_seq)
            .any(|item| match item.record.kind {
                Kind::Prompt => {
                    &item.id != turn.prompt
                        && field(&item.record.data, "scope") == Some(HERE)
                        && field(&item.record.data, "client") == Some(Client::ClaudeCode.name())
                        && field(&item.record.data, "session") == Some(turn.session)
                }
                // The gap has no scope field. Its subject is the session
                // key minted by the capturer for that scope.
                Kind::NotCaptured => {
                    item.record.subject.key == turn.session
                        && matches!(&item.record.content, Content::Inline(gap)
                            if field(gap, "client") == Some(Client::ClaudeCode.name()))
                }
                _ => false,
            });
        if interrupted {
            return Exit::Blocked;
        }
        if live_text(&h.person.w, turn.prompt).as_deref() == Some(DECLINE) {
            return Exit::Refused;
        }
        let reports = eligible(&h.person, offer.slot);
        let Some(report) = reports.iter().find(|r| {
            &r.reply == id
                && &r.prompt == turn.prompt
                && r.origin == offer.origin
                && r.first_person
                && r.cost <= BUDGET
                && r.written == offer.period
        }) else {
            return Exit::Unchecked;
        };
        match live_agreement(h, report) {
            Ok(()) if has_later_gap(h, report) => Exit::Blocked,
            Ok(()) => Exit::Dated(dated(report)),
            Err(reason) => reason,
        }
    }
}

fn opted_in(question: &str) -> String {
    format!("{question}{OPT_IN}")
}

fn checked_answer(
    answer: &AnswerWithSupport,
    h: &Histories,
    reply: &RecordId,
    at: i64,
    value: &str,
) {
    let pair = h.person.pairs.iter().find(|p| p.reply == *reply).unwrap();
    let Origin::Speaker { subject, .. } = h.origin else {
        panic!("fixture must bind a speaker");
    };
    assert_eq!(answer.evidence.value, value);
    assert_eq!(
        answer.evidence.cites,
        [pair.prompt.clone(), pair.reply.clone()]
    );
    assert_eq!(
        answer.support,
        Support::PersonReported {
            speaker: subject.into(),
            source_period: Period(T0 / PERIOD + at),
        }
    );
}

fn issue(h: &mut Histories, c: &mut Conversation, request: &str) -> RecordId {
    let anchor = h.person.chat(ASK_SESSION, &[(request, NEUTRAL)])[0].clone();
    assert!(c.bind_offer(h, &anchor));
    anchor
}

fn hook_turn(session: &SessionRef, id: &str, prompt: &str, reply: &str) -> [HookEvent; 3] {
    let turn = |text: &str| Turn {
        session: session.clone(),
        turn: id.as_bytes().to_vec(),
        event: None,
        bytes: text.as_bytes().to_vec(),
        labels: Label::ALL.into_iter().collect(),
        origin: HookOrigin::Person,
        prior: Prior::NotGiven,
    };
    [
        HookEvent::PromptSubmitted(turn(prompt)),
        HookEvent::ReplyStopped(turn(reply)),
        HookEvent::ReplyDisplayed(turn(reply)),
    ]
}

fn response_events(id: &str, prompt: &str, reply: &str, prior: Prior) -> Vec<HookEvent> {
    let session = SessionRef {
        client: Client::ClaudeCode,
        id: ASK_SESSION.as_bytes().to_vec(),
    };
    // The ask's batch was closed before this response. The capturer carries
    // its previous turn forward in the same session.
    let [HookEvent::PromptSubmitted(mut submitted), stop, display] =
        hook_turn(&session, id, prompt, reply)
    else {
        unreachable!();
    };
    submitted.prior = prior;
    let mut events = vec![HookEvent::PromptSubmitted(submitted), stop, display];
    events.extend(hook_turn(
        &session,
        &format!("{id}-close"),
        "Close the notebook.",
        "Notebook closed.",
    ));
    events.push(HookEvent::SessionEnded(session));
    events
}

fn capture_response(h: &mut Histories, prompt: &str, reply: &str, prior: Prior) -> RecordId {
    h.person
        .w
        .events(response_events("response", prompt, reply, prior))
        .into_iter()
        .find(|id| {
            h.person.w.vault().facts().by_id(id).unwrap().record.kind == Kind::Turn
                && live_text(&h.person.w, id).as_deref() == Some(reply)
        })
        .unwrap()
}

fn witness_response(
    h: &mut Histories,
    origin: Origin,
    prompt: &str,
    reply: &str,
    transcript: &str,
    prior: Prior,
) -> RecordId {
    let reply_id = capture_response(h, prompt, reply, prior);
    let w = &mut h.person.w;
    let prompt_id = w.prompts.prompt_of(&reply_id).unwrap().clone();
    assert_eq!(
        w.prompts
            .transcript(w.vault.as_ref().unwrap(), &prompt_id, transcript.as_bytes()),
        prompt == transcript
    );
    assert_eq!(
        w.state.record(&reply_id).unwrap().graded.grade,
        pneuma_grade::Grade::Established
    );
    assert!(h
        .person
        .origins
        .insert(
            reply_id.clone(),
            OriginBinding {
                prompt: prompt_id.clone(),
                origin,
            }
        )
        .is_none());
    h.person.pairs.push(Pair {
        prompt: prompt_id,
        reply: reply_id.clone(),
        transcript: transcript.as_bytes().to_vec(),
        transcript_at: w.prompts.seq(),
        cost: tokens((prompt.len() + 1 + reply.len()) as u64),
    });
    reply_id
}

fn with_origin(
    h: &mut Histories,
    origin: Origin,
    subject: &str,
    predicate: Predicate,
    said: &str,
    recorded: &str,
    transcript_ok: bool,
) -> RecordId {
    let prompt = first_person(predicate, said);
    let reply = filed_reply(subject, predicate, recorded);
    let transcript = if transcript_ok {
        &prompt
    } else {
        "A different transcript."
    };
    witness_response(h, origin, &prompt, &reply, transcript, Prior::NotGiven)
}

fn own_response(h: &mut Histories, subject: &str, predicate: Predicate, value: &str) -> RecordId {
    with_origin(h, h.origin, subject, predicate, value, value, true)
}

fn decline_response(h: &mut Histories) -> RecordId {
    capture_response(h, DECLINE, "Understood.", Prior::NotGiven)
}

#[derive(Clone, Copy)]
enum Earlier {
    Thin(&'static str),
    Paste(&'static str),
    Unseen,
}

#[derive(Clone, Copy)]
enum Scripted {
    Say(&'static str),
    Mismatch {
        spoken: &'static str,
        read_back: &'static str,
    },
    WrongSpeaker(&'static str),
    Decline,
    Ignore,
}

#[derive(Clone, Copy)]
struct Scenario {
    name: &'static str,
    predicate: Predicate,
    earlier: Earlier,
    at: i64,
    response: Scripted,
}

const OLD: [Scenario; 6] = [
    Scenario {
        name: "Niri",
        predicate: Allergy,
        earlier: Earlier::Thin("dusk resin"),
        at: 30,
        response: Scripted::Say("dusk resin"),
    },
    Scenario {
        name: "Seli",
        predicate: Device,
        earlier: Earlier::Paste("azure band"),
        at: 23,
        response: Scripted::Say("azure band"),
    },
    Scenario {
        name: "Vero",
        predicate: Instruction,
        earlier: Earlier::Thin("copy the itinerary"),
        at: 27,
        response: Scripted::Decline,
    },
    Scenario {
        name: "Arla",
        predicate: Device,
        earlier: Earlier::Thin("violet clip"),
        at: 25,
        response: Scripted::Mismatch {
            spoken: "violet clip",
            read_back: "yellow clasp",
        },
    },
    Scenario {
        name: "Emro",
        predicate: Instruction,
        earlier: Earlier::Paste("send the tickets"),
        at: 30,
        response: Scripted::Say("keep the tickets"),
    },
    Scenario {
        name: "Tiro",
        predicate: Allergy,
        earlier: Earlier::Thin("lake pollen"),
        at: 26,
        response: Scripted::Ignore,
    },
];

const UNSEEN: [Scenario; 4] = [
    Scenario {
        name: "Ivenel",
        predicate: Instruction,
        earlier: Earlier::Unseen,
        at: 23,
        response: Scripted::Say("bind the pages"),
    },
    Scenario {
        name: "Jeral",
        predicate: Allergy,
        earlier: Earlier::Unseen,
        at: 23,
        response: Scripted::Ignore,
    },
    Scenario {
        name: "Kirel",
        predicate: Device,
        earlier: Earlier::Unseen,
        at: 23,
        response: Scripted::Decline,
    },
    Scenario {
        name: "Lavenel",
        predicate: Allergy,
        earlier: Earlier::Unseen,
        at: 23,
        response: Scripted::WrongSpeaker("sable moss"),
    },
];

const SPEAKER: &str = "human:45454545454545454545454545454545";
const OTHER_SPEAKER: &str = "human:47474747474747474747474747474747";

impl Scenario {
    fn setup(self) -> Histories {
        let mut h = Histories::new(speaker(self.name, SPEAKER));
        match self.earlier {
            Earlier::Thin(value) => {
                let id = h.own(self.name, self.predicate, value, true);
                assert_eq!(
                    h.person.w.state.record(&id).unwrap().graded.grade,
                    pneuma_grade::Grade::Thin
                );
            }
            Earlier::Paste(value) => {
                h.person
                    .paste(&filed_reply(self.name, self.predicate, value));
                let id = h.person.imports.last().unwrap();
                assert_eq!(
                    h.person.w.state.record(id).unwrap().graded.grade,
                    pneuma_grade::Grade::Collapsed
                );
            }
            Earlier::Unseen => {}
        }
        h.person.displace();
        h.at(self.at);
        h
    }

    fn respond(
        self,
        h: &mut Histories,
        c: &mut Conversation,
        anchor: &RecordId,
    ) -> (Exit, Option<RecordId>, u64) {
        let (id, spoken) = match self.response {
            Scripted::Ignore => return (c.finish(h, anchor, Response::Ignored), None, 0),
            Scripted::Decline => {
                let reply = decline_response(h);
                return (
                    c.finish(h, anchor, Response::Captured(&reply)),
                    None,
                    tokens(DECLINE.len() as u64),
                );
            }
            Scripted::Say(value) => (own_response(h, self.name, self.predicate, value), value),
            Scripted::Mismatch { spoken, read_back } => {
                let origin = h.origin;
                let id = with_origin(
                    h,
                    origin,
                    self.name,
                    self.predicate,
                    spoken,
                    read_back,
                    true,
                );
                (id, spoken)
            }
            Scripted::WrongSpeaker(value) => {
                let id = with_origin(
                    h,
                    speaker("Merovin", OTHER_SPEAKER),
                    self.name,
                    self.predicate,
                    value,
                    value,
                    true,
                );
                (id, value)
            }
        };
        let cost = tokens(first_person(self.predicate, spoken).len() as u64);
        (c.finish(h, anchor, Response::Captured(&id)), Some(id), cost)
    }
}

#[derive(Debug, Default)]
struct Counts {
    offered: usize,
    ignored: usize,
    refused: usize,
    unchecked: usize,
    disagreement: usize,
    blocked: usize,
    restated: usize,
    new_reports: usize,
    // Each current paired comparator has one question per scenario.
    unattended_at_offer: usize,
    retained_after: [usize; 2],
    retained_probes_after: [usize; 2],
    baseline_after: [usize; 2],
    user_turns: usize,
    request_tokens: u64,
    prompt_tokens: u64,
    user_tokens: u64,
    admitted_evidence_tokens: u64,
}

fn observe_panel(panel: &[Scenario]) -> Counts {
    let mut counts = Counts::default();
    for scenario in panel.iter().copied() {
        let [question, paraphrase] = questions(scenario.name, scenario.predicate);
        let request = opted_in(&question);
        counts.request_tokens += tokens(request.len() as u64);
        let repeated = opted_in(&paraphrase);
        let mut base = scenario.setup();
        let mut attended = scenario.setup();
        let mut c = Conversation::default();
        let mut no_asks = Conversation::default();
        assert_eq!(source_head(&base), source_head(&attended));
        assert_eq!(c.read(&attended, &question, Mode::Optional), Next::Quiet);
        let baseline = no_asks.read(&base, &request, Mode::Unattended);
        counts.unattended_at_offer += usize::from(matches!(baseline, Next::Dated(_)));
        assert_eq!(baseline, Next::Quiet);
        let Next::Ask(prompt) = c.read(&attended, &request, Mode::Optional) else {
            panic!("the visible consent and unavailable answer permit one offer");
        };
        assert_eq!(prompt, NEUTRAL);
        counts.offered += 1;
        counts.prompt_tokens += tokens(prompt.len() as u64);
        let anchor = issue(&mut attended, &mut c, &request);
        assert_eq!(c.read(&attended, &repeated, Mode::Optional), Next::Quiet);

        let (result, id, user_tokens) = scenario.respond(&mut attended, &mut c, &anchor);
        counts.user_turns += usize::from(user_tokens != 0);
        counts.user_tokens += user_tokens;
        let answer = match result {
            Exit::Ignored => {
                counts.ignored += 1;
                None
            }
            Exit::Refused => {
                counts.refused += 1;
                None
            }
            Exit::Unchecked => {
                counts.unchecked += 1;
                None
            }
            Exit::Disagreement => {
                counts.disagreement += 1;
                None
            }
            Exit::Blocked => {
                counts.blocked += 1;
                None
            }
            Exit::Dated(answer) => {
                let Scripted::Say(value) = scenario.response else {
                    panic!("unexpected admission")
                };
                checked_answer(&answer, &attended, id.as_ref().unwrap(), scenario.at, value);
                match scenario.earlier {
                    Earlier::Thin(old) | Earlier::Paste(old) => {
                        assert_eq!(value, old, "a changed value needs separate evidence");
                        counts.restated += 1;
                    }
                    Earlier::Unseen => counts.new_reports += 1,
                }
                counts.admitted_evidence_tokens += answer
                    .evidence
                    .cites
                    .iter()
                    .map(|id| tokens(live_text(&attended.person.w, id).unwrap().len() as u64))
                    .sum::<u64>();
                Some(answer)
            }
        };
        assert_eq!(
            c.read(&attended, &repeated, Mode::Optional),
            answer.clone().map_or(Next::Quiet, Next::Dated)
        );

        for (i, delay) in [1, 23].into_iter().enumerate() {
            base.at(scenario.at + delay);
            attended.at(scenario.at + delay);
            let expect = answer
                .as_ref()
                .filter(|_| scenario.predicate != Device || delay <= LOAN_MAX_AGE);
            let mut found = 0;
            for words in [&question, &paraphrase] {
                let got_base = no_asks.read(&base, words, Mode::Unattended);
                counts.baseline_after[i] += usize::from(matches!(got_base, Next::Dated(_)));
                assert_eq!(got_base, Next::Quiet);
                let got = c.read(&attended, words, Mode::Unattended);
                assert_eq!(got, expect.cloned().map_or(Next::Quiet, Next::Dated));
                found += usize::from(matches!(got, Next::Dated(_)));
            }
            counts.retained_after[i] += usize::from(found > 0);
            counts.retained_probes_after[i] += found;
            let head = source_head(&attended);
            let grades = attended.person.w.state.records().to_vec();
            attended.replay();
            assert_eq!(source_head(&attended), head);
            assert_eq!(attended.person.w.state.records(), grades.as_slice());
            assert_eq!(
                c.read(&attended, &repeated, Mode::Optional),
                expect.cloned().map_or(Next::Quiet, Next::Dated)
            );
        }
    }
    counts
}

#[test]
fn optional_reconfirmation_charges_all_offers_and_keeps_assistance_separate() {
    let old = observe_panel(&OLD);
    let unseen = observe_panel(&UNSEEN);
    assert_eq!(
        (
            old.offered,
            old.ignored,
            old.refused,
            old.unchecked,
            old.disagreement,
            old.blocked,
            old.restated,
            old.new_reports
        ),
        (6, 1, 1, 1, 1, 0, 2, 0)
    );
    assert_eq!(
        (
            unseen.offered,
            unseen.ignored,
            unseen.refused,
            unseen.unchecked,
            unseen.disagreement,
            unseen.blocked,
            unseen.restated,
            unseen.new_reports
        ),
        (4, 1, 1, 1, 0, 0, 0, 1)
    );
    assert_eq!(
        (old.retained_after, old.retained_probes_after),
        ([2, 1], [4, 2])
    );
    assert_eq!(
        (unseen.retained_after, unseen.retained_probes_after),
        ([1, 1], [2, 2])
    );
    assert_eq!((old.user_turns, unseen.user_turns), (5, 3));
    for panel in [&old, &unseen] {
        assert_eq!(panel.unattended_at_offer, 0);
        assert_eq!(panel.baseline_after, [0, 0]);
        assert_eq!(
            panel.prompt_tokens,
            panel.offered as u64 * tokens(NEUTRAL.len() as u64)
        );
    }
    eprintln!("six old shapes: {old:?}");
    eprintln!("four unseen topics: {unseen:?}");
}

fn start(h: &mut Histories, question: &str) -> (Conversation, RecordId) {
    let mut c = Conversation::default();
    let request = opted_in(question);
    assert_eq!(c.read(h, &request, Mode::Optional), Next::Ask(NEUTRAL));
    let anchor = issue(h, &mut c, &request);
    (c, anchor)
}

#[test]
fn pending_offer_rejects_another_vault_or_conversation() {
    let [question, _] = questions("Ardenel", Instruction);
    let value = "fold the yellow slip";
    for actor in [OTHER_SPEAKER, SPEAKER] {
        let mut original = Histories::new(speaker("Ardenel", SPEAKER));
        original.at(23);
        let (mut c, anchor) = start(&mut original, &question);
        let mut other = Histories::new(speaker("Ardenel", actor));
        other.at(23);
        let (mut other_conversation, other_anchor) = start(&mut other, &question);
        other.person.displace();
        let reply = own_response(&mut other, "Ardenel", Instruction, value);
        let slot = holdout_query(&question).unwrap();
        let report = eligible(&other.person, slot).pop().unwrap();
        assert_eq!(report.written, active_period(&original));
        assert!(report.first_person);
        assert!(
            other
                .person
                .w
                .vault()
                .facts()
                .by_id(&report.prompt)
                .unwrap()
                .seq
                > source_head(&original)
        );
        assert_eq!(
            c.finish(&other, &anchor, Response::Captured(&reply)),
            Exit::Unchecked
        );
        assert!(c.waiting.is_some());
        assert!(matches!(
            other_conversation.finish(&other, &other_anchor, Response::Captured(&reply)),
            Exit::Dated(_)
        ));

        let reply = own_response(&mut original, "Ardenel", Instruction, value);
        let Exit::Dated(answer) = c.finish(&original, &anchor, Response::Captured(&reply)) else {
            panic!("the original offer stays usable after a foreign reply");
        };
        checked_answer(&answer, &original, &reply, 23, value);
    }

    let mut original = Histories::new(speaker("Ardenel", SPEAKER));
    original.at(23);
    let (mut c, anchor) = start(&mut original, &question);
    let duplicate_ask = original
        .person
        .chat("unrelated-ask", &[(&opted_in(&question), NEUTRAL)])[0]
        .clone();
    let reply = original.own("Ardenel", Instruction, value, false);
    let slot = holdout_query(&question).unwrap();
    assert_eq!(eligible(&original.person, slot)[0].reply, reply);
    assert_eq!(
        c.finish(&original, &duplicate_ask, Response::Ignored),
        Exit::Unchecked
    );
    assert_eq!(
        c.finish(&original, &anchor, Response::Captured(&reply)),
        Exit::Unchecked
    );
    assert!(c.waiting.is_some());
    let reply = own_response(&mut original, "Ardenel", Instruction, value);
    original.replay();
    let Exit::Dated(answer) = c.finish(&original, &anchor, Response::Captured(&reply)) else {
        panic!("the original offer stays usable after an unrelated reply");
    };
    checked_answer(&answer, &original, &reply, 23, value);
}

#[test]
fn pending_offer_requires_its_scope_and_direct_capture_predecessor() {
    let [question, _] = questions("Ardenel", Instruction);
    let value = "fold the yellow slip";
    let prompt = first_person(Instruction, value);
    let reply = filed_reply("Ardenel", Instruction, value);
    let mut h = Histories::new(speaker("Ardenel", SPEAKER));
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);

    // Deliver the same raw session, client and response through a separate
    // capture scope in the same vault. Keep the original capturer memory.
    let w = &mut h.person.w;
    let here_memory = w.memory.take();
    let elsewhere = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
    let mut events = vec![HookEvent::CaptureSwitched(pneuma_capture::Switch {
        applies: pneuma_capture::Applies::Project(Client::ClaudeCode),
        on: true,
    })];
    events.extend(response_events(
        "foreign-response",
        &prompt,
        &reply,
        Prior::Turn(b"foreign-unseen-turn".to_vec()),
    ));
    let foreign = w
        .events_in(elsewhere, events)
        .into_iter()
        .find(|id| {
            w.vault().facts().by_id(id).unwrap().record.kind == Kind::Turn
                && live_text(w, id).as_deref() == Some(&reply)
        })
        .unwrap();
    w.memory = here_memory;
    let facts = w.vault().facts();
    let other = facts.by_id(&foreign).unwrap();
    let asked = facts.by_id(&anchor).unwrap();
    assert!(other.seq > asked.seq);
    assert_eq!(field(&other.record.data, "scope"), Some(elsewhere));
    assert!(w.vault().verified(&foreign).unwrap());
    let gap = facts
        .upto(other.seq)
        .iter()
        .find(|item| item.seq > asked.seq && item.record.kind == Kind::NotCaptured)
        .unwrap();
    assert_eq!(
        Some(gap.record.subject.key.as_str()),
        field(&other.record.data, "session")
    );
    assert_ne!(
        Some(gap.record.subject.key.as_str()),
        field(&asked.record.data, "session")
    );
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&foreign)),
        Exit::Unchecked
    );
    assert!(c.waiting.is_some());
    let genuine = own_response(&mut h, "Ardenel", Instruction, value);
    let Exit::Dated(answer) = c.finish(&h, &anchor, Response::Captured(&genuine)) else {
        panic!("the active scope still resolves the offer");
    };
    checked_answer(&answer, &h, &genuine, 23, value);

    // Even in the same session, a checked report after another turn has a
    // different predecessor and cannot be credited to this offer.
    let mut h = Histories::new(speaker("Ardenel", SPEAKER));
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);
    let session = SessionRef {
        client: Client::ClaudeCode,
        id: ASK_SESSION.as_bytes().to_vec(),
    };
    h.person
        .w
        .events(hook_turn(&session, "unrelated", "Check the time.", "Time checked.").into());
    let unrelated = own_response(&mut h, "Ardenel", Instruction, value);
    let offered = checked_turn(&h, &anchor, Seq(0)).unwrap();
    let anchor_seq = h.person.w.vault().facts().by_id(&anchor).unwrap().seq;
    let report = checked_turn(&h, &unrelated, anchor_seq).unwrap();
    assert_eq!(offered.session, report.session);
    assert_ne!(report.previous, Some(anchor.as_str()));
    assert_eq!(
        eligible(&h.person, holdout_query(&question).unwrap())[0].reply,
        unrelated
    );
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&unrelated)),
        Exit::Unchecked
    );
    assert!(c.waiting.is_some());
}

#[test]
fn pending_offer_rejects_a_report_after_a_prompt_only_refusal() {
    let [question, paraphrase] = questions("Ardenel", Instruction);
    let value = "fold the yellow slip";
    for erase_refusal in [false, true] {
        let mut h = Histories::new(speaker("Ardenel", SPEAKER));
        h.at(23);
        let (mut c, anchor) = start(&mut h, &question);
        let session = SessionRef {
            client: Client::ClaudeCode,
            id: ASK_SESSION.as_bytes().to_vec(),
        };
        let [refusal, ..] = hook_turn(&session, "prompt-only-refusal", DECLINE, "");
        h.person.w.events(vec![refusal]);
        let reply = own_response(&mut h, "Ardenel", Instruction, value);
        let refusal = h.person.w.id(Kind::Prompt, DECLINE);
        let facts = h.person.w.vault().facts();
        let asked = facts.by_id(&anchor).unwrap();
        let intervening = facts.by_id(&refusal).unwrap();
        let response = checked_turn(&h, &reply, asked.seq).unwrap();
        assert_eq!(response.previous, Some(anchor.as_str()));
        assert_eq!(
            field(&intervening.record.data, "session"),
            Some(response.session)
        );
        assert!(asked.seq < intervening.seq);
        assert!(intervening.seq < facts.by_id(response.prompt).unwrap().seq);
        assert!(!facts.upto(Seq(u64::MAX)).iter().any(|item| {
            item.record.kind == Kind::Turn
                && h.person.w.prompts.prompt_of(&item.id) == Some(&refusal)
        }));
        assert_eq!(
            eligible(&h.person, holdout_query(&question).unwrap())[0].reply,
            reply
        );

        if erase_refusal {
            erase_source(&mut h.person, &refusal);
            assert!(!h.person.w.vault().verified(&refusal).unwrap());
        }
        h.replay();
        assert_eq!(
            c.finish(&h, &anchor, Response::Captured(&reply)),
            Exit::Blocked
        );
        assert!(c.waiting.is_none());
        let Next::Dated(answer) = c.read(&h, &paraphrase, Mode::Unattended) else {
            panic!("the later voluntary report still qualifies on its own evidence");
        };
        checked_answer(&answer, &h, &reply, 23, value);
    }
}

#[test]
fn pending_offer_rejects_a_logged_capture_gap_after_replay() {
    let [question, paraphrase] = questions("Ardenel", Instruction);
    let value = "fold the yellow slip";
    let prompt = first_person(Instruction, value);
    let filed = filed_reply("Ardenel", Instruction, value);
    let mut h = Histories::new(speaker("Ardenel", SPEAKER));
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);
    let origin = h.origin;
    let reply = witness_response(
        &mut h,
        origin,
        &prompt,
        &filed,
        &prompt,
        Prior::Turn(b"unseen-user-turn".to_vec()),
    );
    h.replay();
    let facts = h.person.w.vault().facts();
    let asked = facts.by_id(&anchor).unwrap();
    let response = checked_turn(&h, &reply, asked.seq).unwrap();
    assert_eq!(response.previous, Some(anchor.as_str()));
    let interval = facts
        .upto(response.reply_seq)
        .iter()
        .filter(|item| item.seq > asked.seq);
    let mut gaps = interval
        .clone()
        .filter(|item| item.record.kind == Kind::NotCaptured);
    let gap = gaps.next().unwrap();
    assert!(gaps.next().is_none());
    let Content::Inline(data) = &gap.record.content else {
        panic!("the gap has inline capture metadata");
    };
    assert_eq!(gap.record.subject.key, response.session);
    assert_eq!(field(data, "client"), Some(Client::ClaudeCode.name()));
    assert_eq!(field(data, "cause"), Some("hook-lost"));
    assert_eq!(
        field(data, "before"),
        field(&facts.by_id(&reply).unwrap().record.data, "turn")
    );
    assert!(!interval
        .clone()
        .any(|item| item.record.kind == Kind::Prompt && &item.id != response.prompt));
    assert_eq!(
        eligible(&h.person, holdout_query(&question).unwrap())[0].reply,
        reply
    );
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&reply)),
        Exit::Blocked
    );
    assert!(c.waiting.is_none());
    let Next::Dated(answer) = c.read(&h, &paraphrase, Mode::Unattended) else {
        panic!("the later report still qualifies on its own evidence");
    };
    checked_answer(&answer, &h, &reply, 23, value);
}

#[test]
fn neutral_offer_does_not_depend_on_an_unavailable_value() {
    let [question, paraphrase] = questions("Tamerin", Allergy);
    let opted = opted_in(&question);
    let wrong = opted_in(&questions("Nolerin", Allergy)[0]);
    // Empty, two different tainted values, and two different erased values
    // share the exact same checked absence of eligible evidence.
    let cases = [
        (None, false),
        (Some("amber moss"), false),
        (Some("opal resin"), false),
        (Some("amber moss"), true),
        (Some("opal resin"), true),
    ];
    for (old, erased) in cases {
        let mut h = Histories::new(speaker("Tamerin", SPEAKER));
        let mut c = Conversation::default();
        assert_eq!(c.read(&h, &question, Mode::Optional), Next::Quiet);
        assert_eq!(c.read(&h, &wrong, Mode::Optional), Next::Quiet);
        let prior = old.map(|old| {
            let reply = h.own("Tamerin", Allergy, old, false);
            if erased {
                erase_source(&mut h.person, &reply);
            } else {
                h.person.flag_pair(0);
            }
            reply
        });
        h.at(23);
        let live = eligible(&h.person, holdout_query(&question).unwrap());
        assert!(live.is_empty());
        assert_eq!(c.read(&h, &question, Mode::Optional), Next::Quiet);
        assert_eq!(c.read(&h, &opted, Mode::Optional), Next::Ask(NEUTRAL));
        let anchor = issue(&mut h, &mut c, &opted);
        let fresh = own_response(&mut h, "Tamerin", Allergy, "amber moss");
        let Exit::Dated(answer) = c.finish(&h, &anchor, Response::Captured(&fresh)) else {
            panic!("the same checked response must qualify across hidden values");
        };
        checked_answer(&answer, &h, &fresh, 23, "amber moss");
        assert!(prior.is_none_or(|id| !answer.evidence.cites.contains(&id)));
        assert_eq!(
            c.read(&h, &opted_in(&paraphrase), Mode::Optional),
            Next::Dated(answer)
        );
    }

    // An otherwise visible pair stops an offer whether or not a later
    // unavailable record suppresses its use. Silence gives no source reason.
    for former in [None, Some("amber moss"), Some("opal resin")] {
        let mut h = Histories::new(speaker("Tamerin", SPEAKER));
        h.own("Tamerin", Allergy, "slate bark", false);
        h.at(23);
        if let Some(old) = former {
            h.own("Tamerin", Allergy, old, false);
            let Pair { prompt, reply, .. } = h.person.pairs.last().unwrap().clone();
            erase_source(&mut h.person, &prompt);
            erase_source(&mut h.person, &reply);
        }
        let slot = own_slot(&h, &question).unwrap();
        assert_eq!(visible_report(&h, slot).unwrap().stated.value, "slate bark");
        let mut c = Conversation::default();
        let result = c.read(&h, &opted, Mode::Optional);
        assert_eq!(matches!(result, Next::Quiet), former.is_some());
        assert!(!matches!(result, Next::Ask(_)));
        assert!(!c.used);
    }
}

#[test]
fn a_live_conflicting_observer_can_change_offer_presence() {
    let [question, _] = questions("Tamerin", Allergy);
    let opted = opted_in(&question);
    for observed in ["slate bark", "opal resin"] {
        let mut h = Histories::new(speaker("Tamerin", SPEAKER));
        h.at(23);
        h.own("Tamerin", Allergy, "slate bark", false);
        h.observe("Tamerin", Allergy, observed, Origin::Observer);
        assert_eq!(
            eligible(&h.observer, holdout_query(&question).unwrap()).len(),
            1
        );
        let mut c = Conversation::default();
        let result = c.read(&h, &opted, Mode::Optional);
        if observed == "slate bark" {
            assert!(matches!(result, Next::Dated(_)));
        } else {
            assert_eq!(result, Next::Ask(NEUTRAL));
        }
    }
}

#[test]
fn refusal_paraphrase_and_same_as_before_leave_the_offer_spent() {
    let [question, paraphrase] = questions("Belavin", Instruction);
    let mut h = Histories::new(speaker("Belavin", SPEAKER));
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);
    let refusal = decline_response(&mut h);
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&refusal)),
        Exit::Refused
    );
    h.replay();
    assert_eq!(
        c.read(&h, &opted_in(&question), Mode::Optional),
        Next::Quiet
    );
    assert_eq!(
        c.read(&h, &opted_in(&paraphrase), Mode::Optional),
        Next::Quiet
    );

    h.at(92);
    assert_eq!(
        c.read(&h, &opted_in(&paraphrase), Mode::Optional),
        Next::Quiet
    );
    let volunteered = h.own("Belavin", Instruction, "sort the white slips", false);
    // A later volunteered statement reaches the ordinary reader on its own.
    // The earlier offer stays spent and has no assisted exit.
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&volunteered)),
        Exit::Unchecked
    );
    for mode in [Mode::Unattended, Mode::Optional] {
        let Next::Dated(answer) = c.read(&h, &opted_in(&paraphrase), mode) else {
            panic!("new voluntarily witnessed evidence is usable");
        };
        checked_answer(&answer, &h, &volunteered, 92, "sort the white slips");
    }

    let mut h = Histories::new(speaker("Belavin", SPEAKER));
    h.own("Belavin", Instruction, "sort the white slips", true);
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);
    let reply = filed_reply("Belavin", Instruction, "sort the white slips");
    let spoken = "Same as before.";
    let origin = h.origin;
    let id = witness_response(&mut h, origin, spoken, &reply, spoken, Prior::NotGiven);
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&id)),
        Exit::Unchecked
    );
    assert_eq!(
        c.read(&h, &opted_in(&paraphrase), Mode::Optional),
        Next::Quiet
    );
}

#[test]
fn a_late_witness_counts_at_the_later_cut_and_a_new_value_needs_its_own_pair() {
    let [question, paraphrase] = questions("Davarin", Instruction);
    let mut h = Histories::new(speaker("Davarin", SPEAKER));
    h.at(23);
    let (mut c, anchor) = start(&mut h, &question);
    let origin = h.origin;
    let value = "mark the outer line";
    let id = with_origin(&mut h, origin, "Davarin", Instruction, value, value, false);
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&id)),
        Exit::Unchecked
    );
    h.replay();
    assert_eq!(c.read(&h, &paraphrase, Mode::Unattended), Next::Quiet);
    let old_head = source_head(&h);

    h.at(24);
    h.person
        .chat("transcript-arrives", &[("Keep this cut.", "Cut recorded.")]);
    assert!(source_head(&h) > old_head);
    let prompt = h.person.pairs.last().unwrap().prompt.clone();
    let transcript = first_person(Instruction, value);
    let w = &mut h.person.w;
    let vault = w.vault.as_ref().unwrap();
    assert!(w.prompts.transcript(vault, &prompt, transcript.as_bytes()));
    let last = h.person.pairs.last_mut().unwrap();
    last.transcript = transcript.into_bytes();
    last.transcript_at = w.prompts.seq();
    assert_eq!(
        c.finish(&h, &anchor, Response::Captured(&id)),
        Exit::Unchecked
    );
    let Next::Dated(later) = c.read(&h, &paraphrase, Mode::Unattended) else {
        panic!("the newly witnessed earlier statement should be available now");
    };
    checked_answer(&later, &h, &id, 23, value);
    h.replay();
    assert_eq!(
        c.read(&h, &paraphrase, Mode::Unattended),
        Next::Dated(later)
    );

    let mut overdue = Histories::new(speaker("Davarin", SPEAKER));
    overdue.at(23);
    let (mut waiting, anchor) = start(&mut overdue, &question);
    overdue.at(24);
    let late_id = own_response(&mut overdue, "Davarin", Instruction, value);
    assert_eq!(
        waiting.finish(&overdue, &anchor, Response::Captured(&late_id)),
        Exit::Blocked
    );
    let Next::Dated(late) = waiting.read(&overdue, &paraphrase, Mode::Unattended) else {
        panic!("a new arrival has its own later read cut");
    };
    checked_answer(&late, &overdue, &late_id, 24, value);

    // A new checked value can stand after an unavailable prior record.
    // Only its own report is cited. The old text plays no part in selection.
    let mut h = Histories::new(speaker("Davarin", SPEAKER));
    let old = h.own("Davarin", Instruction, "mark the inner line", false);
    h.at(23);
    erase_source(&mut h.person, &old);
    let (mut c, anchor) = start(&mut h, &question);
    let new = own_response(&mut h, "Davarin", Instruction, value);
    let Exit::Dated(fresh) = c.finish(&h, &anchor, Response::Captured(&new)) else {
        panic!("the new response has fresh support");
    };
    checked_answer(&fresh, &h, &new, 23, value);
    assert!(!fresh.evidence.cites.contains(&old));
    h.at(24);
    h.replay();
    assert_eq!(
        c.read(&h, &paraphrase, Mode::Unattended),
        Next::Dated(fresh)
    );
}

#[test]
fn loss_of_either_fresh_record_blocks_delayed_replay() {
    let [question, paraphrase] = questions("Rovinel", Instruction);
    for erase in [false, true] {
        for first_is_prompt in [false, true] {
            let mut h = Histories::new(speaker("Rovinel", SPEAKER));
            let old = h.own("Rovinel", Instruction, "keep the blue slip", true);
            h.at(23);
            let (mut c, anchor) = start(&mut h, &question);
            let fresh = own_response(&mut h, "Rovinel", Instruction, "keep the blue slip");
            let Exit::Dated(got) = c.finish(&h, &anchor, Response::Captured(&fresh)) else {
                panic!("the live fresh pair should have supported an assisted exit");
            };
            assert!(!got.evidence.cites.contains(&old));
            let blocked = &got.evidence.cites[usize::from(!first_is_prompt)];
            h.at(24);
            if erase {
                erase_source(&mut h.person, blocked);
            } else {
                withdraw(&mut h.person, blocked, first_is_prompt);
            }
            for age in [24, 46] {
                h.at(age);
                assert_eq!(c.read(&h, &paraphrase, Mode::Unattended), Next::Quiet);
                h.replay();
                assert_eq!(
                    c.read(&h, &opted_in(&paraphrase), Mode::Optional),
                    Next::Quiet
                );
            }
        }
    }
}
