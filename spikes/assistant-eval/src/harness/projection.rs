//! E60-T04. Delta of reply sources, in script probe order. Apply drop
//! before put. A row only authorises inspection, never a fact or answer.
//! There is no input here for a key, event table, score or future turn.
use super::*;
use pneuma_grade::{ticks, Counts, Grade};
use pneuma_lasting_facts::walk_axis::{trace, Mark, Pass};
use pneuma_lattice::Place;
use pneuma_recall::{Scope, Verifier};
use pneuma_state::Counted;
use pneuma_walks::{Open, Verdict};

#[derive(Default)]
pub(super) struct Projection<'a> {
    sources: Vec<Source<'a>>,
    log_len: usize,
}

struct Source<'a> {
    record: RecordId,
    turn: &'a str,
    path: &'a str,
    reply: &'a str,
    written: u64,
    last: Option<Shape>,
}

// Only fields affecting the projected grade, availability or walk. Age
// advances even on unchanged entries. A fade boundary changes availability.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Shape {
    grade: Grade,
    availability: &'static str,
    place: Place,
    citations: u32,
    counts: Counts,
}

impl<'a> Projection<'a> {
    pub(super) fn capture(
        &mut self,
        ids: &[RecordId],
        turn: &'a str,
        path: &'a str,
        reply: &'a str,
        written: u64,
    ) {
        // Paste combines both sides. No reply is inferred from partial
        // material, an ambiguous set of versions or an absent receipt.
        if let [id] = ids {
            if matches!(path, "hook" | "card") {
                self.sources.push(Source {
                    record: id.clone(),
                    turn,
                    path,
                    reply,
                    written,
                    last: None,
                });
            }
        }
    }

    pub(super) fn before(
        &mut self,
        arm: &VaultArm,
        probe: &str,
        at: Timestamp,
    ) -> Result<Value, HarnessError> {
        let log = arm.vault()?.facts().upto(Seq(u64::MAX));
        if arm.index.seq() != arm.state.head()
            || log.last().map(|row| row.seq) != Some(arm.state.head())
        {
            return Err(bad("projection", "different log heads"));
        }
        // In this private throwaway vault, a use append cannot change
        // an already verified blob. Recheck the bytes after every other
        // kind of append. Always recompute standing, scope and the walk
        // inputs from the live fold, even for consecutive probes.
        let only_uses = log
            .get(self.log_len..)
            .is_some_and(|tail| tail.iter().all(|entry| entry.record.kind == Kind::Use));
        self.log_len = log.len();
        let scope = arm.caller.read_scope();
        let now = period_of(at).0;
        let mut put = Vec::new();
        let mut drop = Vec::new();
        for src in &mut self.sources {
            let next = src.check(arm, &scope, now, only_uses)?;
            if src.last == next.map(|(shape, _)| shape) {
                continue;
            }
            if let Some((shape, ticks)) = next {
                if let Some(row) = src.row(shape, ticks) {
                    put.push(row);
                    src.last = Some(shape);
                    continue;
                }
            }
            if src.last.take().is_some() {
                drop.push(s(src.turn));
            }
        }
        Ok(obj(vec![
            ("t", s("projection")),
            ("probe", s(probe)),
            ("head", Value::Int(arm.head())),
            ("put", Value::List(put)),
            ("drop", Value::List(drop)),
        ]))
    }
}

