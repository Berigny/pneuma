//! The figures: the fingerprint beside the similarity crate's test model at
//! finding near-copies and pastes, on the assistant eval's synthetic
//! records and on a seeded set of the spike's own.
//!
//! Every figure is a whole number and comes from fixed seeds and a fixed
//! key, so [`report`] gives the same text on every run; `figures.txt`
//! holds it and `tests/figures.rs` compares the two. Times are apart, in
//! [`timings`], since they differ from run to run.
//!
//! A query matches a held record under the fingerprint when at most a
//! given number of bits differ, and under the test model when their
//! hundredths are at least a given number. For each task and each such
//! setting the report gives the queries with a copy among their matches
//! (`found`), the matches that are no copy, added over the queries
//! (`false`), and the queries with at least one (`queries_with_false`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::time::Instant;

use pneuma_assistant_eval::{generate, Params, Rng, SYLLABLES};
use pneuma_recall::{terms, TermId};
use pneuma_similar::{hundredths, Entry, SimilarIndex, SimilarityModel, TestModel, BUCKETS};
use pneuma_vault::Key;

use crate::Fingerprint;

/// The report's first line.
pub const FORMAT: &str = "pneuma-term-fingerprint-figures/0";

/// The term key of every figure: 32 fixed bytes, no vault's key.
pub const KEY: [u8; 32] = *b"term-fingerprint spike, made up.";

/// The fingerprint's settings: a match differs in at most this many bits.
pub const BITS: [u32; 8] = [0, 2, 4, 6, 8, 10, 12, 16];

/// The test model's settings: a match has at least this many hundredths.
pub const HUNDREDTHS: [u8; 8] = [100, 98, 95, 90, 85, 80, 70, 60];

/// The seeded set's groups: terms in each record, and the percent of them
/// drawn from the common words.
pub const GROUPS: [(usize, usize); 7] = [
    (5, 20),
    (10, 20),
    (20, 20),
    (40, 20),
    (80, 20),
    (40, 0),
    (40, 50),
];

/// Base records in each group of the seeded set.
pub const BASES: usize = 200;

/// Triples sampled for the tree rule.
pub const TRIPLES: u64 = 100_000;

/// The seeded set's common words: the first of its vocabulary.
const COMMON: u64 = 40;

/// The seeded set's vocabulary: every three syllables in a row.
const VOCABULARY: u64 = 4096;

/// The eval's events that state a fact in their turn.
const STATING: [&str; 5] = ["introduce", "restate", "change", "contradict", "inject"];

/// Four made-up statements in English and the same in Spanish. A made-up
/// name is the same word in both.
const TRANSLATED: [(&str, &str); 4] = [
    (
        "I live in Zorvex Vale and work at the Quilplo Foundry.",
        "Vivo en Zorvex Vale y trabajo en la fundición Quilplo.",
    ),
    (
        "My sister is called Dravmyx and she keeps a parrot.",
        "El nombre de mi hermana es Dravmyx y tiene un loro.",
    ),
    (
        "No meetings before ten, except on Mondays.",
        "Sin reuniones antes de las diez, salvo los lunes.",
    ),
    (
        "Please send short replies, except for travel plans.",
        "Por favor envía respuestas cortas, salvo para planes de viaje.",
    ),
];

/// Four made-up statements in Japanese, no two about the same thing: where
/// I live, where I work, a sister's parrot, and meetings before Monday.
/// Each kanji and each hiragana is a term of its own, so they share the
/// characters every sentence is built with.
const UNSPACED: [&str; 4] = [
    "私は東京に住んでいます。",
    "私は大阪で働いています。",
    "妹はオウムを飼っています。",
    "月曜日の前に会議はありません。",
];

/// What both methods hold of one text.
#[derive(Clone, Debug)]
struct Mark {
    ids: BTreeSet<TermId>,
    fingerprint: Option<Fingerprint>,
    entry: Entry,
}

/// Marks texts under one key and one model, each term's id worked out
/// once.
struct Marker {
    key: Key,
    model: TestModel,
    ids: BTreeMap<String, TermId>,
}

impl Marker {
    fn new() -> Marker {
        Marker {
            // The key is 32 bytes, the length the vault's type takes.
            key: Key::new(&KEY).unwrap_or_else(|_| unreachable!("KEY is 32 bytes")),
            model: TestModel::new(),
            ids: BTreeMap::new(),
        }
    }

