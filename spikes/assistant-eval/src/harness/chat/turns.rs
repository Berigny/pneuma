//! E67-T02. Local synthetic comparison with one owned vault and no response callback.
use super::*;
use pneuma_recall::{Refusal, LIMIT};

const TURNS: usize = 128;
const ROUNDS: usize = 21;
const READ_AT: u64 = START + 10 * (TURNS as u64 + 1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Combined,
    Separate,
    Shared,
}

const MODES: [Mode; 3] = [Mode::Combined, Mode::Separate, Mode::Shared];

#[derive(Debug, PartialEq, Eq)]
enum ReadError {
    Refused(Vec<Refusal>),
    Verify(RecallError),
    Text(HarnessError),
    DifferentHead,
}

struct Reading {
    answer: Selection,
    checks: u64,
}

fn read(
    chat: &Chat,
    topics: &[&str],
    mode: Mode,
    limit: u32,
    now: Timestamp,
    source: &dyn Verifier,
) -> (Result<Reading, ReadError>, u64) {
    let checks = Checks::new(source, mode == Mode::Shared);
    let result = (|| {
        let vault = chat.arm.vault().map_err(ReadError::Text)?;
        let cut = chat.prompts.seq();
        let facts = vault.facts().upto(Seq(u64::MAX));
        if chat.arm.index.seq() != cut
            || chat.arm.state.head() != cut
            || facts.last().map(|item| item.seq) != Some(cut)
        {
            return Err(ReadError::DifferentHead);
        }

        let joined;
        let queries = if mode == Mode::Combined {
            joined = topics.join(" ");
            vec![joined.as_str()]
        } else {
            topics.to_vec()
        };
        let mut lookups = Vec::new();
        for words in queries {
            let mut query = Query::new(words);
            query.limit = limit;
            lookups.push(
                pair_recall(
                    &chat.arm.index,
                    &chat.prompts,
                    &chat.arm.state,
                    &checks,
                    &query,
                    &chat.arm.caller,
                    now,
                )
                .map_err(ReadError::Verify)?
                .map_err(ReadError::Refused)?,
            );
        }

        let mut answer = Selection {
            lookups,
            reason: "selected",
            quotes: Vec::new(),
        };
        // A shared cap on the union can lose hits that would fit under each
        // separate cap. Conservatively withhold the whole quote packet.
        if answer
            .lookups
            .iter()
            .any(|hits| hits.pairs.len() >= limit as usize)
        {
            answer.reason = "truncated";
        } else {
            let texts = Texts(vault);
            let mut bodies = BTreeMap::new();
            for (i, topic) in topics.iter().enumerate() {
                let slot = if mode == Mode::Combined { 0 } else { i };
                let mut values = BTreeMap::new();
                let prefix = format!("{topic} tag is ");
                for prompt in answer.lookups[slot].pairs.iter().filter_map(source_prompt) {
                    let Some((grade, _)) = prompt.graded else {
                        continue;
                    };
                    if !prompt.person || prompt.terms == 0 {
                        continue;
                    }
                    let Some(&turn) = chat.turns.get(&prompt.record) else {
                        continue;
                    };
                    let body = match bodies.entry(&prompt.record) {
                        std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                        std::collections::btree_map::Entry::Vacant(e) => e.insert(
                            texts
                                .parts(&prompt.record)
                                .map_err(|error| ReadError::Text(fail("quote")(error)))?
                                .ok_or_else(|| ReadError::Text(bad("quote", "lost source")))?,
                        ),
                    };
                    for (_, text) in body {
                        if !text.ends_with('.') {
                            continue;
                        }
                        for phrase in text.split_terminator('.').map(str::trim) {
                            let Some(tag) = phrase.strip_prefix(&prefix) else {
                                continue;
                            };
                            if !tag.is_empty() && tag.bytes().all(|b| b.is_ascii_lowercase()) {
                                values.entry(tag.to_owned()).or_insert_with(|| {
                                    obj(vec![
                                        ("source", s(prompt.record.as_str())),
                                        ("turn", Value::Int(turn as u64)),
                                        ("grade", s(grade.name())),
                                        ("text", s(&format!("{phrase}."))),
                                    ])
                                });
                            }
                        }
                    }
                }
                match values.len() {
                    0 => answer.reason = "missing",
                    1 => answer.quotes.extend(values.into_values()),
                    _ => answer.reason = "conflict",
                }
            }
        }
        if answer.reason != "selected" {
            answer.quotes.clear();
        }
        Ok(Reading {
            answer,
            checks: checks.calls.get(),
        })
    })();
    (result, checks.calls.get())
}