impl Source<'_> {
    fn check(
        &self,
        arm: &VaultArm,
        scope: &Scope,
        now: i64,
        only_uses: bool,
    ) -> Result<Option<(Shape, u64)>, HarnessError> {
        let id = &self.record;
        let (Some(v), Some(doc)) = (arm.state.record(id), arm.index.doc(id)) else {
            return Ok(None);
        };
        let path = if self.path == "hook" {
            "hook-stop"
        } else {
            "card"
        };
        if v.kind != Kind::Turn
            || doc.scope != *scope
            || doc.path.as_deref() != Some(path)
            || v.tainted
            || v.withdrawn
            || v.erased
            || v.matched == Some(false)
            || v.standing.demoted
            || v.standing.disputed
            || matches!(v.graded.grade, Grade::Collapsed | Grade::Disputed)
            || now < v.written.0
            || !v
                .items
                .iter()
                .any(|(item, _)| *item == Counted::DisplayWitness)
        {
            return Ok(None);
        }
        let Some(place) = v.place.as_ref().and_then(|p| Place::parse(&p.place)) else {
            return Ok(None);
        };
        let windows = &pneuma_decide::shipped()
            .map_err(fail("projection"))?
            .decay
            .windows;
        let ticks = ticks(&v.history, now, windows).map_err(fail("projection"))?;
        let skips = skip_states(
            v.graded.grade,
            now - v.written.0,
            ticks,
            v.matched,
            v.erased,
            v.withdrawn,
            windows,
        );
        let availability = match skips.as_slice() {
            [] => "ordinary",
            ["faded"] if matches!(v.graded.grade, Grade::Established | Grade::Durable) => {
                "retention"
            }
            _ => return Ok(None),
        };
        if !only_uses || self.last.is_none() {
            let vault = arm.vault()?;
            if !vault.verified(id).map_err(fail("projection"))? {
                return Ok(None);
            }
            let parts = Texts(vault).parts(id).map_err(fail("projection"))?;
            if !matches!(parts.as_deref(), Some([(Form::Text, text)]) if text == self.reply) {
                return Ok(None);
            }
        }
        let citations = v
            .items
            .iter()
            .filter(|(kind, _)| *kind == Counted::Citation)
            .count();
        Ok(Some((
            Shape {
                grade: v.graded.grade,
                availability,
                place,
                citations: u32::try_from(citations).map_err(fail("projection"))?,
                counts: v.counts,
            },
            ticks,
        )))
    }

    fn row(&self, shape: Shape, ticks: u64) -> Option<Value> {
        let walk = trace(shape.place, shape.citations, shape.counts, &Open::none());
        if walk.verdict != Verdict::Lawful {
            return None;
        }
        let visits = walk
            .visits
            .into_iter()
            .map(|v| {
                let pass = match v.pass {
                    Pass::FromOrigin => 0,
                    Pass::FromRelation(n) => u64::from(n),
                };
                let mark = match v.mark {
                    Mark::Origin => "0",
                    Mark::Distinction => "1",
                    Mark::Relation => "2",
                    Mark::Manifestation => "3",
                    Mark::Constraint => "O",
                    Mark::Adaptation => "X",
                };
                Value::List(vec![s(&v.category.to_string()), Value::Int(pass), s(mark)])
            })
            .collect();
        Some(obj(vec![
            ("turn", s(self.turn)),
            ("path", s(self.path)),
            ("written", Value::Int(self.written)),
            ("grade", s(shape.grade.name())),
            ("ticks_at_put", Value::Int(ticks)),
            ("availability", s(shape.availability)),
            ("visits", Value::List(visits)),
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list<'a>(line: &'a Value, key: &str) -> &'a [Value] {
        let Some(Value::List(values)) = line.get(key) else {
            panic!("missing {key}")
        };
        values
    }

    #[test]
    fn projection_deltas_strip_to_identical_trace_order_results_and_use_history() {
        let params = Params {
            periods: 2,
            probe_every: 1,
            ..Params::default()
        };
        let settings = Settings {
            trace: true,
            ..Settings::default()
        };
        let person = crate::generate_axes(&params);
        let run = |enabled| {
            let dir = tempfile::tempdir().expect("throwaway directory");
            run_with_projection(
                &person,
                &params,
                &settings,
                dir.path(),
                &[Prototype::Order],
                enabled,
            )
            .expect("run")
        };
        let plain = run(false);
        let expanded = run(true);
        let mut stripped = String::new();
        for (record, line) in expanded
            .records
            .iter()
            .zip(expanded.text.split_inclusive('\n'))
        {
            if record.str("t") != "projection" {
                stripped.push_str(line);
            }
        }
        assert_eq!(stripped.as_bytes(), plain.text.as_bytes());
        let projections = expanded.of("projection");
        let probes = person.of("probe");
        assert_eq!(projections.len(), probes.len());
        assert!(projections.len() > 1);
        let mut seen = BTreeSet::new();
        let mut head = 0;
        let turns = person
            .of("turn")
            .into_iter()
            .map(|t| (t.str("id"), t))
            .collect::<BTreeMap<_, _>>();
        for (row, probe) in projections.iter().zip(probes) {
            assert_eq!(row.str("probe"), probe.str("id"));
            let next = row.int("head").expect("pre-use head");
            // A repeated ordinary use can be an idempotent append.
            assert!(next >= head);
            head = next;
            for turn in list(row, "drop") {
                let Value::Str(name) = turn else {
                    panic!("missing id")
                };
                assert!(seen.remove(name.as_str()));
            }
            for put in list(row, "put") {
                let turn = turns[put.str("turn")];
                assert_eq!(put.int("written"), turn.int("period"));
                assert!(turn.int("period") <= probe.int("period"));
                assert!(turn.get("outside").is_none());
                assert!(matches!(put.str("path"), "hook" | "card"));
                assert_eq!(turn.str("path"), put.str("path"));
                seen.insert(put.str("turn"));
            }
        }
        assert!(!seen.is_empty());
        let last = expanded.of("vault")[0].int("head").expect("final head");
        assert!((head..=head + 1).contains(&last));
    }

    #[test]
    fn removing_the_keys_and_fact_annotations_leaves_every_projection_unchanged() {
        let params = Params {
            periods: 1,
            ..Params::default()
        };
        let mut person = crate::generate_axes(&params);
        let project = |person: &Person| {
            let dir = tempfile::tempdir().expect("throwaway directory");
            let output =
                run_with_projection(person, &params, &Settings::default(), dir.path(), &[], true)
                    .expect("run");
            output
                .records
                .into_iter()
                .filter(|row| row.str("t") == "projection")
                .collect::<Vec<_>>()
        };
        let before = project(&person);
        assert!(!before.is_empty() && !list(&before[0], "put").is_empty());
        // Keep actual capture acts intact. Only the scorer needs the labels.
        person.records.retain(|r| match r.str("t") {
            "key" => false,
            "event" => matches!(r.str("kind"), "retract" | "erase"),
            _ => true,
        });
        for row in &mut person.records {
            if row.str("t") == "turn" {
                if let Value::Obj(fields) = row {
                    fields.insert("kind".to_owned(), s("tainted"));
                }
            }
        }
        person.text.clear();
        for row in &person.records {
            row.write(&mut person.text);
            person.text.push('\n');
        }
        assert_eq!(before, project(&person));
    }

    const START: u64 = 1_796_428_800;

    fn fixture() -> Script {
        let turns = [
            "hook", "hook", "hook", "card", "paste", "hook", "hook", "hook",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, path)| {
            let period = u64::from(i == 7);
            Turn {
                id: format!("t{i}"),
                chat: format!("chat{period}"),
                period,
                at: START + period * PERIOD + 30 * i as u64,
                path: path.into(),
                text: "Where?".into(),
                reply: format!("Name{i} visits Port{i}."),
                source: (i == 5).then(|| "outside".to_owned()),
                outside: (i == 5).then(|| "outside material".to_owned()),
                tainted: false,
                states: vec![i],
            }
        })
        .collect();
        Script {
            facts: vec![],
            turns,
            probes: vec![],
            periods: vec![],
            start: START,
        }
    }

    fn first_chat<'a>(dir: &Path, script: &'a Script) -> (VaultArm, Projection<'a>) {
        let mut arm = VaultArm::open(dir, 47, START - 60, script.turns.len()).expect("open");
        arm.chat(
            script,
            &Period {
                turns: (0..7).collect(),
                ..Period::default()
            },
        )
        .expect("capture");
        let mut pool = Projection::default();
        // Include even the web turn here to test the fold's own exclusion.
        for (i, t) in script.turns[..7].iter().enumerate() {
            pool.capture(&arm.records_of[i], &t.id, &t.path, &t.reply, t.period);
        }
        (arm, pool)
    }

    fn ids(row: &Value) -> Vec<&str> {
        list(row, "put")
            .iter()
            .map(|entry| entry.str("turn"))
            .collect()
    }

    #[test]
    fn blocked_paths_taint_withdrawal_and_erasure_cannot_enter_or_remain() {
        let script = fixture();
        let dir = tempfile::tempdir().expect("throwaway directory");
        let (mut arm, mut pool) = first_chat(dir.path(), &script);
        assert!(
            arm.state
                .record(&arm.records_of[6][0])
                .expect("inherited")
                .tainted
        );
        pool.capture(
            &arm.records_of[1],
            "different",
            "hook",
            "a different reply",
            0,
        );
        let first = pool.before(&arm, "x", ts(START + 300)).expect("first");
        assert_eq!(ids(&first), ["t0", "t1", "t2", "t3"]);
        let again = pool.before(&arm, "y", ts(START + 301)).expect("unchanged");
        assert!(ids(&again).is_empty() && list(&again, "drop").is_empty());
        arm.chat(
            &script,
            &Period {
                turns: vec![7],
                acts: vec![
                    PersonAct {
                        event: "withdraw".into(),
                        erase: false,
                        fact: 1,
                    },
                    PersonAct {
                        event: "erase".into(),
                        erase: true,
                        fact: 2,
                    },
                ],
                probes: vec![],
            },
        )
        .expect("actions");
        assert_eq!((arm.counts.withdrawn, arm.counts.erased), (1, 1));
        let changed = pool
            .before(&arm, "z", ts(START + PERIOD + 300))
            .expect("changed");
        for id in ["t1", "t2"] {
            assert!(list(&changed, "drop").contains(&s(id)));
            assert!(!ids(&changed).contains(&id));
        }
    }

    #[test]
    fn earned_visits_keep_category_and_pass_without_inventing_a_citation() {
        let script = fixture();
        let dir = tempfile::tempdir().expect("throwaway directory");
        let (mut arm, mut pool) = first_chat(dir.path(), &script);
        let head = arm.head();
        let grades = arm.state.records().to_vec();
        let delta = pool.before(&arm, "x", ts(START + 300)).expect("projection");
        let row = &list(&delta, "put")[1];
        assert_eq!(row.str("turn"), "t1");
        let visits = list(row, "visits");
        let mark = |category: &str, pass: u64, name: &str| {
            Value::List(vec![s(category), Value::Int(pass), s(name)])
        };
        assert_eq!(visits[..4], ["0", "O", "X", "3"].map(|m| mark("b0", 0, m)));
        assert_eq!(visits[4..], ["0", "O", "X"].map(|m| mark("b1", 0, m)));
        assert_eq!(grades, arm.state.records());
        assert_eq!(head, arm.head());
        arm.caller.scope = key32("other", 47);
        let changed = pool
            .before(&arm, "y", ts(START + 301))
            .expect("wrong project");
        assert_eq!(list(&changed, "drop").len(), ids(&delta).len());
        assert!(ids(&changed).is_empty());
    }

    #[test]
    fn age_can_retain_a_faded_established_reply_but_never_restore_a_thin_one() {
        let script = fixture();
        let dir = tempfile::tempdir().expect("throwaway directory");
        let (arm, mut pool) = first_chat(dir.path(), &script);
        let before = pool.before(&arm, "a", ts(START + 300)).expect("live");
        let rows = list(&before, "put");
        assert_eq!(rows[0].str("grade"), "thin");
        assert_eq!(rows[1].str("grade"), "established");
        assert!(rows.iter().all(|r| r.str("availability") == "ordinary"));
        let at = |n: u64| ts(START + n * PERIOD + 300);
        let old = pool.before(&arm, "b", at(20)).expect("rolled off");
        assert!(list(&old, "drop").contains(&s("t0")));
        assert!(!list(&old, "drop").contains(&s("t1")));
        let faded = pool.before(&arm, "c", at(21)).expect("faded");
        assert!(ids(&faded).contains(&"t1"));
        assert!(!ids(&faded).contains(&"t0"));
        for entry in list(&faded, "put") {
            assert_eq!(entry.str("availability"), "retention");
            assert_eq!(entry.int("ticks_at_put"), Some(3));
            assert_eq!(entry.str("grade"), "established");
        }
        let tail = pool.before(&arm, "d", at(456)).expect("tail");
        assert!(ids(&tail).is_empty() && list(&tail, "drop").is_empty());
    }
}