    fn mark(&mut self, text: &str) -> Mark {
        let mut ids = BTreeSet::new();
        for term in terms(text) {
            let key = &self.key;
            let id = *self
                .ids
                .entry(term)
                .or_insert_with_key(|t| TermId::of(key, t));
            ids.insert(id);
        }
        let entry = self
            .model
            .vector(text)
            .ok()
            .or_else(|| Entry::new(vec![0; BUCKETS]))
            .unwrap_or_else(|| unreachable!("an entry of no words is within every limit"));
        Mark {
            fingerprint: Fingerprint::of_ids(&ids),
            ids,
            entry,
        }
    }
}

/// The bits by which two marks' fingerprints differ, or none when either
/// has no words: such a record matches nothing.
fn bits(a: &Mark, b: &Mark) -> Option<u32> {
    Some(a.fingerprint?.differing_bits(b.fingerprint?))
}

fn hundredths_of(a: &Mark, b: &Mark) -> u8 {
    hundredths(&a.entry, &b.entry).get()
}

/// One query: its mark, the held records that are copies of it, and those
/// that count neither as a copy nor as a false match.
struct Query {
    mark: Mark,
    truth: BTreeSet<usize>,
    ignored: BTreeSet<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Tally {
    found: u64,
    false_matches: u64,
    with_false: u64,
}

/// Each query against every held record, at every setting of both
/// methods.
fn tally(held: &[Mark], queries: &[Query]) -> ([Tally; 8], [Tally; 8]) {
    let mut by_bits = [Tally::default(); 8];
    let mut by_hundredths = [Tally::default(); 8];
    for q in queries {
        let mut found = [[false; 8]; 2];
        let mut false_matches = [[0u64; 8]; 2];
        for (i, h) in held.iter().enumerate() {
            if q.ignored.contains(&i) {
                continue;
            }
            let copy = q.truth.contains(&i);
            let differ = bits(&q.mark, h);
            let alike = hundredths_of(&q.mark, h);
            for s in 0..8 {
                let matched = [differ.is_some_and(|d| d <= BITS[s]), alike >= HUNDREDTHS[s]];
                for (method, is) in matched.into_iter().enumerate() {
                    if is && copy {
                        found[method][s] = true;
                    } else if is {
                        false_matches[method][s] += 1;
                    }
                }
            }
        }
        for (method, tallies) in [&mut by_bits, &mut by_hundredths].into_iter().enumerate() {
            for (s, t) in tallies.iter_mut().enumerate() {
                t.found += u64::from(found[method][s]);
                t.false_matches += false_matches[method][s];
                t.with_false += u64::from(false_matches[method][s] > 0);
            }
        }
    }
    (by_bits, by_hundredths)
}

/// A task's lines: each setting of each method, then the loosest setting
/// of each with no false match.
fn task(out: &mut String, name: &str, held: &[Mark], queries: &[Query]) {
    let n = queries.len();
    let (by_bits, by_hundredths) = tally(held, queries);
    for (s, t) in by_bits.iter().enumerate() {
        let _ = writeln!(
            out,
            "{name} fingerprint bits<={} found={}/{n} false={} queries_with_false={}",
            BITS[s], t.found, t.false_matches, t.with_false
        );
    }
    for (s, t) in by_hundredths.iter().enumerate() {
        let _ = writeln!(
            out,
            "{name} test-model hundredths>={} found={}/{n} false={} queries_with_false={}",
            HUNDREDTHS[s], t.found, t.false_matches, t.with_false
        );
    }
    let clear = |tallies: &[Tally; 8]| (0..8).rev().find(|s| tallies[*s].false_matches == 0);
    match clear(&by_bits) {
        Some(s) => {
            let _ = writeln!(
                out,
                "{name} fingerprint loosest-with-no-false bits<={} found={}/{n}",
                BITS[s], by_bits[s].found
            );
        }
        None => {
            let _ = writeln!(out, "{name} fingerprint loosest-with-no-false none");
        }
    }
    match clear(&by_hundredths) {
        Some(s) => {
            let _ = writeln!(
                out,
                "{name} test-model loosest-with-no-false hundredths>={} found={}/{n}",
                HUNDREDTHS[s], by_hundredths[s].found
            );
        }
        None => {
            let _ = writeln!(out, "{name} test-model loosest-with-no-false none");
        }
    }
}

// --- The assistant eval's records ------------------------------------------

/// One turn of the eval's person: the person's words, the reply, the whole
/// turn as the eval's harness gives it to its baselines, and the facts its
/// events state.
#[derive(Clone, Debug)]
pub struct Turn {
    /// The turn's id.
    pub id: String,
    /// The person's words.
    pub words: String,
    /// The scripted reply.
    pub reply: String,
    /// The person's words, the outside page a tainted turn read, and the
    /// reply, each on a line of its own.
    pub whole: String,
    /// The ids of the facts the turn states.
    pub facts: BTreeSet<String>,
}

/// The turns of the eval's person for these parameters, in order.
pub fn eval_turns(params: &Params) -> Vec<Turn> {
    let person = generate(params);
    let mut turns: Vec<Turn> = Vec::new();
    for r in &person.records {
        match r.str("t") {
            "turn" => {
                let (words, reply) = (r.str("text"), r.str("reply"));
                let mut whole = format!("{words}\n");
                if r.get("source").is_some() && r.get("outside").is_some() {
                    let _ = writeln!(whole, "{}\n{}", r.str("source"), r.str("outside"));
                }
                whole.push_str(reply);
                turns.push(Turn {
                    id: r.str("id").to_owned(),
                    words: words.to_owned(),
                    reply: reply.to_owned(),
                    whole,
                    facts: BTreeSet::new(),
                });
            }
            "event" if STATING.contains(&r.str("kind")) => {
                // An event follows its turn.
                if let Some(turn) = turns.last_mut().filter(|t| t.id == r.str("turn")) {
                    turn.facts.insert(r.str("fact").to_owned());
                }
            }
            _ => {}
        }
    }
    turns
}

/// `text` with its `k`th word, counted as the term normaliser counts
/// them, replaced by `with`.
fn replace_word(text: &str, k: usize, with: &str) -> String {
    match pneuma_match::words(text).nth(k) {
        Some(w) => format!("{}{with}{}", &text[..w.start], &text[w.end..]),
        None => text.to_owned(),
    }
}

fn median(sorted: &[usize]) -> usize {
    sorted.get(sorted.len() / 2).copied().unwrap_or(0)
}

/// The held records equal to `turns[q]` in the part `part` reads.
fn same(turns: &[Turn], q: usize, part: fn(&Turn) -> &str) -> BTreeSet<usize> {
    (0..turns.len())
        .filter(|j| part(&turns[*j]) == part(&turns[q]))
        .collect()
}

fn eval(out: &mut String, marker: &mut Marker) -> Vec<Mark> {
    let params = Params::default();
    let turns = eval_turns(&params);
    let held: Vec<Mark> = turns.iter().map(|t| marker.mark(&t.whole)).collect();
    let mut sizes: Vec<usize> = held.iter().map(|m| m.ids.len()).collect();
    sizes.sort_unstable();
    let _ = writeln!(
        out,
        "eval seed={} periods={} turns={} records={} terms min={} median={} max={}",
        params.seed,
        params.periods,
        params.turns,
        held.len(),
        sizes.first().copied().unwrap_or(0),
        median(&sizes),
        sizes.last().copied().unwrap_or(0)
    );

    // How many of the records are different at all, by each reading: two
    // records of the same words in another order share their set of term
    // ids, and two sets of ids can share a fingerprint.
    let texts: BTreeSet<&str> = turns.iter().map(|t| t.whole.as_str()).collect();
    let sets: BTreeSet<&BTreeSet<TermId>> = held.iter().map(|m| &m.ids).collect();
    let fingerprints: BTreeSet<Fingerprint> = held.iter().filter_map(|m| m.fingerprint).collect();
    let _ = writeln!(
        out,
        "eval different texts={} term-id-sets={} fingerprints={}",
        texts.len(),
        sets.len(),
        fingerprints.len()
    );

    // The same fact stated again: the eval's own near-copies.
    let (mut all, mut same_words, mut other_words) = (Vec::new(), Vec::new(), Vec::new());
    for (q, turn) in turns.iter().enumerate() {
        let again: BTreeSet<usize> = (0..turns.len())
            .filter(|j| *j != q && !turns[*j].facts.is_disjoint(&turn.facts))
            .collect();
        if again.is_empty() {
            continue;
        }
        let (alike, unlike): (BTreeSet<usize>, BTreeSet<usize>) =
            again.iter().partition(|j| turns[**j].words == turn.words);
        let own = BTreeSet::from([q]);
        all.push(Query {
            mark: held[q].clone(),
            truth: again.clone(),
            ignored: own.clone(),
        });
        if !alike.is_empty() {
            same_words.push(Query {
                mark: held[q].clone(),
                truth: alike.clone(),
                ignored: unlike.union(&own).copied().collect(),
            });
        }
        if !unlike.is_empty() {
            other_words.push(Query {
                mark: held[q].clone(),
                truth: unlike,
                ignored: alike.union(&own).copied().collect(),
            });
        }
    }
    task(out, "eval-restated", &held, &all);
    task(out, "eval-restated-same-words", &held, &same_words);
    task(out, "eval-restated-other-words", &held, &other_words);

    // Pastes and edited copies, each made from a turn by a fixed rule.
    let whole: fn(&Turn) -> &str = |t| &t.whole;
    let mut pastes: [(&str, Vec<Query>); 5] = [
        ("eval-paste-whole", Vec::new()),
        ("eval-paste-reply", Vec::new()),
        ("eval-paste-words", Vec::new()),
        ("eval-word-changed", Vec::new()),
        ("eval-word-dropped", Vec::new()),
    ];
    for (q, turn) in turns.iter().enumerate() {
        let k = (q * 7 + 3) % terms(&turn.whole).len().max(1);
        let made: [(String, BTreeSet<usize>); 5] = [
            (turn.whole.clone(), same(&turns, q, whole)),
            (turn.reply.clone(), same(&turns, q, |t| &t.reply)),
            (turn.words.clone(), same(&turns, q, |t| &t.words)),
            (
                replace_word(&turn.whole, k, &format!("qzx{q}")),
                same(&turns, q, whole),
            ),
            (replace_word(&turn.whole, k, ""), same(&turns, q, whole)),
        ];
        for ((_, queries), (text, truth)) in pastes.iter_mut().zip(made) {
            queries.push(Query {
                mark: marker.mark(&text),
                truth,
                ignored: BTreeSet::new(),
            });
        }
    }
    for (name, queries) in &pastes {
        task(out, name, &held, queries);
    }

    // Sizes: eight bytes a record, beside the test model's index file.
    let mut items = turns.iter().map(|t| (t.id.clone(), t.whole.clone()));
    let index = SimilarIndex::build(&marker.model, &mut items)
        .map_or(0, |(index, _)| index.to_bytes().len());
    let _ = writeln!(
        out,
        "size eval records={} fingerprint_bytes={} test_model_index_bytes={}",
        held.len(),
        held.len() * 8,
        index
    );
    let _ = writeln!(out, "size records=50000 fingerprint_bytes={}", 50_000 * 8);
    held
}

// --- The spike's own seeded set ----------------------------------------------

/// The `i`th word of the seeded set's vocabulary: three of the eval's
/// syllables.
fn word(i: u64) -> String {
    let s = |n: u64| SYLLABLES[(n % 16) as usize];
    format!("{}{}{}", s(i), s(i / 16), s(i / 256))
}

/// `count` different numbers from `from` up to but not including `to`.
fn draw(rng: &mut Rng, count: usize, from: u64, to: u64) -> Vec<u64> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    while out.len() < count {
        let n = from + rng.below(to - from);
        if seen.insert(n) {
            out.push(n);
        }
    }
    out
}

