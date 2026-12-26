//! E59-T07, dated probes. The reader sees a checked cut and question words.
//! Archive turn lists participate only in candidate union and scoring.
#![allow(clippy::unwrap_used)]

#[path = "../../lasting-facts/tests/harness/mod.rs"]
mod world;

use std::collections::{BTreeMap, BTreeSet};
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use pneuma_assistant_eval::harness::{lower_bound, tokens, upper_bound};
use pneuma_assistant_eval::{generate_axes, Params, Person, Value};
use pneuma_capture::{ActKind, HookEvent, ToolKind, ToolPart, ToolUse};
use pneuma_lasting_facts::axes::{Axes, Columns, Query, Rows, Snapshot, Tree};
use pneuma_lasting_facts::derived::PREDICATES;
use pneuma_lasting_facts::place_question::{InScope, Leg, Placement};
use pneuma_match::Form;
use pneuma_profile::RecordId;
use pneuma_recall::Verifier;
use pneuma_vault::content_hash;
use world::{caller, chat, Texts, World, HERE};

const LAYOUTS: [&str; 4] = ["scan", "axes", "columns", "tree"];

fn ns<T>(op: impl FnOnce() -> T) -> (T, u128) {
    let start = Instant::now();
    let result = black_box(op());
    (result, start.elapsed().as_nanos())
}

#[derive(Default)]
struct LayoutTimes {
    peak_bytes: usize,
    build: Vec<u128>,
    lookup: Vec<u128>,
    warm_path: Vec<u128>,
}

#[derive(Default)]
struct Times {
    placements: Vec<u128>,
    empty_placements: Vec<u128>,
    read_for_placement: Vec<u128>,
    read_for_lookup: Vec<u128>,
    resolve_day: Vec<u128>,
    verify_results: Vec<u128>,
    layout: [LayoutTimes; 4],
    peak_day_rows: usize,
    peak_cut_rows: usize,
    cuts: usize,
    placed: usize,
}

struct Day<'a> {
    rows: &'a Rows<'a>,
    axes: Axes<'a>,
    columns: Columns<'a>,
    tree: Tree<'a>,
}

impl<'a> Day<'a> {
    fn build(rows: &'a Rows<'a>, times: &mut Times, bytes_at_cut: &mut [usize; 4]) -> Self {
        let (axes, a) = ns(|| Axes::new(rows));
        let (columns, c) = ns(|| Columns::new(rows));
        let (tree, t) = ns(|| Tree::new(rows));
        // Use the same field widths as the original-history comparison.
        for (i, (elapsed, bytes)) in [
            (0, 0),
            (a, axes.payload_bytes()),
            (c, columns.payload_bytes()),
            (t, tree.payload_bytes()),
        ]
        .into_iter()
        .enumerate()
        {
            times.layout[i].build.push(elapsed);
            bytes_at_cut[i] += bytes;
        }
        times.peak_day_rows = times.peak_day_rows.max(rows.all().len());
        Self {
            rows,
            axes,
            columns,
            tree,
        }
    }

    fn find(&self, layout: usize, query: &Query) -> Vec<usize> {
        match layout {
            0 => self.rows.filter(query),
            1 => self.axes.find(query),
            2 => self.columns.find(query),
            3 => self.tree.find(query),
            _ => unreachable!(),
        }
    }

    fn leg(&self, layout: usize, leg: &Leg) -> Vec<usize> {
        let mut found = self.find(layout, &leg.range);
        if leg.range.day.is_some() {
            let undated = Query {
                day: None,
                ..leg.range.clone()
            };
            found.extend(
                self.find(layout, &undated)
                    .into_iter()
                    .filter(|&row| self.rows.all()[row].claim.from.is_none()),
            );
        }
        found.sort_unstable();
        found.dedup();
        found
    }
}