struct Trace<'a> {
    vault: &'a dyn Verifier,
    fail_at: Option<&'a RecordId>,
    attempts: RefCell<Vec<(RecordId, Result<bool, RecallError>)>>,
}

impl Verifier for Trace<'_> {
    fn verified(&self, id: &RecordId) -> Result<bool, RecallError> {
        let result = if self.fail_at == Some(id) {
            Err(RecallError::Texts)
        } else {
            self.vault.verified(id)
        };
        self.attempts
            .borrow_mut()
            .push((id.clone(), result.clone()));
        result
    }
}

fn ids(selection: &Selection) -> Vec<&RecordId> {
    let mut ids = Vec::new();
    for pair in selection.lookups.iter().flat_map(|lookup| &lookup.pairs) {
        match pair {
            Pair::Prompt { prompt, .. } => ids.push(&prompt.record),
            Pair::Reply {
                reply,
                prompt,
                siblings,
                ..
            } => {
                ids.push(&reply.record);
                if let Attached::Prompt(prompt) = prompt {
                    ids.push(&prompt.record);
                }
                ids.extend(siblings.iter().map(|reply| &reply.record));
            }
        }
    }
    ids
}

fn long_chat(wide: bool) -> Result<(Chat, Vec<Value>), HarnessError> {
    let mut chat = Chat::with_turns(TURNS)?;
    let mut receipts = Vec::new();
    for i in 0..TURNS {
        let words = if wide {
            match i {
                0..12 => format!("Alder tag is ochre. Bay marker {i}."),
                12..24 => format!("Birch tag is bronze. Bay marker {i}."),
                _ => format!("Crate {i} arrived at the loading ramp."),
            }
        } else {
            match i {
                3 => "Alder tag is ochre. Birch tag is bronze.".to_owned(),
                27 => "Cedar tag is lilac.".to_owned(),
                69 => "Drift tag is indigo.".to_owned(),
                _ => format!("Crate {i} arrived at the loading ramp."),
            }
        };
        let receipt = chat.capture_turn(i, &words, "Acknowledged", i + 1 == TURNS)?;
        receipts.push(receipt);
    }
    Ok((chat, receipts))
}

fn lookup(
    chat: &Chat,
    topics: &[&str],
    mode: Mode,
    limit: u32,
    trace: &Trace<'_>,
) -> Result<Reading, HarnessError> {
    let (result, calls) = read(chat, topics, mode, limit, ts(READ_AT), trace);
    assert_eq!(calls as usize, trace.attempts.borrow().len());
    result.map_err(fail("turn-read"))
}

fn local_response(selection: &Selection) -> String {
    if selection.quotes.is_empty() {
        return selection.reason.to_owned();
    }
    selection
        .quotes
        .iter()
        .map(|quote| quote.str("text"))
        .collect::<Vec<_>>()
        .join(" ")
}

fn timed_profile(chat: &Chat, topics: &[&str], label: &str) -> Result<(), HarnessError> {
    let vault = chat.arm.vault()?;
    let mut reads: [Vec<u128>; 3] = std::array::from_fn(|_| Vec::new());
    let mut replies: [Vec<u128>; 3] = std::array::from_fn(|_| Vec::new());
    for round in 0..ROUNDS {
        for i in (0..MODES.len()).map(|i| (i + round) % MODES.len()) {
            let start = Instant::now();
            let (reading, _) = read(chat, topics, MODES[i], LIMIT, ts(READ_AT), vault);
            reads[i].push(start.elapsed().as_nanos());
            let reading = reading.map_err(fail("timed-read"))?;
            let start = Instant::now();
            let response = local_response(&reading.answer);
            replies[i].push(start.elapsed().as_nanos());
            std::hint::black_box(response);
        }
    }
    for (i, mode) in MODES.into_iter().enumerate() {
        reads[i].sort_unstable();
        replies[i].sort_unstable();
        let p95 = (ROUNDS * 95).div_ceil(100) - 1;
        eprintln!(
            "{label} {mode:?} read_ns {}/{} local_response_ns {}/{}",
            reads[i][ROUNDS / 2],
            reads[i][p95],
            replies[i][ROUNDS / 2],
            replies[i][p95],
        );
    }
    Ok(())
}