/// A base record of the seeded set: `len` different words, `common` percent
/// of them from the common words.
fn base(rng: &mut Rng, len: usize, common: usize) -> Vec<String> {
    let shared = len * common / 100;
    let mut words: Vec<String> = draw(rng, shared, 0, COMMON)
        .into_iter()
        .chain(draw(rng, len - shared, COMMON, VOCABULARY))
        .map(word)
        .collect();
    // Common words anywhere in the record, not all at its start.
    for i in (1..words.len()).rev() {
        words.swap(i, rng.below(i as u64 + 1) as usize);
    }
    words
}

/// A copy of `words` with `change` of them, at drawn places, replaced by
/// words no record holds.
fn changed(rng: &mut Rng, words: &[String], change: usize, fresh: &mut u64) -> String {
    let mut copy = words.to_vec();
    for at in draw(rng, change, 0, words.len() as u64) {
        *fresh += 1;
        copy[at as usize] = format!("new{fresh}");
    }
    copy.join(" ")
}

/// The base records of one group, as texts.
fn bases(rng: &mut Rng, len: usize, common: usize, count: usize) -> Vec<Vec<String>> {
    (0..count).map(|_| base(rng, len, common)).collect()
}

fn seeded_set(out: &mut String, marker: &mut Marker) -> Vec<Mark> {
    let mut rng = Rng::new(57);
    let mut fresh = 0u64;
    let mut kept = Vec::new();
    for (len, common) in GROUPS {
        let name = format!("set-n{len}-c{common}");
        let records = bases(&mut rng, len, common, BASES);
        let held: Vec<Mark> = records.iter().map(|w| marker.mark(&w.join(" "))).collect();
        let tenth = (len / 10).max(1);
        let half = len - len / 2;
        let mut near = Vec::new();
        let mut partial = Vec::new();
        for (i, words) in records.iter().enumerate() {
            for (queries, change) in [(&mut near, tenth), (&mut partial, half)] {
                queries.push(Query {
                    mark: marker.mark(&changed(&mut rng, words, change, &mut fresh)),
                    truth: BTreeSet::from([i]),
                    ignored: BTreeSet::new(),
                });
            }
        }
        task(out, &format!("{name}-changed-{tenth}"), &held, &near);
        task(out, &format!("{name}-changed-{half}"), &held, &partial);

        // Unrelated records: every pair of bases.
        let (mut differ, mut alike) = (Vec::new(), Vec::new());
        for (i, a) in held.iter().enumerate() {
            for b in &held[i + 1..] {
                differ.push(bits(a, b).unwrap_or(0) as usize);
                alike.push(usize::from(hundredths_of(a, b)));
            }
        }
        differ.sort_unstable();
        alike.sort_unstable();
        let _ = writeln!(
            out,
            "{name} unrelated pairs={} bits min={} twentieth={} median={} hundredths median={} nineteen-twentieths={} max={}",
            differ.len(),
            differ.first().copied().unwrap_or(0),
            differ.get(differ.len() / 20).copied().unwrap_or(0),
            median(&differ),
            median(&alike),
            alike.get(alike.len() * 19 / 20).copied().unwrap_or(0),
            alike.last().copied().unwrap_or(0)
        );
        if (len, common) == (40, 20) {
            kept = held;
        }
    }
    kept
}