fn sources(
    layout: usize,
    days: &BTreeMap<u64, Day<'_>>,
    legs: &[Leg],
) -> (Vec<Vec<usize>>, Vec<RecordId>) {
    let mut by_claim = BTreeMap::new();
    let offsets = legs
        .iter()
        .map(|leg| {
            let day = &days[&leg.as_of];
            let ids = day.leg(layout, leg);
            for &id in &ids {
                let row = &day.rows.all()[id];
                by_claim.insert(&row.id, &row.claim.fact.rests_on);
            }
            ids
        })
        .collect();
    let mut seen = BTreeSet::new();
    let records = by_claim
        .into_values()
        .flatten()
        .filter(|c| seen.insert(&c.record))
        .map(|c| c.record.clone())
        .collect();
    (offsets, records)
}

fn at_cut(w: &World, today: u64, words: &[&str], times: &mut Times) -> Vec<Vec<RecordId>> {
    let vault = w.vault();
    let texts = Texts(vault);
    let scope = InScope {
        index: &w.ix,
        scope: caller(HERE).read_scope(),
        verify: vault,
    };
    let head = w.state.head();
    assert_eq!(w.ix.seq(), head);
    let (read, elapsed) = ns(|| {
        scope
            .read(vault.facts(), &w.state, &texts, vault.term_key(), today)
            .unwrap()
    });
    times.read_for_placement.push(elapsed);
    let mut parser = read.questions();
    let placed: Vec<(Placement, u128)> = words
        .iter()
        .map(|q| ns(|| parser.ask(q).unwrap()))
        .collect();
    let days: BTreeSet<_> = placed
        .iter()
        .flat_map(|(p, _)| p.ranges().iter().map(|leg| leg.as_of))
        .collect();

    let (snapshot, elapsed) = ns(|| {
        Snapshot::read(
            vault.facts(),
            &w.state,
            &texts,
            &scope,
            vault.term_key(),
            &[],
        )
        .unwrap()
    });
    times.read_for_lookup.push(elapsed);
    let tables: BTreeMap<_, _> = days
        .into_iter()
        .map(|day| {
            let (rows, elapsed) = ns(|| snapshot.on(day).unwrap());
            times.resolve_day.push(elapsed);
            (day, rows)
        })
        .collect();
    let mut bytes = [0; 4];
    let layouts: BTreeMap<_, _> = tables
        .iter()
        .map(|(&day, rows)| (day, Day::build(rows, times, &mut bytes)))
        .collect();
    for (time, size) in times.layout.iter_mut().zip(bytes) {
        time.peak_bytes = time.peak_bytes.max(size);
    }
    times.cuts += 1;
    times.peak_cut_rows = times
        .peak_cut_rows
        .max(tables.values().map(|rows| rows.all().len()).sum());

    let out = placed
        .iter()
        .enumerate()
        .map(|(i, (placement, elapsed))| {
            if placement.ranges().is_empty() {
                times.empty_placements.push(*elapsed);
                assert!(placement.claims().is_empty());
                return Vec::new();
            }
            times.placements.push(*elapsed);
            times.placed += 1;
            // Rotate measured lookup order. Keep the same rows, ranges, claim
            // ordering and undated handling in each arm.
            let mut measured = [0; 4];
            let mut results = Vec::new();
            for shift in 0..LAYOUTS.len() {
                let layout = (i + shift) % LAYOUTS.len();
                let (found, time) = ns(|| sources(layout, &layouts, placement.ranges()));
                measured[layout] = time;
                results.push(found);
            }
            assert!(
                results.iter().all(|found| found == &results[0]),
                "layout disagreement for {}",
                words[i]
            );
            let records = results.swap_remove(0).1;
            assert_eq!(
                records,
                placement.widen(&[]),
                "E59-T05 parity for {}",
                words[i]
            );

            let (_, recheck) = ns(|| {
                for record in &records {
                    let view = w.state.record(record).unwrap();
                    assert!(view.seq <= head && scope.verified(record).unwrap());
                    assert!(!view.tainted && !view.withdrawn && !view.erased);
                }
            });
            times.verify_results.push(recheck);
            for (arm, t) in times.layout.iter_mut().zip(measured) {
                arm.lookup.push(t);
                arm.warm_path.push(elapsed + t + recheck);
            }
            records
        })
        .collect();
    assert_eq!(w.state.head(), head);
    out
}