#[test]
fn long_turn_overlap_disjoint_and_mixed_compare_actual_checks() -> Result<(), HarnessError> {
    let (chat, receipts) = long_chat(false)?;
    let vault = chat.arm.vault()?;
    for (label, topics, overlap) in [
        ("overlap", &["Alder", "Birch"][..], true),
        ("disjoint", &["Cedar", "Drift"][..], false),
        ("mixed", &["Alder", "Birch", "Cedar", "Drift"][..], true),
    ] {
        let mut readings = Vec::new();
        let mut checked = Vec::new();
        for mode in MODES {
            let trace = Trace {
                vault,
                fail_at: None,
                attempts: RefCell::default(),
            };
            let read = lookup(&chat, topics, mode, LIMIT, &trace)?;
            let ids = ids(&read.answer);
            let attempts = trace.attempts.into_inner();
            let unique_checks = attempts.iter().map(|(id, _)| id).collect::<BTreeSet<_>>();
            let errors = attempts
                .iter()
                .filter(|(_, result)| result.is_err())
                .count();
            let rejected = attempts
                .iter()
                .filter(|(_, result)| result == &Ok(false))
                .count();
            let evidence_bytes = read
                .answer
                .quotes
                .iter()
                .map(|quote| quote.str("text").len())
                .sum::<usize>();
            assert_eq!(errors, 0);
            assert_eq!(read.answer.reason, "selected");
            assert_eq!(read.answer.quotes.len(), topics.len());
            for (topic, quote) in topics.iter().zip(&read.answer.quotes) {
                let (text, turn) = match *topic {
                    "Alder" => ("Alder tag is ochre.", 3),
                    "Birch" => ("Birch tag is bronze.", 3),
                    "Cedar" => ("Cedar tag is lilac.", 27),
                    "Drift" => ("Drift tag is indigo.", 69),
                    _ => unreachable!(),
                };
                assert_eq!(quote.str("text"), text);
                assert_eq!(quote.str("source"), receipts[turn].str("prompt"));
                assert_eq!(quote.int("turn"), Some(turn as u64 + 1));
            }
            eprintln!(
                "{label} {mode:?} checks {} distinct {} errors {errors} rejected {rejected} returned ids {} distinct {} quotes {} bytes {evidence_bytes}",
                read.checks, unique_checks.len(), ids.len(), ids.iter().collect::<BTreeSet<_>>().len(),
                read.answer.quotes.len(),
            );
            checked.push(unique_checks.into_iter().cloned().collect::<BTreeSet<_>>());
            readings.push(read);
        }
        let [combined, separate, shared] = readings.as_slice() else {
            unreachable!()
        };
        assert_eq!(separate.answer, shared.answer);
        assert_eq!(combined.answer.quotes, separate.answer.quotes);
        assert_eq!(
            ids(&combined.answer).into_iter().collect::<BTreeSet<_>>(),
            ids(&separate.answer).into_iter().collect()
        );
        assert!(checked.windows(2).all(|window| window[0] == window[1]));
        assert_eq!(combined.checks, shared.checks);
        assert_eq!(separate.checks > shared.checks, overlap);
        timed_profile(&chat, topics, label)?;
    }
    Ok(())
}

#[test]
fn combined_lookup_can_fill_its_one_cap_while_separate_topics_fit() -> Result<(), HarnessError> {
    let (chat, _) = long_chat(true)?;
    let topics = ["Alder", "Birch"];
    let vault = chat.arm.vault()?;
    let trace = || Trace {
        vault,
        fail_at: None,
        attempts: RefCell::default(),
    };
    let combined = lookup(&chat, &topics, Mode::Combined, LIMIT, &trace())?;
    let separate = lookup(&chat, &topics, Mode::Separate, LIMIT, &trace())?;
    let shared = lookup(&chat, &topics, Mode::Shared, LIMIT, &trace())?;
    assert_eq!(combined.answer.lookups[0].pairs.len(), LIMIT as usize);
    assert_eq!(combined.answer.reason, "truncated");
    assert!(combined.answer.quotes.is_empty());
    assert_eq!(separate.answer, shared.answer);
    assert_eq!(separate.answer.reason, "selected");
    assert_eq!(separate.answer.quotes.len(), 2);
    assert_eq!(
        separate
            .answer
            .lookups
            .iter()
            .map(|pairs| pairs.pairs.len())
            .collect::<Vec<_>>(),
        [12, 12],
    );
    eprintln!(
        "union cap: checks {}/{}/{}",
        combined.checks, separate.checks, shared.checks
    );
    Ok(())
}

fn receipt_id(receipt: &Value, member: &str) -> Result<RecordId, HarnessError> {
    RecordId::parse(receipt.str(member)).ok_or_else(|| bad("test", "bad receipt"))
}