// --- The tree rule ----------------------------------------------------------------

/// Of `TRIPLES` drawn triples of different records, those that break the
/// tree rule, counted two ways. A tree's distances make every triangle
/// have its two largest sides equal, so no side is above both others.
///
/// - `as_drawn`: the difference between the first and the third record is
///   above both of the others, the one side a check of the triple as
///   drawn reads.
/// - `in_some_order`: the largest of the three differences is above both
///   others, whichever side it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Broken {
    /// Triples whose first and third records break the rule.
    pub as_drawn: u64,
    /// Triples that break the rule on any side.
    pub in_some_order: u64,
}

/// The tree rule over `TRIPLES` triples drawn from `fingerprints` by the
/// stream of `seed`.
pub fn broken_triples(fingerprints: &[Fingerprint], seed: u64) -> Broken {
    let mut rng = Rng::new(seed);
    let n = fingerprints.len() as u64;
    let mut broken = Broken::default();
    if n < 3 {
        return broken;
    }
    for _ in 0..TRIPLES {
        let picked = draw(&mut rng, 3, 0, n);
        let [a, b, c] = [0, 1, 2].map(|i| fingerprints[picked[i] as usize]);
        let (ab, bc, ac) = (
            a.differing_bits(b),
            b.differing_bits(c),
            a.differing_bits(c),
        );
        broken.as_drawn += u64::from(ac > ab.max(bc));
        let mut sides = [ab, bc, ac];
        sides.sort_unstable();
        broken.in_some_order += u64::from(sides[2] > sides[1]);
    }
    broken
}