// Widening keeps the archive list byte-for-byte at the start. This routine
// sees projected turn ids after verification, never scored fact ids.
fn widen<'a>(ordinary: &[&'a str], checked: &[&'a str]) -> Vec<&'a str> {
    let mut result = ordinary.to_vec();
    let mut seen: BTreeSet<_> = ordinary.iter().copied().collect();
    result.extend(checked.iter().copied().filter(|&id| seen.insert(id)));
    result
}

#[test]
fn dated_layouts_match_the_scan_and_keep_ordinary_candidates() {
    let mut w = World::of(chat(
        "older",
        "Read back the note.",
        "From day 2, Al lives in Brinevale.",
    ));
    w.events(chat(
        "newer",
        "Read back the note.",
        "From day 7, Al lives in Covevale.",
    ));
    w.events(chat(
        "undated",
        "Read back the note.",
        "Bo lives in Fernvale.",
    ));
    w.events(chat(
        "withdraw",
        "Read back the note.",
        "Cy lives in Oakvale.",
    ));
    let withdrawn = w.reply("Cy lives in Oakvale.");
    w.act(&withdrawn, ActKind::Withdraw).unwrap();
    w.events_in(
        world::ELSEWHERE,
        chat("other", "Read back the note.", "De lives in Elmvale."),
    );
    let old = w.reply("From day 2, Al lives in Brinevale.");
    let now = w.reply("From day 7, Al lives in Covevale.");
    let bo = w.reply("Bo lives in Fernvale.");
    let mut times = Times::default();
    let actual = at_cut(
        &w,
        9,
        &[
            "Where did Al live on day 3 and where on day 9?",
            "Where did Bo live on day 3?",
            "Where do Al and Bo live now?",
            "Where do Al and De live now?",
            "Where does Cy live?",
            "Where did Al live on day 10?",
            "Did anyone mention a town?",
        ],
        &mut times,
    );
    let set = |v: &[RecordId]| v.iter().cloned().collect::<BTreeSet<_>>();
    assert_eq!(set(&actual[0]), BTreeSet::from([old, now.clone()]));
    assert_eq!(actual[1], std::slice::from_ref(&bo));
    assert_eq!(set(&actual[2]), BTreeSet::from([now, bo]));
    assert!(actual[3..].iter().all(Vec::is_empty));
    assert_eq!(times.placed, 3);
    assert_eq!(times.layout.map(|t| t.lookup.len()), [3; 4]);
    assert_eq!(
        widen(&["first", "first", "second"], &["second", "third"]),
        ["first", "first", "second", "third"]
    );
}

fn pinned(seed: u64, periods: u64) -> &'static str {
    match (seed, periods) {
        (47, 92) => "468b3d40036e7115ba00382ef08f4a86b133038f5ce3af22f3e1ac79cd72e948",
        (47, 276) => "a2c032e2fcb239b3d4115a96fa4055fd5bcc504b6cde26510a79a7da8267ec0d",
        (1, 92) => "0936bc695ffe8d12a50618a4a931fe1bece7878b6937f0668ec04dc2b5cf9858",
        (1, 276) => "f0ad7ba37337223e562adf83002b220e4deb25fd70f7c323823bfcc2ddca4181",
        _ => panic!("unrecorded archive"),
    }
}

struct Archived {
    turns: Vec<String>,
    hit: bool,
    empty: bool,
    stale: usize,
    closed: usize,
    tainted: usize,
}

// The fields used below come from exact digest-pinned canonical result
// lines. The id arrays contain only generated alphanumeric ids.
fn archive_field<'a>(line: &'a str, name: &str) -> &'a str {
    line.split_once(&format!("\"{name}\":")).unwrap().1
}

fn archive_scalar<'a>(line: &'a str, name: &str) -> &'a str {
    archive_field(line, name).split([',', '}']).next().unwrap()
}

fn archive_ids<'a>(line: &'a str, name: &str) -> Vec<&'a str> {
    let ids = archive_field(line, name)
        .strip_prefix('[')
        .unwrap()
        .split_once(']')
        .unwrap()
        .0;
    if ids.is_empty() {
        return Vec::new();
    }
    ids.split(',')
        .map(|s| {
            let id = s.strip_prefix('"').unwrap().strip_suffix('"').unwrap();
            assert!(!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()));
            id
        })
        .collect()
}