#[test]
fn refusal_and_failed_check_return_no_partial_packet() -> Result<(), HarnessError> {
    let (chat, receipts) = long_chat(false)?;
    let id = receipt_id(&receipts[69], "prompt")?;
    let earlier = receipt_id(&receipts[27], "prompt")?;
    let vault = chat.arm.vault()?;
    for mode in MODES {
        let trace = Trace {
            vault,
            fail_at: Some(&id),
            attempts: RefCell::default(),
        };
        let (refused, calls) = read(&chat, &["Cedar", "Drift"], mode, 0, ts(READ_AT), &trace);
        assert_eq!(
            refused.err(),
            Some(ReadError::Refused(vec![Refusal::LimitZero]))
        );
        assert_eq!(calls, 0);
        assert!(trace.attempts.borrow().is_empty());
        let (failed, calls) = read(&chat, &["Cedar", "Drift"], mode, LIMIT, ts(READ_AT), &trace);
        assert_eq!(failed.err(), Some(ReadError::Verify(RecallError::Texts)));
        let attempts = trace.attempts.borrow();
        assert_eq!(calls as usize, attempts.len());
        assert_eq!(
            attempts.last(),
            Some(&(id.clone(), Err(RecallError::Texts)))
        );
        assert_eq!(
            attempts
                .iter()
                .filter(|(_, result)| result.is_err())
                .count(),
            1
        );
        if mode != Mode::Combined {
            assert!(attempts.contains(&(earlier.clone(), Ok(true))));
        }
        eprintln!("refusal {mode:?} calls 0; failed calls {calls}, returned ids 0");
    }
    Ok(())
}

#[test]
fn withdrawal_between_reads_changes_authority_for_all_arms() -> Result<(), HarnessError> {
    let (mut chat, receipts) = long_chat(false)?;
    let prompt = receipt_id(&receipts[3], "prompt")?;
    let reply = receipt_id(&receipts[3], "reply")?;
    let before = chat.prompts.seq();
    let topics = ["Alder", "Birch"];
    for mode in MODES {
        let vault = chat.arm.vault()?;
        let trace = Trace {
            vault,
            fail_at: None,
            attempts: RefCell::default(),
        };
        let read = lookup(&chat, &topics, mode, LIMIT, &trace)?;
        assert_eq!(read.answer.quotes.len(), 2);
        assert!(read
            .answer
            .quotes
            .iter()
            .all(|quote| quote.str("source") == prompt.as_str()));
    }
    let arm = &mut chat.arm;
    let memory = arm
        .memory
        .take()
        .ok_or_else(|| bad("capture", "no memory"))?;
    arm.clock.set(READ_AT);
    let mut capture = Capturer::resume(
        arm.vault.as_mut().ok_or_else(|| bad("vault", "closed"))?,
        memory,
    )
    .map_err(fail("resume"))?;
    capture
        .on_event(HookEvent::ActTaken(Act {
            session: hook_session("tags"),
            event: b"withdraw-trial-reply".to_vec(),
            act: ActKind::Withdraw,
            record: reply.clone(),
            with: vec![],
        }))
        .map_err(fail("withdraw"))?;
    arm.memory = Some(capture.detach());
    chat.sync()?;
    assert!(chat.prompts.seq() > before);
    let vault = chat.arm.vault()?;
    assert!(vault.verified(&reply).map_err(fail("stored reply"))?);
    assert!(chat
        .arm
        .state
        .record(&reply)
        .is_some_and(|view| view.withdrawn));
    for mode in MODES {
        let trace = Trace {
            vault,
            fail_at: None,
            attempts: RefCell::default(),
        };
        let read = lookup(&chat, &topics, mode, LIMIT, &trace)?;
        assert_eq!(read.answer.reason, "missing");
        assert!(read.answer.quotes.is_empty());
        assert!(!ids(&read.answer).contains(&&reply));
        let other = lookup(
            &chat,
            &["Cedar"],
            mode,
            LIMIT,
            &Trace {
                vault,
                fail_at: None,
                attempts: RefCell::default(),
            },
        )?;
        assert_eq!(other.answer.quotes.len(), 1);
        eprintln!(
            "withdrawal {mode:?} checks {} identifiers {} quotes 0; unrelated quote 1",
            read.checks,
            ids(&read.answer).len()
        );
    }
    Ok(())
}

#[test]
fn a_lagging_prompt_index_refuses_before_any_source_check() -> Result<(), HarnessError> {
    let mut chat = Chat::with_turns(1)?;
    chat.capture_turn(0, "Alder tag is ochre.", "Acknowledged", true)?;
    chat.prompts = PromptIndex::graded(chat.arm.vault()?.term_key());
    let vault = chat.arm.vault()?;
    let trace = Trace {
        vault,
        fail_at: None,
        attempts: RefCell::default(),
    };
    for mode in MODES {
        let (result, checks) = read(&chat, &["Alder"], mode, LIMIT, ts(READ_AT), &trace);
        assert_eq!(result.err(), Some(ReadError::DifferentHead));
        assert_eq!(checks, 0);
    }
    assert!(trace.attempts.borrow().is_empty());
    Ok(())
}