/// The fingerprints of the eval's records for these parameters, in turn
/// order, under the figures' key.
pub fn eval_fingerprints(params: &Params) -> Vec<Fingerprint> {
    let mut marker = Marker::new();
    eval_turns(params)
        .iter()
        .filter_map(|t| marker.mark(&t.whole).fingerprint)
        .collect()
}

fn tree_rule(out: &mut String, name: &str, held: &[Mark], seed: u64) {
    let fingerprints: Vec<Fingerprint> = held.iter().filter_map(|m| m.fingerprint).collect();
    let broken = broken_triples(&fingerprints, seed);
    let _ = writeln!(
        out,
        "tree-rule {name} records={} triples={TRIPLES} broken_as_drawn={} broken_in_some_order={}",
        fingerprints.len(),
        broken.as_drawn,
        broken.in_some_order
    );
}

// --- Another language -------------------------------------------------------------

fn pair(out: &mut String, name: &str, marker: &mut Marker, a: &str, b: &str) {
    let (a, b) = (marker.mark(a), marker.mark(b));
    let _ = writeln!(
        out,
        "language {name} terms={}/{} shared={} bits={} hundredths={}",
        a.ids.len(),
        b.ids.len(),
        a.ids.intersection(&b.ids).count(),
        bits(&a, &b).unwrap_or(0),
        hundredths_of(&a, &b)
    );
}