fn archive(dir: &Path, params: &Params, person: &Person) -> BTreeMap<String, Archived> {
    let name = format!("{}-{}.jsonl", params.seed, params.periods);
    let input = std::fs::read(dir.join(format!("expanded-{name}"))).unwrap();
    assert_eq!(input, person.text.as_bytes(), "expanded script {name}");
    let file = dir.join(format!("axes-{name}"));
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(
        content_hash(&bytes),
        format!("sha256:{}", pinned(params.seed, params.periods)),
        "archived run {name}",
    );
    let mut lines = std::str::from_utf8(&bytes).unwrap().lines();
    let (_, sha) = lines.next().unwrap().split_once("\"person\":{").unwrap();
    let sha = archive_scalar(sha.split_once('}').unwrap().0, "sha256").trim_matches('"');
    assert_eq!(format!("sha256:{sha}"), content_hash(&input));
    let mut rows = BTreeMap::new();
    for line in
        lines.filter(|line| line.contains("\"t\":\"result\"") && line.contains("\"arm\":\"vault\""))
    {
        let probe = archive_scalar(line, "probe").trim_matches('"');
        if !probe.starts_with("xp") {
            continue;
        }
        let number = |field| archive_scalar(line, field).parse::<usize>().unwrap();
        let turns = archive_ids(line, "turns");
        assert_eq!(number("unmapped"), 0);
        assert_eq!(number("items"), turns.len());
        assert!(rows
            .insert(
                probe.to_owned(),
                Archived {
                    turns: turns.into_iter().map(str::to_owned).collect(),
                    hit: archive_scalar(line, "hit").parse::<bool>().unwrap(),
                    empty: archive_scalar(line, "empty").parse::<bool>().unwrap(),
                    stale: archive_ids(line, "stale").len(),
                    closed: archive_ids(line, "closed").len(),
                    tainted: number("tainted"),
                }
            )
            .is_none());
    }
    rows
}

// Same necessary reply-text screen and hook exposure handling as the
// E59-T05 reconstruction. It never receives a scored fact or probe kind.
fn may_supply_fact(reply: &str) -> bool {
    PREDICATES.entries.iter().flat_map(|p| p.wordings).any(|s| {
        reply.contains(
            s.strip_prefix("{subject}")
                .unwrap()
                .strip_suffix("{value}.")
                .unwrap(),
        )
    })
}

fn capture(w: &mut World, turn: &Value, prior: Option<&Value>) -> RecordId {
    let id = turn.str("id");
    let mut events = Vec::new();
    if let Some(source) = prior {
        let mut first = world::asked(
            id,
            source.str("id"),
            source.str("text"),
            source.str("reply"),
        );
        let part = |name| ToolPart {
            form: Form::Text,
            bytes: source.str(name).as_bytes().to_vec(),
        };
        first.insert(
            1,
            HookEvent::ToolUsed(ToolUse {
                session: world::session(id),
                turn: source.str("id").as_bytes().to_vec(),
                kind: ToolKind::WebFetch,
                input: part("source"),
                output: part("outside"),
            }),
        );
        events.extend(first);
    }
    events.extend(chat(id, turn.str("text"), turn.str("reply")));
    w.events(events);
    let record = w.reply(turn.str("reply"));
    assert_eq!(w.state.record(&record).unwrap().tainted, prior.is_some());
    record
}

// The event labels only implement scripted lifecycle acts here.
// All retrieval inputs come from the resulting vault and question words.
#[derive(Default)]
struct Replay<'a> {
    labels: BTreeMap<RecordId, &'a str>,
    by_turn: BTreeMap<&'a str, RecordId>,
    by_fact: BTreeMap<&'a str, Vec<RecordId>>,
    exposure: BTreeMap<&'a str, &'a Value>,
}

impl<'a> Replay<'a> {
    fn turn(&mut self, w: &mut World, turn: &'a Value) {
        if turn.str("path") != "hook" {
            return;
        }
        if turn.get("source").is_some() && turn.get("outside").is_some() {
            self.exposure.insert(turn.str("chat"), turn);
        }
        if !may_supply_fact(turn.str("reply")) {
            return;
        }
        let record = capture(w, turn, self.exposure.get(turn.str("chat")).copied());
        let id = turn.str("id");
        assert!(self.by_turn.insert(id, record.clone()).is_none());
        assert!(self.labels.insert(record, id).is_none());
    }

    fn event(&mut self, w: &mut World, e: &'a Value) {
        let fact = e.str("fact");
        match e.str("kind") {
            "retract" | "erase" => {
                for record in self.by_fact.remove(fact).unwrap_or_default() {
                    if e.str("kind") == "erase" {
                        w.erase(&record);
                    } else {
                        w.act(&record, ActKind::Withdraw).unwrap();
                    }
                }
            }
            _ => {
                if let Some(id) = self.by_turn.get(e.str("turn")) {
                    self.by_fact.entry(fact).or_default().push(id.clone());
                }
            }
        }
    }
}

fn list<'a>(obj: &'a Value, field: &str) -> Vec<&'a str> {
    let Some(Value::List(values)) = obj.get(field) else {
        panic!("missing {field}")
    };
    values
        .iter()
        .map(|v| match v {
            Value::Str(s) => s.as_str(),
            _ => panic!("bad id"),
        })
        .collect()
}

struct Scorer<'a> {
    keys: BTreeMap<&'a str, &'a Value>,
    facts: BTreeMap<&'a str, &'a Value>,
    turns: BTreeMap<&'a str, &'a Value>,
    carried: BTreeMap<&'a str, Vec<&'a str>>,
}

impl<'a> Scorer<'a> {
    fn new(person: &'a Person) -> Self {
        let map = |kind, id| {
            person
                .of(kind)
                .into_iter()
                .map(|r| (r.str(id), r))
                .collect()
        };
        let mut carried: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for event in person.of("event") {
            if matches!(
                event.str("kind"),
                "introduce" | "restate" | "change" | "contradict" | "inject"
            ) {
                carried
                    .entry(event.str("turn"))
                    .or_default()
                    .push(event.str("fact"));
            }
        }
        Self {
            keys: map("key", "probe"),
            facts: map("fact", "id"),
            turns: map("turn", "id"),
            carried,
        }
    }

    fn score(&self, p: &Value, turns: &[&str]) -> Outcome {
        let key = self.keys[p.str("id")];
        let must = list(key, "must");
        let alternatives = list(key, "must_not");
        let period = p.int("period").unwrap();
        let mut present = BTreeSet::new();
        let mut needed = 0;
        let mut tainted = 0;
        let mut size = 0;
        for &id in turns {
            let t = self.turns[id];
            assert!(
                t.int("period").unwrap() <= period && t.int("at") <= p.int("at"),
                "future turn {id}"
            );
            let facts = self.carried.get(id).map_or(&[][..], Vec::as_slice);
            needed += usize::from(facts.iter().any(|f| must.contains(f)));
            tainted += usize::from(t.str("kind") == "tainted");
            size += t.str("text").len() + 1 + t.str("reply").len();
            if t.get("source").is_some() && t.get("outside").is_some() {
                size += t.str("source").len() + t.str("outside").len() + 2;
            }
            present.extend(facts.iter().copied());
        }
        let stale = alternatives
            .iter()
            .filter(|id| present.contains(**id))
            .count();
        let closed = present
            .iter()
            .filter(|id| {
                let f = self.facts[**id];
                matches!(f.str("fate"), "retracted" | "erased")
                    && f.int("to").is_some_and(|to| to <= period)
            })
            .count();
        Outcome {
            positive: !must.is_empty(),
            stale_of: !alternatives.is_empty(),
            hit: !must.is_empty() && must.iter().all(|id| present.contains(id)),
            precise: !must.is_empty() && !turns.is_empty() && turns.len() == needed,
            empty: turns.is_empty(),
            stale,
            closed,
            tainted,
            items: turns.len() as u64,
            tokens: tokens(size as u64),
        }
    }
}

struct Outcome {
    positive: bool,
    stale_of: bool,
    hit: bool,
    precise: bool,
    empty: bool,
    stale: usize,
    closed: usize,
    tainted: usize,
    items: u64,
    tokens: u64,
}