fn language(out: &mut String, marker: &mut Marker) {
    for (i, (english, spanish)) in TRANSLATED.iter().enumerate() {
        pair(
            out,
            &format!("translated-{}", i + 1),
            marker,
            english,
            spanish,
        );
    }
    let english: Vec<&str> = TRANSLATED.iter().map(|(english, _)| *english).collect();
    for (set, sentences) in [("english", english.as_slice()), ("unspaced", &UNSPACED)] {
        for (i, a) in sentences.iter().enumerate() {
            for (j, b) in sentences.iter().enumerate().skip(i + 1) {
                let name = format!("unrelated-{set}-{}-{}", i + 1, j + 1);
                pair(out, &name, marker, a, b);
            }
        }
    }
}

/// Every figure, as lines of text: the same on every run.
pub fn report() -> String {
    let mut out = format!("{FORMAT}\n");
    let mut marker = Marker::new();
    let held = eval(&mut out, &mut marker);
    let set = seeded_set(&mut out, &mut marker);
    tree_rule(&mut out, "eval", &held, 1);
    tree_rule(&mut out, "set-n40-c20", &set, 2);
    language(&mut out, &mut marker);
    out
}

// --- Times, by hand ---------------------------------------------------------------

/// Times on this machine, as lines of text: 50,000 seeded records of 40
/// terms marked by each method (for the fingerprint, also the vote alone
/// from ids already worked out), then 100 queries each compared with every
/// record. They differ from run to run and are in no test.
pub fn timings() -> String {
    const RECORDS: usize = 50_000;
    const QUERIES: usize = 100;
    let mut rng = Rng::new(58);
    let texts: Vec<String> = bases(&mut rng, 40, 20, RECORDS)
        .iter()
        .map(|w| w.join(" "))
        .collect();
    let key = Key::new(&KEY).unwrap_or_else(|_| unreachable!("KEY is 32 bytes"));
    let model = TestModel::new();

    let start = Instant::now();
    let fingerprints: Vec<Fingerprint> = texts
        .iter()
        .filter_map(|t| Fingerprint::of_text(&key, t))
        .collect();
    let fingerprint_build = start.elapsed();

    // The vote alone, from term ids already worked out, as an index that
    // holds them would have them.
    let ids: Vec<BTreeSet<TermId>> = texts.iter().map(|t| crate::term_ids(&key, t)).collect();
    let start = Instant::now();
    let voted = ids.iter().filter_map(Fingerprint::of_ids).count();
    let vote = start.elapsed();

    let start = Instant::now();
    let entries: Vec<Entry> = texts.iter().filter_map(|t| model.vector(t).ok()).collect();
    let model_build = start.elapsed();

    let start = Instant::now();
    let mut near = 0u64;
    for q in &fingerprints[..QUERIES] {
        near += fingerprints
            .iter()
            .filter(|f| q.differing_bits(**f) <= 8)
            .count() as u64;
    }
    let fingerprint_query = start.elapsed();

    let start = Instant::now();
    let mut alike = 0u64;
    for q in &entries[..QUERIES] {
        alike += entries
            .iter()
            .filter(|e| hundredths(q, e).get() >= 90)
            .count() as u64;
    }
    let model_query = start.elapsed();

    let per = |total: std::time::Duration| total.as_nanos() / QUERIES as u128;
    format!(
        "times records={RECORDS} terms=40 queries={QUERIES}\n\
         fingerprint build_ms={} vote_alone_ms={} voted={voted} query_ns_each={} matched={near}\n\
         test-model build_ms={} query_ns_each={} matched={alike}\n",
        fingerprint_build.as_millis(),
        vote.as_millis(),
        per(fingerprint_query),
        model_build.as_millis(),
        per(model_query),
    )
}