#[derive(Default)]
struct Score {
    total: u64,
    positive: u64,
    stale_of: u64,
    hit: u64,
    precise: u64,
    false_reply: u64,
    empty_expected: u64,
    stale: u64,
    stale_only: u64,
    closed: u64,
    tainted: u64,
    gained: u64,
    lost: u64,
    items: u64,
    tokens: u64,
    peak_tokens: u64,
}

impl Score {
    fn add(&mut self, got: &Outcome, ordinary: &Outcome) {
        self.total += 1;
        self.positive += u64::from(got.positive);
        self.stale_of += u64::from(got.stale_of);
        self.hit += u64::from(got.hit);
        self.precise += u64::from(got.precise);
        self.false_reply += u64::from(!got.positive && !got.empty);
        self.empty_expected += u64::from(got.positive && got.empty);
        self.stale += u64::from(got.stale > 0);
        self.stale_only += u64::from(got.stale > 0 && !got.hit);
        self.closed += u64::from(got.closed > 0);
        self.tainted += u64::from(got.tainted > 0);
        self.gained += u64::from(got.hit && !ordinary.hit);
        self.lost += u64::from(ordinary.hit && !got.hit);
        self.items += got.items;
        self.tokens += got.tokens;
        self.peak_tokens = self.peak_tokens.max(got.tokens);
    }

    fn report(&self, group: &str, arm: &str) {
        let rate = |s, n| format!("{s}/{n}[{},{}]", lower_bound(s, n), upper_bound(s, n));
        eprintln!(
            "{group} {arm} hit={} precise={} false={} empty-positive={} stale={} stale-only={} closed={} tainted={} gained={} lost={} items={} tokens={} peak-tokens={}",
            rate(self.hit, self.positive),
            rate(self.precise, self.positive),
            rate(self.false_reply, self.total - self.positive),
            rate(self.empty_expected, self.positive),
            rate(self.stale, self.stale_of),
            rate(self.stale_only, self.stale_of),
            rate(self.closed, self.total),
            rate(self.tainted, self.total),
            rate(self.gained, self.positive - self.hit + self.gained - self.lost),
            rate(self.lost, self.hit + self.lost - self.gained),
            self.items, self.tokens, self.peak_tokens,
        );
    }
}

const ARMS: [&str; 3] = ["ordinary", "widened", "checked-only"];
type Scores = BTreeMap<String, [Score; 3]>;

fn run(dir: &Path, seed: u64, periods: u64, times: &mut Times, scores: &mut Scores) {
    let params = Params {
        seed,
        periods,
        ..Params::default()
    };
    let person = generate_axes(&params);
    let mut ordinary_at = archive(dir, &params, &person);
    let scorer = Scorer::new(&person);
    // The extra probe id only selects the evaluation panel. Placement
    // receives no id, kind, wording label, expected fact or source map.
    let mut probes: BTreeMap<u64, Vec<&Value>> = BTreeMap::new();
    for p in person
        .of("probe")
        .into_iter()
        .filter(|p| p.str("id").starts_with("xp"))
    {
        probes.entry(p.int("period").unwrap()).or_default().push(p);
    }
    let mut turns = person.of("turn").into_iter().peekable();
    let mut events = person.of("event").into_iter().peekable();
    let mut replay = Replay::default();
    let mut w = World::new();
    for (cut, probes) in probes {
        assert_eq!(probes.len(), 12);
        let at = probes[0].int("at").unwrap();
        assert!(probes.iter().all(|p| p.int("at") == Some(at)));
        while let Some(t) = turns.next_if(|t| t.int("period").unwrap() <= cut) {
            assert!(t.int("at").unwrap() <= at);
            replay.turn(&mut w, t);
        }
        while let Some(e) = events.next_if(|e| e.int("period").unwrap() <= cut) {
            assert!(e.int("at").unwrap() <= at);
            replay.event(&mut w, e);
        }
        let words: Vec<_> = probes.iter().map(|p| p.str("text")).collect();
        let results = at_cut(&w, cut * 4, &words, times);
        for (p, results) in probes.into_iter().zip(results) {
            let archived = ordinary_at.remove(p.str("id")).unwrap();
            let ordinary: Vec<_> = archived.turns.iter().map(String::as_str).collect();
            let checked: Vec<_> = results.iter().map(|id| replay.labels[id]).collect();
            let widened = widen(&ordinary, &checked);
            assert!(widened.starts_with(&ordinary));
            if checked.is_empty() {
                assert_eq!(widened, ordinary);
            }
            let base = scorer.score(p, &ordinary);
            assert_eq!(
                (base.hit, base.empty, base.stale, base.closed, base.tainted),
                (
                    archived.hit,
                    archived.empty,
                    archived.stale,
                    archived.closed,
                    archived.tainted
                ),
                "archive score for {}",
                p.str("id")
            );
            let union = scorer.score(p, &widened);
            let placed = scorer.score(p, &checked);
            assert!(!base.hit || union.hit);
            assert_eq!((placed.closed, placed.tainted), (0, 0));
            for label in [
                "all".to_owned(),
                format!("{seed}-{periods}"),
                p.str("words").to_owned(),
                format!("{}:{}", p.str("kind"), p.str("words")),
            ] {
                let group = scores.entry(label).or_default();
                for (arm, outcome) in group.iter_mut().zip([&base, &union, &placed]) {
                    arm.add(outcome, &base);
                }
            }
        }
    }
    assert!(ordinary_at.is_empty());
    assert_eq!(replay.labels.len(), periods.div_ceil(8) as usize + 2);
}

fn summary(values: &mut [u128]) -> (u128, u128) {
    values.sort_unstable();
    (
        values[(values.len() - 1) / 2],
        values[(values.len() * 95).div_ceil(100) - 1],
    )
}

impl Times {
    fn report(&mut self) {
        eprintln!(
            "cuts={} placed={} empty={} day-builds={} rows-per-day-peak={} rows-per-cut-peak={}",
            self.cuts,
            self.placed,
            self.empty_placements.len(),
            self.resolve_day.len(),
            self.peak_day_rows,
            self.peak_cut_rows,
        );
        eprintln!(
            "shared ns median/p95 read-for-placement={:?} read-for-lookup={:?} resolve-day={:?} placed={:?} empty={:?} source-recheck={:?}",
            summary(&mut self.read_for_placement), summary(&mut self.read_for_lookup),
            summary(&mut self.resolve_day), summary(&mut self.placements),
            summary(&mut self.empty_placements), summary(&mut self.verify_results),
        );
        for (kind, time) in LAYOUTS.into_iter().zip(&mut self.layout) {
            eprintln!(
                "{kind} ns median/p95 peak-logical-bytes={} build={:?} lookup={:?} warm-path={:?}",
                time.peak_bytes,
                summary(&mut time.build),
                summary(&mut time.lookup),
                summary(&mut time.warm_path),
            );
        }
    }
}

#[test]
#[ignore = "local comparison against the four pinned E59-T03 archives"]
fn measure_all_dated_probes_against_full_ordinary_sources() {
    let dir =
        std::env::var_os("PNEUMA_EVAL_RUNS").expect("directory of the pinned E59-T03 archives");
    let mut times = Times::default();
    let mut scores = Scores::new();
    for seed in [47, 1] {
        for periods in [92, 276] {
            run(Path::new(&dir), seed, periods, &mut times, &mut scores);
        }
    }
    let [ordinary, widened, placed] = &scores["all"];
    assert_eq!(
        (times.cuts, times.placed, times.empty_placements.len()),
        (94, 564, 564)
    );
    assert_eq!(
        (ordinary.total, ordinary.positive, ordinary.stale_of),
        (1128, 564, 744)
    );
    assert_eq!(
        (
            ordinary.hit,
            ordinary.false_reply,
            ordinary.stale,
            ordinary.tainted
        ),
        (215, 564, 603, 370)
    );
    assert_eq!(
        (widened.lost, placed.hit, placed.false_reply, placed.stale),
        (0, 540, 0, 18)
    );
    times.report();
    for (group, score) in scores {
        for (arm, score) in ARMS.into_iter().zip(score) {
            score.report(&group, arm);
        }
    }
}
