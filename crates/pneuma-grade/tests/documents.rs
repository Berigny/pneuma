//! The numbers the documents write for this crate, each read from the
//! document's text and compared with what the crate gives
//! (`docs/contracts/grades.md`, section 2.3, "The written numbers").
//!
//! The checks hold no second copy of a number. A number is read from a
//! table's cell, or from a sentence where its template has `{}`; a table or
//! sentence that is missing, or no longer reads as its template, is a
//! problem that names the document and what was expected there. A window, a
//! period or a number of days is compared with what the crate gives under
//! the shipped decay set's windows (`rules/decay.toml`) and the profile's
//! period. The second test plants one mistake at a time in a copy of a
//! document's text and requires the report that names it; its list, at the
//! end, quotes the documents as it must.
//!
//! - `docs/design.md`, section 5: the levels table (bands, exact values,
//!   display values); the full-score sentence; the grades table (lowest
//!   level, grade, recall tier and "Over time"); the "Level 3 needs" column
//!   of the factor table; the example, from each moment's counts to its
//!   display values, grade and score, with its "within four days" and the
//!   first turn's two scores; and, in
//!   "Change over time", the period, the ages at which Thin rolls off and
//!   Disputed expires, the fade tick's multiple and the ticks that fade, the
//!   demotion order, the record that turns thin, the record a contradiction
//!   marks, and what one copy beside one constraint item gives.
//! - `docs/contracts/grades.md`: section 1.3's bands; section 2.1's rules;
//!   section 2.2, the score beside the stored product, recomputed over
//!   every triple; T1's count, T3, T7 and T8 in section 2.3 and T4 in 3.2;
//!   section 3.1's grades, tally, order, steps and tiers; and the rows T1,
//!   T3, T6, T7 and T8 of the first case table.
//! - `docs/foundation.md`: every row of the `pneuma-grade` table of section
//!   3.3; and, in section 5.3, the rows T1, T3, T6, T7 and T8 of the case
//!   table and the reading checks' mark and intact counts.
//! - `development/INITIATION.md`: the bands a ticket's grade is counted by.
//!
//! Not read here: the contract's "Claims" table, which the generator's
//! contract check recomputes (`tools/make_grades_vectors.py`); a reference
//! to a section, a reading, a case, a document, a file or its lines; and
//! every other table, row and sentence of the four documents.

// Reads the documents from disk, which the library never does.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do: clippy's
// allow-unwrap-in-tests covers only #[test] functions and #[cfg(test)] code.
#![allow(clippy::unwrap_used)]

mod common;

use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::fmt;
use std::ops::Range;
use std::sync::OnceLock;

use common::{cells, root, rule_set};
use pneuma_grade::{
    constraint_and_adaptation, counted_grade, display, final_grade, intact_count, levels, product,
    recall_state, ticks, tier, Counts, Grade, History, IntactChecks, Level, Levels, RecallState,
    Standing, Windows,
};
use pneuma_profile::{DAY_SECS, PERIOD_SECS};
use pneuma_rules::Param;

const DESIGN: &str = "docs/design.md";
const CONTRACT: &str = "docs/contracts/grades.md";
const FOUNDATION: &str = "docs/foundation.md";
const INITIATION: &str = "development/INITIATION.md";

/// The three graded factors, in the order a triple lists them.
const FACTORS: [&str; 3] = ["intact", "linked", "constraint-and-adaptation"];

/// The four grades a count gives, lowest first, as the documents write them.
const COUNTED: [&str; 4] = ["Collapsed", "Thin", "Established", "Durable"];

/// `Level::from_count` is asked for each count up to this, to find the
/// counts of each level.
const PROBE: u64 = 64;

/// A record's recall state and fade ticks are asked for at each age up to
/// this, to find the ages at which it leaves recall and gains a tick.
const AGES: u64 = 512;

/// The numbers the documents write as words, each at its own place.
const WORDS: [&str; 10] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
];

/// The same for a place in an order: `seventh`.
const NTH: [&str; 10] = [
    "zeroth", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth",
];

/// Something read from a document, or the problem with reading it.
type Read<T> = Result<T, String>;

/// The four documents' texts.
#[derive(Clone)]
struct Documents {
    design: String,
    contract: String,
    foundation: String,
    initiation: String,
}

impl Documents {
    /// The documents as the repository holds them.
    fn read() -> Documents {
        let text = |path: &str| {
            std::fs::read_to_string(root().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
        };
        Documents {
            design: text(DESIGN),
            contract: text(CONTRACT),
            foundation: text(FOUNDATION),
            initiation: text(INITIATION),
        }
    }

    /// One document's text, by its path.
    fn text_mut(&mut self, path: &str) -> &mut String {
        match path {
            DESIGN => &mut self.design,
            CONTRACT => &mut self.contract,
            FOUNDATION => &mut self.foundation,
            INITIATION => &mut self.initiation,
            _ => panic!("no document {path}"),
        }
    }
}

// ---------------------------------------------------------------------------
// What the crate gives

/// Every triple of levels, intact first.
fn triples() -> Vec<Levels> {
    let mut out = Vec::new();
    for intact in Level::ALL {
        for linked in Level::ALL {
            for constraint_and_adaptation in Level::ALL {
                out.push(Levels {
                    intact,
                    linked,
                    constraint_and_adaptation,
                });
            }
        }
    }
    out
}

/// A triple with one level in all three places.
fn same(l: Level) -> Levels {
    Levels {
        intact: l,
        linked: l,
        constraint_and_adaptation: l,
    }
}

/// The highest level.
fn top() -> Level {
    Level::ALL[Level::ALL.len() - 1]
}

/// A triple as the documents write one: `(3, 2, 3)`.
fn show(l: &Levels) -> String {
    let [a, b, c] = l.triple().map(Level::value);
    format!("({a}, {b}, {c})")
}

/// A length as a number a document can state.
fn n(len: usize) -> u64 {
    len as u64
}

/// A band of counts: `0`, `3-5` or `6 or more`.
fn band(lo: u64, hi: Option<u64>) -> String {
    match hi {
        None => format!("{lo} or more"),
        Some(hi) if hi == lo => format!("{lo}"),
        Some(hi) => format!("{lo}-{hi}"),
    }
}

/// The counts the crate gives a level, as [`band`] writes them.
fn code_band(l: Level) -> String {
    let held: Vec<u64> = (0..=PROBE).filter(|v| Level::from_count(*v) == l).collect();
    let (Some(&lo), Some(&hi)) = (held.first(), held.last()) else {
        return "no count".to_string();
    };
    if n(held.len()) != hi - lo + 1 {
        // Not one run of counts.
        return format!("{held:?}");
    }
    if hi == PROBE && Level::from_count(u64::MAX) == l {
        band(lo, None)
    } else {
        band(lo, Some(hi))
    }
}

/// A fraction in lowest terms, as the crate writes a product: `n/d`.
fn lowest_terms(numerator: u64, denominator: u64) -> String {
    let (mut a, mut b) = (numerator, denominator);
    while b != 0 {
        (a, b) = (b, a % b);
    }
    let g = a.max(1);
    format!("{}/{}", numerator / g, denominator / g)
}

/// A level's exact value: the product with the other two levels at the top,
/// whose value is 1.
fn exact(l: Level) -> String {
    product(&Levels {
        intact: l,
        linked: top(),
        constraint_and_adaptation: top(),
    })
    .to_string()
}

/// A triple's three display values.
fn shown(l: &Levels) -> Vec<u64> {
    display::values(l).map(u64::from).to_vec()
}

/// One factor's display value at each level, lowest first.
fn by_level(factor: usize) -> Vec<u64> {
    Level::ALL
        .iter()
        .map(|l| shown(&same(*l))[factor])
        .collect()
}

/// The distinct products over every triple.
fn products() -> BTreeSet<String> {
    triples().iter().map(|t| product(t).to_string()).collect()
}

/// The distinct scores over every triple, lowest first.
fn scores() -> Vec<u64> {
    let all: BTreeSet<u64> = triples()
        .iter()
        .map(|t| u64::from(display::score(t)))
        .collect();
    all.into_iter().collect()
}

/// The triples whose score is the full score.
fn full_at() -> Vec<String> {
    triples()
        .iter()
        .filter(|t| display::score(t) == display::FULL_SCORE)
        .map(show)
        .collect()
}

/// A final grade's name, or the refusal's code.
fn final_name(l: &Levels, standing: &Standing) -> String {
    match final_grade(counted_grade(l), standing) {
        Ok(g) => g.grade.name().to_string(),
        Err(e) => e.code().to_string(),
    }
}

/// The largest denominator of a stored product. Every product is a whole
/// number of parts of this size.
fn parts() -> u64 {
    triples()
        .iter()
        .map(|t| u64::from(product(t).denominator()))
        .max()
        .unwrap_or(1)
}

/// A number of [`parts`] as a document would write it: whole, or a fraction.
fn in_parts(v: u64) -> String {
    match lowest_terms(v, parts()).split_once('/') {
        Some((whole, "1")) => whole.to_string(),
        _ => lowest_terms(v, parts()),
    }
}

/// Numbers multiplied, a number too large to hold staying the largest.
fn times(values: &[u64]) -> u64 {
    values.iter().fold(1, |a, b| a.saturating_mul(*b))
}

/// The shipped decay set's four windows (`rules/decay.toml`), read once.
fn shipped_windows() -> Windows {
    static SHIPPED: OnceLock<Windows> = OnceLock::new();
    *SHIPPED.get_or_init(|| {
        let set = rule_set("decay");
        let get = |name: &str| match set.params().get(name) {
            Some(Param::Integer(v)) => u32::try_from(*v).unwrap(),
            other => panic!("rules/decay.toml, {name}: {other:?}"),
        };
        Windows {
            thin_rolloff: get("thin_rolloff"),
            disputed_expiry: get("disputed_expiry"),
            fade_every: get("fade_every"),
            fade_out: get("fade_out"),
        }
    })
}

/// The profile's period, in seconds.
fn period_secs() -> u64 {
    u64::try_from(PERIOD_SECS).unwrap()
}

/// A number of periods as days, as a document would write it: whole, or a
/// fraction.
fn days(periods: u64) -> String {
    let (secs, day) = (
        times(&[periods, period_secs()]),
        u64::try_from(DAY_SECS).unwrap(),
    );
    match lowest_terms(secs, day).split_once('/') {
        Some((whole, "1")) => whole.to_string(),
        _ => lowest_terms(secs, day),
    }
}

/// The fade ticks, at an age, of a record that has had one grade since its
/// write, under the shipped windows.
fn ticks_at(g: Grade, age: u64) -> u64 {
    let held = History::new(0, vec![(0, g)]).unwrap();
    ticks(&held, i64::try_from(age).unwrap(), &shipped_windows()).unwrap()
}

/// Whether such a record is in recall at an age.
fn in_recall(g: Grade, age: u64) -> bool {
    let age_now = i64::try_from(age).unwrap();
    recall_state(g, age_now, ticks_at(g, age), &shipped_windows()).unwrap() == RecallState::In
}

/// The first age at which such a record is out of recall, if it is by
/// [`AGES`].
fn out_at(g: Grade) -> Option<u64> {
    (0..=AGES).find(|age| !in_recall(g, *age))
}

/// Whether such a record is in recall at any age up to [`AGES`].
fn ever_in(g: Grade) -> bool {
    (0..=AGES).any(|age| in_recall(g, age))
}

/// The first ages, up to [`AGES`], at which a record Established from its
/// write gains a fade tick.
fn tick_ages(most: usize) -> Vec<u64> {
    (1..=AGES)
        .filter(|age| ticks_at(Grade::Established, *age) > ticks_at(Grade::Established, age - 1))
        .take(most)
        .collect()
}

/// An age, or a count of periods, as a document would write it, or `never`.
fn or_never(v: Option<u64>) -> String {
    v.map_or("never".to_string(), |v| v.to_string())
}

/// The periods before an age.
fn before(age: Option<u64>) -> Option<u64> {
    age.and_then(|a| a.checked_sub(1))
}

/// The grades from the highest, each one step down from the one before,
/// until a step changes nothing.
fn steps_down() -> Vec<Grade> {
    let mut out = vec![Grade::ALL[Grade::ALL.len() - 1]];
    while let Some(&last) = out.last() {
        if last.step_down() == last || out.len() > Grade::ALL.len() {
            break;
        }
        out.push(last.step_down());
    }
    out
}

/// The lowest level at which every factor gives a grade, if any does.
fn level_of(g: Grade) -> Option<Level> {
    Level::ALL
        .into_iter()
        .find(|l| counted_grade(&same(*l)) >= g)
}

/// The least count of a level or above.
fn least_count(l: Level) -> Option<u64> {
    (0..=PROBE).find(|v| Level::from_count(*v) >= l)
}

/// The constraint-and-adaptation count of the two halves.
fn both(constraint: u64, adaptation: u64) -> u64 {
    constraint_and_adaptation(&Counts {
        constraint: u32::try_from(constraint).unwrap(),
        adaptation: u32::try_from(adaptation).unwrap(),
        ..Counts::default()
    })
}

/// The intact count over every outcome of the four checks and the two
/// labels (reading 8).
fn intact_counts() -> BTreeSet<u64> {
    let mut out = BTreeSet::new();
    for bits in 0..64u8 {
        let on = |i: u8| bits >> i & 1 == 1;
        out.insert(u64::from(intact_count(&IntactChecks {
            object: on(0),
            hash: on(1),
            decrypts: on(2),
            schema: on(3),
            provenance: on(4),
            capture_path: on(5),
        })));
    }
    out
}

// ---------------------------------------------------------------------------
// Reading a document

/// A place in a document, as a problem names it.
#[derive(Clone)]
struct Spot {
    doc: &'static str,
    place: String,
}

impl fmt::Display for Spot {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}, {}", self.doc, self.place)
    }
}

impl Spot {
    fn new(doc: &'static str, place: &str) -> Spot {
        Spot {
            doc,
            place: place.to_string(),
        }
    }

    /// A place within this one.
    fn at(&self, more: impl fmt::Display) -> Spot {
        Spot {
            doc: self.doc,
            place: format!("{}, {more}", self.place),
        }
    }

    /// The problem of something this place should hold and does not.
    fn expected(&self, what: impl fmt::Display) -> String {
        format!("{self}: expected {what}")
    }

    /// Reports a written value that is not the code's.
    fn compare<T: fmt::Debug + PartialEq>(&self, out: &mut Vec<String>, written: &T, code: &T) {
        if written != code {
            out.push(format!(
                "{self}: the document says {written:?}; the code gives {code:?}"
            ));
        }
    }

    /// A number written in digits.
    fn number(&self, text: &str) -> Read<u64> {
        let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
        text.parse()
            .ok()
            .filter(|_| digits)
            .ok_or_else(|| self.expected(format_args!("a number, not `{text}`")))
    }

    /// A number written with a comma between its thousands, or without:
    /// `345,600`.
    fn grouped(&self, text: &str) -> Read<u64> {
        let mut groups = text.split(',');
        let first = groups.next().unwrap_or("");
        let rest: Vec<&str> = groups.collect();
        let whole = (rest.is_empty() || (1..=3).contains(&first.len()) && !first.starts_with('0'))
            && rest.iter().all(|g| g.len() == 3);
        if !whole {
            return Err(self.expected(format_args!("a number, not `{text}`")));
        }
        self.number(&text.replace(',', ""))
    }

    /// A number written as a word, with or without its capital: `six`.
    fn worded(&self, text: &str) -> Read<u64> {
        self.word_of(text, &WORDS)
    }

    /// A place in an order written as a word: `seventh`.
    fn nth(&self, text: &str) -> Read<u64> {
        self.word_of(text, &NTH)
    }

    fn word_of(&self, text: &str, words: &[&str]) -> Read<u64> {
        words
            .iter()
            .position(|w| *w == text.to_lowercase())
            .map(n)
            .ok_or_else(|| self.expected(format_args!("a number in words, not `{text}`")))
    }

    /// A count of items.
    fn count(&self, text: &str) -> Read<u32> {
        u32::try_from(self.number(text)?)
            .map_err(|_| self.expected(format_args!("a count, not `{text}`")))
    }

    /// A level, 0 to 3.
    fn level(&self, text: &str) -> Read<Level> {
        usize::try_from(self.number(text)?)
            .ok()
            .and_then(|v| Level::ALL.get(v).copied())
            .ok_or_else(|| self.expected(format_args!("a level, not `{text}`")))
    }

    /// Numbers separated by commas, with or without brackets round them and
    /// an `and` or `or` before the last: `(0, 2, 4, 6)`, `4, 4, 5`.
    fn list(&self, text: &str) -> Read<Vec<u64>> {
        let inner = text
            .strip_prefix('(')
            .and_then(|t| t.strip_suffix(')'))
            .unwrap_or(text);
        inner
            .replace(" and ", ", ")
            .replace(" or ", ", ")
            .split(", ")
            .map(|v| self.number(v))
            .collect()
    }

    /// A triple of levels: `(3, 2, 3)`.
    fn triple(&self, text: &str) -> Read<Levels> {
        let bad = || self.expected(format_args!("three levels, not `{text}`"));
        let inner = text
            .strip_prefix('(')
            .and_then(|t| t.strip_suffix(')'))
            .ok_or_else(bad)?;
        let parts: Vec<&str> = inner.split(", ").collect();
        let [a, b, c] = parts.as_slice() else {
            return Err(bad());
        };
        Ok(Levels {
            intact: self.level(a)?,
            linked: self.level(b)?,
            constraint_and_adaptation: self.level(c)?,
        })
    }

    /// Triples in a list: `(0, 3, 3), (3, 0, 3) and (1, 2, 0)`.
    fn triple_list(&self, text: &str) -> Read<Vec<Levels>> {
        text.replace(" and ", ", ")
            .replace("), (", ")|(")
            .split('|')
            .map(|t| self.triple(t))
            .collect()
    }

    /// A grade by its name, with or without its capital.
    fn grade(&self, text: &str) -> Read<Grade> {
        Grade::from_name(&text.to_lowercase())
            .ok_or_else(|| self.expected(format_args!("a grade, not `{text}`")))
    }

    /// What stands where a template has `{}`, when the text holds the
    /// template somewhere in it.
    fn holes(&self, text: &str, template: &str) -> Read<Vec<String>> {
        holes(text, template, false).ok_or_else(|| {
            self.expected(format_args!(
                "a sentence that reads `{template}`, each {{}} a value"
            ))
        })
    }

    /// The same, when the whole text is the template: a table's cell.
    fn cell(&self, text: &str, template: &str) -> Read<Vec<String>> {
        holes(text, template, true).ok_or_else(|| {
            self.expected(format_args!(
                "a cell that reads `{template}`, each {{}} a value, not `{text}`"
            ))
        })
    }
}

/// The texts that stand where a template has `{}`. The template's other
/// parts must come in order. A hole ends at the first place the next part is
/// found outside brackets the hole opened, so `(1, 3, 3)` is one value; no
/// hole may be empty or cross a line. With `whole`, the text starts and ends
/// as the template does.
fn holes(text: &str, template: &str, whole: bool) -> Option<Vec<String>> {
    let mut parts = template.split("{}");
    let first = parts.next()?;
    let mut at = if whole {
        text.starts_with(first).then_some(first.len())?
    } else {
        text.find(first)? + first.len()
    };
    let rest: Vec<&str> = parts.collect();
    let mut out = Vec::new();
    for (i, part) in rest.iter().enumerate() {
        let last = i + 1 == rest.len();
        let end = if last && (whole || part.is_empty()) {
            let end = text.len().checked_sub(part.len())?;
            (end >= at && text.ends_with(part)).then_some(end)?
        } else {
            let step = part.chars().next().map_or(1, char::len_utf8);
            let mut from = at;
            loop {
                let end = from + text.get(from..)?.find(part)?;
                if closed(&text[at..end]) {
                    break end;
                }
                from = end + step;
            }
        };
        let hole = &text[at..end];
        if hole.is_empty() || hole.contains('\n') {
            return None;
        }
        out.push(hole.to_string());
        at = end + part.len();
    }
    Some(out)
}

/// Whether a text closes every bracket it opens, and no other.
fn closed(text: &str) -> bool {
    let mut open = 0u32;
    for c in text.chars() {
        match c {
            '(' => open += 1,
            ')' if open == 0 => return false,
            ')' => open -= 1,
            _ => {}
        }
    }
    open == 0
}

/// The part of a document under a heading: from the one line that is
/// exactly `heading` to the next heading of its level or above, outside
/// fenced code.
fn section<'a>(doc: &str, text: &'a str, heading: &str) -> Read<&'a str> {
    Ok(&text[section_at(doc, text, heading)?])
}

/// Where [`section`]'s part starts and ends in the document.
fn section_at(doc: &str, text: &str, heading: &str) -> Read<Range<usize>> {
    let depth = |line: &str| {
        let marks = line.bytes().take_while(|b| *b == b'#').count();
        if line[marks..].starts_with(' ') {
            marks
        } else {
            0
        }
    };
    let level = depth(heading);
    let (mut start, mut end, mut seen) = (None, text.len(), 0);
    let (mut fenced, mut at) = (false, 0);
    for line in text.split_inclusive('\n') {
        let here = at;
        at += line.len();
        let bare = line.trim_end();
        if bare.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if bare == heading {
            seen += 1;
            if start.is_none() {
                start = Some(here);
                continue;
            }
        }
        if start.is_some() && end == text.len() && (1..=level).contains(&depth(bare)) {
            end = here;
        }
    }
    match (start, seen) {
        (Some(start), 1) => Ok(start..end),
        _ => Err(format!("{doc}: expected one section headed `{heading}`")),
    }
}

/// A document with each table row written one way, a space each side of
/// every cell, as [`cells`] reads any row: what a reader finds is the same,
/// and a planted mistake finds its row however the cells were padded.
fn tidy(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fenced = false;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches('\n');
        let inner = bare.trim_start();
        if inner.starts_with("```") {
            fenced = !fenced;
        }
        if fenced || !inner.starts_with('|') {
            out.push_str(line);
            continue;
        }
        out.push_str(&bare[..bare.len() - inner.len()]);
        out.push_str(&format!("| {} |", cells(inner).join(" | ")));
        out.push_str(&line[bare.len()..]);
    }
    out
}

/// The header and the body rows of the one table in `part` whose header's
/// first cell is `first`.
fn table(spot: &Spot, part: &str, first: &str) -> Read<(Vec<String>, Vec<Vec<String>>)> {
    let lines: Vec<&str> = part.lines().collect();
    let is_row = |l: &str| l.trim_start().starts_with('|');
    let heads: Vec<usize> = (0..lines.len())
        .filter(|&i| {
            is_row(lines[i]) && (i == 0 || !is_row(lines[i - 1])) && cells(lines[i])[0] == first
        })
        .collect();
    let &[head] = heads.as_slice() else {
        return Err(spot.expected(format_args!("one table headed `{first}`")));
    };
    let body = lines[head + 1..]
        .iter()
        .take_while(|l| is_row(l))
        .skip(1)
        .map(|l| cells(l))
        .collect();
    Ok((cells(lines[head]), body))
}

/// The second cell of the one row whose first cell is `key`.
fn value<'a>(spot: &Spot, rows: &'a [Vec<String>], key: &str) -> Read<&'a str> {
    cell_of(spot, rows, key, 1)
}

/// One cell, counted from 0, of the one row whose first cell is `key`.
fn cell_of<'a>(spot: &Spot, rows: &'a [Vec<String>], key: &str, at: usize) -> Read<&'a str> {
    let mut found = rows.iter().filter(|r| r[0] == key);
    match (found.next(), found.next()) {
        (Some(row), None) if row.len() > at => Ok(&row[at]),
        _ => Err(spot.expected(format_args!("one row whose first cell is `{key}`"))),
    }
}

/// The one line of `part` that starts with `start`.
fn line_starting<'a>(spot: &Spot, part: &'a str, start: &str) -> Read<&'a str> {
    let mut found = part.lines().filter(|l| l.starts_with(start));
    match (found.next(), found.next()) {
        (Some(line), None) => Ok(line),
        _ => Err(spot.expected(format_args!("one line that starts `{start}`"))),
    }
}

/// The one line of `part` that holds `text`.
fn line_holding<'a>(spot: &Spot, part: &'a str, text: &str) -> Read<&'a str> {
    let mut found = part.lines().filter(|l| l.contains(text));
    match (found.next(), found.next()) {
        (Some(line), None) => Ok(line),
        _ => Err(spot.expected(format_args!("one line that holds `{text}`"))),
    }
}

// ---------------------------------------------------------------------------
// Comparisons that more than one document needs

/// Each written band of counts beside the crate's for its level.
fn bands(spot: &Spot, out: &mut Vec<String>, written: &[(u64, String)]) -> Read<()> {
    for (level, counts) in written {
        let l = spot.level(&level.to_string())?;
        spot.at(format_args!("the counts of level {level}"))
            .compare(out, counts, &code_band(l));
    }
    Ok(())
}

/// "Level L is L/3" and "the product is l1·l2·l3/27", from their two
/// denominators.
fn fractions(spot: &Spot, out: &mut Vec<String>, level_over: u64, product_over: u64) {
    let written: Vec<String> = Level::ALL
        .iter()
        .map(|l| lowest_terms(u64::from(l.value()), level_over))
        .collect();
    let code: Vec<String> = Level::ALL.iter().map(|l| exact(*l)).collect();
    spot.at("each level's exact value")
        .compare(out, &written, &code);
    for t in triples() {
        let [a, b, c] = t.triple().map(|l| u64::from(l.value()));
        let written = lowest_terms(a * b * c, product_over);
        let code = product(&t).to_string();
        if written != code {
            spot.at(format_args!("the stored product at {}", show(&t)))
                .compare(out, &written, &code);
            break;
        }
    }
}

/// The four counted grades' lowest levels, and how many triples have each.
fn counted(
    spot: &Spot,
    out: &mut Vec<String>,
    lowest: &[u64],
    triples_written: u64,
    tally: &[u64],
) {
    let all = triples();
    let mut code_lowest = Vec::new();
    let mut code_tally = Vec::new();
    for name in COUNTED {
        let of: Vec<&Levels> = all
            .iter()
            .filter(|t| counted_grade(t).name() == name.to_lowercase())
            .collect();
        let levels: BTreeSet<u64> = of.iter().map(|t| u64::from(t.lowest().value())).collect();
        // One level for each grade, or every level the grade is found at.
        let levels: Vec<String> = levels.iter().map(u64::to_string).collect();
        code_lowest.push(levels.join(" and "));
        code_tally.push(n(of.len()));
    }
    let written: Vec<String> = lowest.iter().map(u64::to_string).collect();
    spot.at("the lowest level of Collapsed, Thin, Established and Durable")
        .compare(out, &written, &code_lowest);
    spot.at("the triples")
        .compare(out, &triples_written, &n(all.len()));
    spot.at("the triples of Collapsed, Thin, Established and Durable")
        .compare(out, &tally.to_vec(), &code_tally);
}

/// The recall tier of each of the five grades, in the crate's order.
fn tiers(spot: &Spot, out: &mut Vec<String>, written: &[String]) -> Read<()> {
    for text in written.iter().filter(|t| *t != "none") {
        spot.number(text)?;
    }
    let code: Vec<String> = Grade::ALL.iter().map(|g| tier_name(*g)).collect();
    spot.at("the tiers of Collapsed, Thin, Disputed, Established and Durable")
        .compare(out, &written.to_vec(), &code);
    Ok(())
}

/// A grade's recall tier as the documents write it: a number, or `none`.
fn tier_name(g: Grade) -> String {
    tier(g).map_or("none".to_string(), |t| t.to_string())
}

/// Constraint and adaptation as `(4, 5)`, to their count.
fn halves(spot: &Spot, text: &str) -> Read<u64> {
    let both = spot.list(text)?;
    let &[constraint, adaptation] = both.as_slice() else {
        return Err(spot.expected(format_args!("constraint and adaptation, not `{text}`")));
    };
    Ok(constraint_and_adaptation(&Counts {
        constraint: spot.count(&constraint.to_string())?,
        adaptation: spot.count(&adaptation.to_string())?,
        ..Counts::default()
    }))
}

/// Products a document names without their levels: the crate's at the
/// levels section 2.1 of the contract names its three at.
fn named_products(
    spot: &Spot,
    out: &mut Vec<String>,
    d: &Documents,
    written: &[String],
) -> Read<()> {
    let (at, h) = first_rule(d)?;
    let mut code = vec![
        product(&same(at.level(&h[3])?)).to_string(),
        product(&at.triple(&h[5])?).to_string(),
        product(&at.triple(&h[7])?).to_string(),
    ];
    let mut written = written.to_vec();
    code.sort();
    written.sort();
    spot.at("the products named, at the levels section 2.1 names")
        .compare(out, &written, &code);
    Ok(())
}

/// A written order of the grades, highest first, beside the crate's steps
/// down from the highest.
fn order_down(spot: &Spot, out: &mut Vec<String>, written: &[String]) -> Read<()> {
    let mut named = Vec::new();
    for text in written {
        named.push(spot.grade(text)?.name().to_string());
    }
    let code: Vec<String> = steps_down().iter().map(|g| g.name().to_string()).collect();
    spot.at("the grades, each one step down from the one before")
        .compare(out, &named, &code);
    Ok(())
}

/// A count rule's two numbers: the least each half must have for the two to
/// be added, and the count otherwise.
fn count_rule(spot: &Spot, out: &mut Vec<String>, least: u64, otherwise: u64) {
    let code_least = (0..=PROBE).find(|m| both(*m, PROBE) != both(0, PROBE));
    spot.at("the least each half must have").compare(
        out,
        &or_never(Some(least)),
        &or_never(code_least),
    );
    spot.at("the count when a half has less")
        .compare(out, &otherwise, &both(0, PROBE));
    let apart = (0..=PROBE)
        .flat_map(|c| (0..=PROBE).map(move |a| (c, a)))
        .find(|&(c, a)| {
            let written = if c >= least && a >= least {
                c + a
            } else {
                otherwise
            };
            written != both(c, a)
        });
    if let Some((c, a)) = apart {
        out.push(format!(
            "{spot}: the document says the halves are added when both are at least {least}, and the count is {otherwise} otherwise; the code gives {} for ({c}, {a})",
            both(c, a)
        ));
    }
}

/// T1's row: the triples, the tally, the products and the scores.
fn case_t1(spot: &Spot, out: &mut Vec<String>, cell: &str, template: &str) -> Read<()> {
    let h = spot.cell(cell, template)?;
    let tally = [
        spot.number(&h[1])?,
        spot.number(&h[2])?,
        spot.number(&h[3])?,
        spot.number(&h[4])?,
    ];
    let all = triples();
    let code: Vec<u64> = COUNTED
        .iter()
        .map(|name| {
            n(all
                .iter()
                .filter(|t| counted_grade(t).name() == name.to_lowercase())
                .count())
        })
        .collect();
    spot.at("the triples")
        .compare(out, &spot.number(&h[0])?, &n(all.len()));
    spot.at("the triples of Collapsed, Thin, Established and Durable")
        .compare(out, &tally.to_vec(), &code);
    spot.at("the distinct products")
        .compare(out, &spot.number(&h[5])?, &n(products().len()));
    spot.at("the number of scores")
        .compare(out, &spot.number(&h[6])?, &n(scores().len()));
    spot.at("the scores")
        .compare(out, &spot.list(&h[7])?, &scores());
    Ok(())
}

/// T3's row: three products, counts to a product, and levels to a product.
fn case_t3(spot: &Spot, out: &mut Vec<String>, cell: &str, d: &Documents) -> Read<()> {
    let h = spot.cell(
        cell,
        "Products `\"{}\"`, `\"{}\"`, `\"{}\"`; counts {} give `\"{}\"`; levels {} give `\"{}\"`",
    )?;
    named_products(spot, out, d, &h[..3])?;
    let counts = spot.list(&h[3])?;
    let &[intact, linked, both] = counts.as_slice() else {
        return Err(spot.expected(format_args!("three counts, not `{}`", h[3])));
    };
    let of_counts = Levels {
        intact: Level::from_count(intact),
        linked: Level::from_count(linked),
        constraint_and_adaptation: Level::from_count(both),
    };
    spot.at(format_args!("the product of counts {}", h[3]))
        .compare(out, &h[4], &product(&of_counts).to_string());
    spot.at(format_args!("the product of levels {}", h[5]))
        .compare(out, &h[6], &product(&spot.triple(&h[5])?).to_string());
    Ok(())
}

/// T6's row, from its six values: constraint and adaptation to their
/// count, then two more to their levels.
fn case_t6(spot: &Spot, out: &mut Vec<String>, h: &[String]) -> Read<()> {
    spot.at(format_args!("the count of {}", h[0])).compare(
        out,
        &spot.number(&h[1])?,
        &halves(spot, &h[0])?,
    );
    for pair in h[2..].chunks(2) {
        let level = Level::from_count(halves(spot, &pair[0])?);
        spot.at(format_args!("the level of {}", pair[0])).compare(
            out,
            &spot.number(&pair[1])?,
            &u64::from(level.value()),
        );
    }
    Ok(())
}

/// T8, from its seven values: two records, each a grade, its levels and its
/// score, and the grade of the one recall puts first.
fn case_t8(spot: &Spot, out: &mut Vec<String>, h: &[String]) -> Read<()> {
    let mut by_tier = Vec::new();
    for record in h[..6].chunks(3) {
        let l = spot.triple(&record[1])?;
        let g = counted_grade(&l);
        spot.at(format_args!("levels {}", record[1])).compare(
            out,
            &(record[0].to_lowercase(), spot.number(&record[2])?),
            &(g.name().to_string(), u64::from(display::score(&l))),
        );
        by_tier.push((tier(g), g.name()));
    }
    // Recall orders by tier first (design 7), never by the score.
    let first = match by_tier[0].0.cmp(&by_tier[1].0) {
        Ordering::Greater => by_tier[0].1,
        Ordering::Less => by_tier[1].1,
        Ordering::Equal => "neither",
    };
    spot.at("the record recall puts first")
        .compare(out, &h[6].to_lowercase(), &first.to_string());
    Ok(())
}

// ---------------------------------------------------------------------------
// docs/design.md, section 5

fn design_5(d: &Documents) -> Read<&str> {
    section(DESIGN, &d.design, "## 5. The grade")
}

/// The levels table: each level's counts, exact value and display values.
fn design_levels(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(DESIGN, "section 5, the table headed `Evidence count v`");
    let (head, rows) = table(&spot, design_5(d)?, "Evidence count v")?;
    let order = "Display: intact, linked, constraint-and-adaptation";
    if head.get(3).map(String::as_str) != Some(order) {
        return Err(spot.expected(format_args!("a fourth column headed `{order}`")));
    }
    if rows.len() != Level::ALL.len() {
        return Err(spot.expected("one row for each level, 0 to 3"));
    }
    for (i, (l, row)) in Level::ALL.into_iter().zip(&rows).enumerate() {
        let spot = spot.at(format_args!("row {}", i + 1));
        let [counts, level, value, values] = row.as_slice() else {
            return Err(spot.expected("four cells"));
        };
        spot.at("level")
            .compare(out, &spot.number(level)?, &u64::from(l.value()));
        // "0 or less" is 0: counts have no sign (contract section 1.3).
        let written = if let Some(most) = counts.strip_suffix(" or less") {
            band(0, Some(spot.number(most)?))
        } else if let Some(least) = counts.strip_suffix(" or more") {
            band(spot.number(least)?, None)
        } else {
            let (lo, hi) = counts.split_once('-').unwrap_or((counts, counts));
            band(spot.number(lo)?, Some(spot.number(hi)?))
        };
        spot.at("evidence count")
            .compare(out, &written, &code_band(l));
        let (numerator, denominator) = value.split_once('/').unwrap_or((value, "1"));
        let written = lowest_terms(spot.number(numerator)?, spot.number(denominator)?);
        spot.at("exact value").compare(out, &written, &exact(l));
        spot.at("display values")
            .compare(out, &spot.list(values)?, &shown(&same(l)));
    }
    Ok(())
}

/// "It is full (6 × 7 × 8) only when all three levels are 3."
fn design_full_score(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(DESIGN, "section 5, the full-score sentence");
    let line = line_holding(&spot, design_5(d)?, "it is full (")?;
    let h = spot.holes(
        line,
        "it is full ({} × {} × {}) only when all three levels are {}.",
    )?;
    let values = vec![
        spot.number(&h[0])?,
        spot.number(&h[1])?,
        spot.number(&h[2])?,
    ];
    let at = same(spot.level(&h[3])?);
    spot.at("the three display values")
        .compare(out, &values, &shown(&at));
    spot.at("the three multiplied")
        .compare(out, &times(&values), &u64::from(display::FULL_SCORE));
    spot.at("the triples whose score is full")
        .compare(out, &vec![show(&at)], &full_at());
    Ok(())
}

/// The grades table: the grade each lowest level sets, and its recall tier.
fn design_grades(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(DESIGN, "section 5, the table headed `Lowest level`");
    let (_, rows) = table(&spot, design_5(d)?, "Lowest level")?;
    let all = triples();
    let mut named = BTreeSet::new();
    for (i, row) in rows.iter().enumerate() {
        let spot = spot.at(format_args!("row {}", i + 1));
        let [lowest, grade, recall, over_time] = row.as_slice() else {
            return Err(spot.expected("four cells"));
        };
        let g = spot.grade(grade)?;
        named.insert(g);
        // A lowest level alone, or one with the contradiction that marks a
        // Thin record.
        let (level, standing) = match lowest.split_once(", ") {
            None => (spot.level(lowest)?, Standing::default()),
            Some((level, "while a standing contradiction names it")) => (
                spot.level(level)?,
                Standing {
                    disputed: true,
                    ..Standing::default()
                },
            ),
            Some(_) => {
                return Err(spot
                    .expected("a lowest level, or one `while a standing contradiction names it`"))
            }
        };
        let code: BTreeSet<String> = all
            .iter()
            .filter(|t| t.lowest() == level)
            .map(|t| final_name(t, &standing))
            .collect();
        spot.at("grade").compare(
            out,
            &vec![g.name().to_string()],
            &code.into_iter().collect(),
        );
        let written = if recall.starts_with("None") {
            "none".to_string()
        } else {
            spot.number(recall)?.to_string()
        };
        spot.at("recall tier").compare(out, &written, &tier_name(g));
        design_over_time(&spot.at("over time"), out, g, over_time)?;
    }
    if rows.len() != Grade::ALL.len() || named.len() != Grade::ALL.len() {
        return Err(spot.expected("one row for each of the five grades"));
    }
    Ok(())
}

/// The "Over time" cell of a grade that leaves recall with age: the age it
/// leaves at, as periods, and the days from its write. The cells of
/// Collapsed and Durable state no number: one says the grade is never in
/// recall, the other that no age takes it out.
fn design_over_time(spot: &Spot, out: &mut Vec<String>, g: Grade, cell: &str) -> Read<()> {
    let gone = out_at(g);
    match g {
        Grade::Thin => {
            let h = spot.cell(
                cell,
                "Rolls off once {} period old, within {} days of its write",
            )?;
            spot.at("the periods old it rolls off at").compare(
                out,
                &or_never(Some(spot.worded(&h[0])?)),
                &or_never(gone),
            );
            spot.number(&h[1])?;
            spot.at("the days it rolls off within").compare(
                out,
                &h[1],
                &gone.map_or("never".to_string(), days),
            );
        }
        Grade::Disputed => {
            let h = spot.cell(
                cell,
                "Expires once over {} period old, {} to {} days after its write",
            )?;
            spot.at("the periods old it expires over").compare(
                out,
                &or_never(Some(spot.worded(&h[0])?)),
                &or_never(before(gone)),
            );
            days_out(spot, out, &h[1..], gone)?;
        }
        Grade::Established => {
            let h = spot.cell(
                cell,
                "A fade tick every {} period; leaves recall after {} (proposed), {} to {} days after its write if established from it",
            )?;
            spot.at("the periods between fade ticks").compare(
                out,
                &or_never(Some(spot.nth(&h[0])?)),
                &or_never(tick_ages(1).first().copied()),
            );
            spot.at("the fade ticks it leaves recall after").compare(
                out,
                &or_never(Some(spot.worded(&h[1])?)),
                &or_never(gone.map(|age| ticks_at(g, age))),
            );
            days_out(spot, out, &h[2..], gone)?;
        }
        Grade::Collapsed | Grade::Durable => {
            let written = match cell {
                "Waits for new evidence" => "never in recall",
                "Holds" => "in recall at every age",
                _ => return Err(spot.expected("`Waits for new evidence` or `Holds`")),
            };
            let code = match (ever_in(g), gone) {
                (false, _) => "never in recall",
                (true, None) => "in recall at every age",
                (true, Some(_)) => "out of recall at an age",
            };
            spot.compare(out, &written, &code);
        }
    }
    Ok(())
}

/// "4 to 8 days after its write": the whole days before the first moment a
/// record can have the age it leaves recall at, and the days to the last.
fn days_out(spot: &Spot, out: &mut Vec<String>, written: &[String], gone: Option<u64>) -> Read<()> {
    let [from, to] = written else {
        return Err(spot.expected("the first and the last day"));
    };
    spot.number(from)?;
    spot.number(to)?;
    let code = (
        before(gone).map_or("never".to_string(), days),
        gone.map_or("never".to_string(), days),
    );
    spot.at("the days after its write it leaves recall")
        .compare(out, &(from.clone(), to.clone()), &code);
    Ok(())
}

/// The factor table's last column: what level 3 needs of each factor.
fn design_needs(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(DESIGN, "section 5, the table headed `Factor`");
    let (head, rows) = table(&spot, design_5(d)?, "Factor")?;
    let column = head.get(2).map_or("", String::as_str);
    let level = spot.level(&spot.cell(column, "Level {} needs")?[0])?;
    let least = or_never(least_count(level));
    let needs = |i: usize| {
        let name = FACTORS[i];
        cell_of(&spot, &rows, &(name[..1].to_uppercase() + &name[1..]), 2)
    };

    let at = spot.at("Intact");
    let h = at.cell(needs(0)?, "All {}")?;
    let written = or_never(Some(at.worded(&h[0])?));
    at.at(format_args!("the least count of level {}", level.value()))
        .compare(out, &written, &least);
    at.at("every item intact can have").compare(
        out,
        &written,
        &or_never(intact_counts().last().copied()),
    );

    let at = spot.at("Linked");
    at.at(format_args!("the least count of level {}", level.value()))
        .compare(out, &or_never(Some(at.worded(needs(1)?)?)), &least);

    let at = spot.at("Constraint-and-adaptation");
    let h = at.cell(needs(2)?, "{}, {} per half at least")?;
    at.at(format_args!("the least count of level {}", level.value()))
        .compare(out, &or_never(Some(at.worded(&h[0])?)), &least);
    at.at("the least each half must have").compare(
        out,
        &or_never(Some(at.worded(&h[1])?)),
        &or_never((0..=PROBE).find(|m| both(*m, PROBE) != both(0, PROBE))),
    );
    Ok(())
}

/// A moment of design 5's example, as its row writes it.
struct Moment {
    counts: Counts,
    values: Vec<u64>,
    grade: String,
    score: String,
}

/// The example's three moments.
fn example(d: &Documents) -> Read<(Spot, Vec<Moment>)> {
    let spot = Spot::new(DESIGN, "section 5, the example");
    let (_, rows) = table(&spot, design_5(d)?, "Moment")?;
    if rows.len() != 3 {
        return Err(spot.expected("three moments"));
    }
    let mut out = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let spot = spot.at(format_args!("row {}", i + 1));
        let bad = || {
            spot.expected("a count and its display value for each factor, as `3: 4`, with constraint and adaptation as `1 + 1: 2`, then the grade and the score, as `Thin, 48`")
        };
        let [_, intact, linked, both, last] = row.as_slice() else {
            return Err(bad());
        };
        let (intact, a) = intact.split_once(": ").ok_or_else(bad)?;
        let (linked, b) = linked.split_once(": ").ok_or_else(bad)?;
        let (both, c) = both.split_once(": ").ok_or_else(bad)?;
        let (constraint, adaptation) = both.split_once(" + ").ok_or_else(bad)?;
        let (grade, score) = last.split_once(", ").ok_or_else(bad)?;
        out.push(Moment {
            counts: Counts {
                intact: spot.count(intact)?,
                linked: spot.count(linked)?,
                constraint: spot.count(constraint)?,
                adaptation: spot.count(adaptation)?,
            },
            values: vec![spot.number(a)?, spot.number(b)?, spot.number(c)?],
            grade: grade.to_lowercase(),
            score: score.to_string(),
        });
    }
    Ok((spot, out))
}

/// What the crate gives the example's counts: the grade and the score of
/// each of the three moments, then of the second and the third for a
/// session's first turn, which is one link short.
fn example_code(d: &Documents) -> Read<Vec<(String, u64)>> {
    let (spot, moments) = example(d)?;
    let of = |c: &Counts| {
        let l = levels(c);
        (
            counted_grade(&l).name().to_string(),
            u64::from(display::score(&l)),
        )
    };
    let mut out: Vec<(String, u64)> = moments.iter().map(|m| of(&m.counts)).collect();
    for m in &moments[1..] {
        let linked = m
            .counts
            .linked
            .checked_sub(1)
            .ok_or_else(|| spot.expected("a link to be one short of"))?;
        out.push(of(&Counts { linked, ..m.counts }));
    }
    Ok(out)
}

/// The example: each moment's counts to its display values, grade and
/// score, and the first turn's sentence.
fn design_example(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let (spot, moments) = example(d)?;
    for (i, m) in moments.iter().enumerate() {
        let spot = spot.at(format_args!("row {}", i + 1));
        let l = levels(&m.counts);
        spot.at("display values")
            .compare(out, &m.values, &shown(&l));
        // The top score is written in words.
        let score = display::score(&l);
        let code = if m.score == "full score" && score == display::FULL_SCORE {
            m.score.clone()
        } else {
            score.to_string()
        };
        spot.at("grade and score").compare(
            out,
            &(m.grade.clone(), m.score.clone()),
            &(counted_grade(&l).name().to_string(), code),
        );
    }
    let spot = Spot::new(DESIGN, "section 5, the first turn's sentence");
    let line = line_holding(
        &spot,
        design_5(d)?,
        "A session's first turn, one link short, is ",
    )?;
    let h = spot.holes(
        line,
        "A session's first turn, one link short, is {} ({}) after the next prompt and {} ({}) after the three quoting turns.",
    )?;
    let code = example_code(d)?;
    spot.at("after the next prompt")
        .compare(out, &(h[0].clone(), spot.number(&h[1])?), &code[3]);
    spot.at("after the three quoting turns").compare(
        out,
        &(h[2].clone(), spot.number(&h[3])?),
        &code[4],
    );
    let spot = Spot::new(DESIGN, "section 5, the example without a next prompt");
    let line = line_holding(&spot, design_5(d)?, "Without one it rolls off within ")?;
    let h = spot.holes(line, "Without one it rolls off within {} days;")?;
    spot.at("the days it rolls off within").compare(
        out,
        &spot.worded(&h[0])?.to_string(),
        &out_at(Grade::Thin).map_or("never".to_string(), days),
    );
    Ok(())
}

/// "Change over time": the period, the ages and the ticks of decay, the
/// order of demotion, and the three sentences that restate a band, a mark
/// or a window.
fn design_change(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let part = design_5(d)?;

    let spot = Spot::new(DESIGN, "section 5, \"Change over time\", decay");
    let line = line_starting(&spot, part, "- **Decay:**")?;
    let h = spot.holes(
        line,
        "- **Decay:** a period is {} seconds, {} days, as in DSS (",
    )?;
    spot.at("the period in seconds")
        .compare(out, &spot.grouped(&h[0])?, &period_secs());
    spot.at("the period in days")
        .compare(out, &spot.worded(&h[1])?.to_string(), &days(1));
    let h = spot.holes(line, "`received_at`, divided by {} and rounded down;")?;
    spot.at("the seconds a time is divided by")
        .compare(out, &spot.grouped(&h[0])?, &period_secs());
    let h = spot.holes(
        line,
        "Thin records roll off at age {} and disputed ones expire at age {} (",
    )?;
    spot.at("the age Thin rolls off at").compare(
        out,
        &or_never(Some(spot.number(&h[0])?)),
        &or_never(out_at(Grade::Thin)),
    );
    spot.at("the age Disputed expires at").compare(
        out,
        &or_never(Some(spot.number(&h[1])?)),
        &or_never(out_at(Grade::Disputed)),
    );
    let h = spot.holes(
        line,
        "gains a fade tick at each age that is a multiple of {}, if established as that period starts, and leaves recall after {} (proposed).",
    )?;
    let every = spot.number(&h[0])?;
    spot.at("the first ages with a fade tick").compare(
        out,
        &vec![every, times(&[every, 2]), times(&[every, 3])],
        &tick_ages(3),
    );
    spot.at("the fade ticks it leaves recall after").compare(
        out,
        &or_never(Some(spot.worded(&h[1])?)),
        &or_never(out_at(Grade::Established).map(|age| ticks_at(Grade::Established, age))),
    );

    let spot = Spot::new(DESIGN, "section 5, \"Change over time\", demotion");
    let line = line_starting(&spot, part, "- **Demotion:**")?;
    let h = spot.holes(
        line,
        "drops its target one grade in DSS's order: {}, {}, {}, {}, {}. The record stays intact",
    )?;
    order_down(&spot, out, &h)?;

    let spot = Spot::new(DESIGN, "section 5, the record that turns thin");
    let line = line_holding(&spot, part, "So a record that turns thin at age ")?;
    let h = spot.holes(
        line,
        "So a record that turns thin at age {} or more is already rolled off, and a demotion takes a thin record, or an established one over {} period old, out of recall at once.",
    )?;
    spot.at("the age Thin rolls off at").compare(
        out,
        &or_never(Some(spot.number(&h[0])?)),
        &or_never(out_at(Grade::Thin)),
    );
    // One step down, a thin record is out at any age, and an established
    // one from the age its lower grade leaves at.
    spot.at("whether a thin record one step down is in recall at any age")
        .compare(out, &false, &ever_in(Grade::Thin.step_down()));
    spot.at("the periods old an established record one step down is out of recall over")
        .compare(
            out,
            &or_never(Some(spot.worded(&h[1])?)),
            &or_never(before(out_at(Grade::Established.step_down()))),
        );

    let spot = Spot::new(DESIGN, "section 5, the record a contradiction marks");
    let line = line_starting(&spot, part, "A standing contradiction makes a ")?;
    let h = spot.holes(
        line,
        "A standing contradiction makes a {} target {}, as a DSS review claim does: it marks only a record whose lowest level is {}.",
    )?;
    let mark = Standing {
        disputed: true,
        ..Standing::default()
    };
    let mut marked = BTreeSet::new();
    let mut lowest = BTreeSet::new();
    for t in triples() {
        let (counted, grade) = (counted_grade(&t).name(), final_name(&t, &mark));
        if grade != counted && Grade::from_name(&grade).is_some() {
            marked.insert((counted.to_string(), grade));
            lowest.insert(u64::from(t.lowest().value()));
        }
    }
    spot.at("the grade it marks, and the grade it gives")
        .compare(
            out,
            &vec![(h[0].clone(), h[1].clone())],
            &marked.into_iter().collect(),
        );
    spot.at("the lowest level of the records it marks").compare(
        out,
        &vec![u64::from(spot.level(&h[2])?.value())],
        &lowest.into_iter().collect(),
    );

    let spot = Spot::new(DESIGN, "section 5, a model-written record's standing");
    let line = line_holding(&spot, part, " copy beside ")?;
    let h = spot.holes(
        line,
        "toward its standing. {} copy beside {} constraint item gives constraint-and-adaptation {}, level {}, so it takes {} such acts (",
    )?;
    let (copies, constraint) = (spot.worded(&h[0])?, spot.worded(&h[1])?);
    spot.at("the count")
        .compare(out, &spot.number(&h[2])?, &both(constraint, copies));
    spot.at("its level").compare(
        out,
        &spot.number(&h[3])?,
        &u64::from(Level::from_count(both(constraint, copies)).value()),
    );
    // A supersession or contradiction stands while its maker is established
    // or better by count.
    let needs = level_of(Grade::Established);
    let acts =
        (0..=PROBE).find(|a| needs.is_some_and(|l| Level::from_count(both(constraint, *a)) >= l));
    spot.at("the acts that give the level a standing needs")
        .compare(out, &or_never(Some(spot.worded(&h[4])?)), &or_never(acts));
    let h = spot.holes(line, "It also needs {} link items:")?;
    spot.at("the link items that give that level").compare(
        out,
        &or_never(Some(spot.worded(&h[0])?)),
        &or_never(needs.and_then(least_count)),
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// docs/contracts/grades.md

/// Section 1.3: "A count's level is 0 for 0; 1 for 1 or 2; ..."
fn contract_bands(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(CONTRACT, "section 1.3");
    let part = section(CONTRACT, &d.contract, "### 1.3 Bands")?;
    let line = line_starting(&spot, part, "A count's level is ")?;
    let h = spot.holes(
        line,
        "A count's level is {} for {}; {} for {} or {}; {} for {} to {}; {} for {} or more (",
    )?;
    let v: Vec<u64> = h.iter().map(|t| spot.number(t)).collect::<Read<_>>()?;
    bands(
        &spot,
        out,
        &[
            (v[0], band(v[1], Some(v[1]))),
            (v[2], band(v[3], Some(v[4]))),
            (v[5], band(v[6], Some(v[7]))),
            (v[8], band(v[9], None)),
        ],
    )?;
    // A count has no sign, so "v or less" is every count from the lowest to v.
    let h = spot.holes(line, "Counts have no sign, so DSS's \"{} or less\" is {}.")?;
    let lowest = Level::ALL[0];
    let (most, only) = (spot.number(&h[0])?, spot.number(&h[1])?);
    spot.at("the counts DSS's lowest band has here").compare(
        out,
        &band(u64::MIN, Some(most)),
        &code_band(lowest),
    );
    spot.at("the counts it is said to be").compare(
        out,
        &band(only, Some(only)),
        &code_band(lowest),
    );
    let h = spot.holes(
        line,
        "The {} levels are intact's, linked's and constraint-and-adaptation's, in that order everywhere.",
    )?;
    spot.at("the levels of a triple").compare(
        out,
        &spot.worded(&h[0])?,
        &n(same(lowest).triple().len()),
    );
    Ok(())
}

/// Section 2.1's first rule, as its ten values: the two denominators, the
/// three products it names with the levels it names each at, the triples
/// and the distinct products.
fn first_rule(d: &Documents) -> Read<(Spot, Vec<String>)> {
    let spot = Spot::new(CONTRACT, "section 2.1, the exact values and the product");
    let part = section(CONTRACT, &d.contract, "### 2.1 The rules")?;
    let line = line_starting(&spot, part, "- Level L has the exact value ")?;
    let h = spot.holes(
        line,
        "- Level L has the exact value L/{}. The stored product is l1·l2·l3/{} in lowest terms, written `\"n/d\"`: `\"{}\"` when any level is {}, `\"{}\"` at {}, `\"{}\"` at {}. Over the {} triples there are {} distinct products.",
    )?;
    Ok((spot, h))
}

/// Section 2.1: the exact values and the product, the display values, and
/// the score.
fn contract_rules(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let part = section(CONTRACT, &d.contract, "### 2.1 The rules")?;
    let all = triples();

    let (spot, h) = first_rule(d)?;
    fractions(&spot, out, spot.number(&h[0])?, spot.number(&h[1])?);
    let zero = spot.level(&h[3])?;
    for t in &all {
        let (has, code) = (t.triple().contains(&zero), product(t).to_string());
        if has != (code == h[2]) {
            out.push(format!(
                "{spot}: the document says {:?} when any level is {}, and only then; the code gives {code:?} at {}",
                h[2],
                zero.value(),
                show(t)
            ));
            break;
        }
    }
    for pair in h[4..8].chunks(2) {
        spot.at(format_args!("the stored product at {}", pair[1]))
            .compare(out, &pair[0], &product(&spot.triple(&pair[1])?).to_string());
    }
    spot.at("the triples")
        .compare(out, &spot.number(&h[8])?, &n(all.len()));
    spot.at("the distinct products")
        .compare(out, &spot.number(&h[9])?, &n(products().len()));

    let spot = Spot::new(CONTRACT, "section 2.1, the display values");
    let line = line_starting(&spot, part, "- Display values: ")?;
    let h = spot.cell(
        line,
        "- Display values: intact {}, linked {}, constraint-and-adaptation {}, by level.",
    )?;
    for (i, name) in FACTORS.iter().enumerate() {
        spot.at(name).compare(out, &spot.list(&h[i])?, &by_level(i));
    }

    let spot = Spot::new(CONTRACT, "section 2.1, the score");
    let line = line_starting(
        &spot,
        part,
        "- The score is the three display values multiplied.",
    )?;
    let h = spot.holes(
        line,
        "Over the {} triples it takes {} values, and is the full score, {} × {} × {} = {}, only at {}.",
    )?;
    if let Some(t) = all
        .iter()
        .find(|t| u64::from(display::score(t)) != times(&shown(t)))
    {
        out.push(format!(
            "{spot}: the document says the score is the three display values multiplied; the code gives {} for {:?} at {}",
            display::score(t),
            shown(t),
            show(t)
        ));
    }
    spot.at("the triples")
        .compare(out, &spot.number(&h[0])?, &n(all.len()));
    spot.at("the number of scores")
        .compare(out, &spot.number(&h[1])?, &n(scores().len()));
    let at = spot.triple(&h[6])?;
    let values = vec![
        spot.number(&h[2])?,
        spot.number(&h[3])?,
        spot.number(&h[4])?,
    ];
    spot.at("the three display values")
        .compare(out, &values, &shown(&at));
    spot.at("the full score")
        .compare(out, &spot.number(&h[5])?, &u64::from(display::FULL_SCORE));
    spot.at("the triples at the full score")
        .compare(out, &vec![show(&at)], &full_at());
    Ok(())
}

/// Section 2.2: the score beside the stored product, over every triple.
fn contract_relation(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let part = section(
        CONTRACT,
        &d.contract,
        "### 2.2 The score beside the stored product",
    )?;
    let all = triples();
    let full = u64::from(display::FULL_SCORE);

    // What each is computed from.
    let spot = Spot::new(CONTRACT, "section 2.2, what the two are computed from");
    let line = line_starting(&spot, part, "`product` and `display::score` are computed ")?;
    let h = spot.holes(
        line,
        "`product` and `display::score` are computed separately, each from the {} levels alone: neither reads the other's result. Over every triple of levels they relate as follows.",
    )?;
    spot.at("the levels of a triple").compare(
        out,
        &spot.worded(&h[0])?,
        &n(same(top()).triple().len()),
    );

    // Each display value from its factor's top value.
    let spot = Spot::new(
        CONTRACT,
        "section 2.2, each display value from its top value",
    );
    let line = line_starting(&spot, part, "- **Each display value is ")?;
    let h = spot.holes(
        line,
        "- **Each display value is its factor's top value times the level, divided by {} and rounded down.** The top values are {}, {} and {}.",
    )?;
    let by = spot.number(&h[0])?;
    if by == 0 {
        return Err(spot.expected("a divisor above 0"));
    }
    let tops = [
        spot.number(&h[1])?,
        spot.number(&h[2])?,
        spot.number(&h[3])?,
    ];
    spot.at("the top values")
        .compare(out, &tops.to_vec(), &shown(&same(top())));
    for (i, name) in FACTORS.iter().enumerate() {
        let rule: Vec<u64> = Level::ALL
            .iter()
            .map(|l| times(&[tops[i], u64::from(l.value())]) / by)
            .collect();
        spot.at(format_args!("{name} by level"))
            .compare(out, &rule, &by_level(i));
    }

    // The score against the full score times the product. Both are counted
    // in parts of the product's largest denominator, so nothing is rounded.
    let spot = Spot::new(
        CONTRACT,
        "section 2.2, the score against the full score times the stored product",
    );
    let line = line_starting(&spot, part, "- **The score is never above ")?;
    let h = spot.holes(
        line,
        "- **The score is never above the full score, {}, times the stored product.** That number is the three values of the rule above before rounding, multiplied; the score rounds each down first. The two are equal at {} of the {} triples, exactly where some level is {} or linked and constraint-and-adaptation are both {}; at the other {} the score is lower, by {} at most, at {}: {} against {}.",
    )?;
    spot.at("the full score")
        .compare(out, &spot.number(&h[0])?, &full);
    let scaled = |t: &Levels| {
        let p = product(t);
        full * u64::from(p.numerator()) * parts() / u64::from(p.denominator())
    };
    let score = |t: &Levels| u64::from(display::score(t)) * parts();
    // "That number is the three values of the rule above before rounding,
    // multiplied; the score rounds each down first."
    let unrounded = |t: &Levels| {
        let [a, b, c] = t.triple().map(|l| u64::from(l.value()));
        times(&[tops[0], a, tops[1], b, tops[2], c])
    };
    let rounded = |t: &Levels| {
        let [a, b, c] = t.triple().map(|l| u64::from(l.value()));
        times(&[
            times(&[tops[0], a]) / by,
            times(&[tops[1], b]) / by,
            times(&[tops[2], c]) / by,
        ])
    };
    if let Some(t) = all
        .iter()
        .find(|t| times(&[unrounded(t), parts()]) != times(&[scaled(t), by, by, by]))
    {
        out.push(format!(
            "{spot}: the document says that number is the three values of the rule before rounding, multiplied; the code gives otherwise at {}",
            show(t)
        ));
    }
    if let Some(t) = all
        .iter()
        .find(|t| rounded(t) != u64::from(display::score(t)))
    {
        out.push(format!(
            "{spot}: the document says the score is the three values of the rule, each rounded down, multiplied; the code gives {} at {}",
            display::score(t),
            show(t)
        ));
    }
    let above: Vec<String> = all
        .iter()
        .filter(|t| score(t) > scaled(t))
        .map(show)
        .collect();
    spot.at("the triples whose score is above it")
        .compare(out, &Vec::new(), &above);
    let equal = |t: &Levels| score(t) == scaled(t);
    spot.at("the triples where the two are equal").compare(
        out,
        &spot.number(&h[1])?,
        &n(all.iter().filter(|t| equal(t)).count()),
    );
    spot.at("the triples")
        .compare(out, &spot.number(&h[2])?, &n(all.len()));
    let (zero, both) = (spot.level(&h[3])?, spot.level(&h[4])?);
    let ruled = |t: &Levels| {
        t.triple().contains(&zero) || (t.linked == both && t.constraint_and_adaptation == both)
    };
    let apart: Vec<String> = all
        .iter()
        .filter(|t| ruled(t) != equal(t))
        .map(show)
        .collect();
    if !apart.is_empty() {
        out.push(format!(
            "{spot}, where the two are equal: the document says exactly where some level is {} or linked and constraint-and-adaptation are both {}; the code gives otherwise at {apart:?}",
            zero.value(),
            both.value()
        ));
    }
    spot.at("the triples where the score is lower").compare(
        out,
        &spot.number(&h[5])?,
        &n(all.iter().filter(|t| score(t) < scaled(t)).count()),
    );
    let lower_by = |t: &Levels| scaled(t).saturating_sub(score(t));
    let most = all.iter().map(lower_by).max().unwrap_or(0);
    spot.number(&h[6])?;
    spot.at("the most the score is lower by")
        .compare(out, &h[6], &in_parts(most));
    let at = spot.triple(&h[7])?;
    let widest: Vec<String> = all
        .iter()
        .filter(|t| lower_by(t) == most)
        .map(show)
        .collect();
    spot.at("where the score is lower by the most")
        .compare(out, &vec![show(&at)], &widest);
    spot.at(format_args!("the score at {}", h[7])).compare(
        out,
        &spot.number(&h[8])?,
        &u64::from(display::score(&at)),
    );
    spot.number(&h[9])?;
    spot.at(format_args!(
        "the full score times the stored product at {}",
        h[7]
    ))
    .compare(out, &h[9], &in_parts(scaled(&at)));

    // The grade against the score and the product.
    let spot = Spot::new(
        CONTRACT,
        "section 2.2, the grade against the score and the stored product",
    );
    let line = line_starting(
        &spot,
        part,
        "- **Neither number is ordered like the grade.**",
    )?;
    let h = spot.holes(
        line,
        "Between two triples of different counted grades, the higher grade has the higher score and the higher product, except in these pairs, where it has the lower of both: {} {}, with score {} and product `\"{}\"`, against {} {}, {} and {}, with scores {}, {} and {} and product `\"{}\"`.",
    )?;
    let of = |l: &Levels| {
        (
            counted_grade(l).name().to_string(),
            u64::from(display::score(l)),
            product(l).to_string(),
        )
    };
    let high = spot.triple(&h[1])?;
    spot.at(format_args!("levels {}", h[1])).compare(
        out,
        &(h[0].to_lowercase(), spot.number(&h[2])?, h[3].clone()),
        &of(&high),
    );
    let mut lows = Vec::new();
    for (text, score) in h[5..8].iter().zip(&h[8..11]) {
        let low = spot.triple(text)?;
        spot.at(format_args!("levels {text}")).compare(
            out,
            &(h[4].to_lowercase(), spot.number(score)?, h[11].clone()),
            &of(&low),
        );
        lows.push(low);
    }
    let listed: Vec<(String, String)> = lows.iter().map(|l| (show(&high), show(l))).collect();
    // Every pair of triples in which the first has the higher counted grade.
    let (mut reversed, mut mixed) = (Vec::new(), Vec::new());
    for a in &all {
        for b in &all {
            if counted_grade(a) <= counted_grade(b) {
                continue;
            }
            let (p, q) = (product(a), product(b));
            let by_product = (u64::from(p.numerator()) * u64::from(q.denominator()))
                .cmp(&(u64::from(q.numerator()) * u64::from(p.denominator())));
            match (display::score(a).cmp(&display::score(b)), by_product) {
                (Ordering::Greater, Ordering::Greater) => {}
                (Ordering::Less, Ordering::Less) => reversed.push((show(a), show(b))),
                _ => mixed.push((show(a), show(b))),
            }
        }
    }
    spot.at("the pairs where the higher grade has the lower of both")
        .compare(out, &listed, &reversed);
    spot.at("the pairs where the higher grade has the higher of one and not of the other")
        .compare(out, &Vec::new(), &mixed);
    // The design's own words, quoted.
    let quoted = spot.holes(line, "the score \"{}\" (design 5).")?;
    if !design_5(d)?.contains(&quoted[0]) {
        out.push(format!(
            "{spot}: the document quotes design 5 as {:?}; section 5 of docs/design.md does not hold those words",
            quoted[0]
        ));
    }

    // T8's pair, and the intact level it needs.
    let spot = spot.at("T8's pair");
    let h8 = spot.holes(
        line,
        "T8 is the first of them. It needs intact at level {}, which no record's checks give (reading 8); the other two need no such level.",
    )?;
    let t8 = t8_sentence(d)?;
    if (&t8[1], &t8[4]) != (&h[5], &h[1]) {
        out.push(format!(
            "{spot}: the document says T8 is the first pair, {} against {}; section 2.3's T8 has {} and {}",
            h[1], h[5], t8[1], t8[4]
        ));
    }
    // Reading 8: the intact count over every outcome of the four checks and
    // the two labels, and the levels it reaches.
    let mut reached = BTreeSet::new();
    for bits in 0..64u8 {
        let on = |i: u8| bits >> i & 1 == 1;
        reached.insert(Level::from_count(u64::from(intact_count(&IntactChecks {
            object: on(0),
            hash: on(1),
            decrypts: on(2),
            schema: on(3),
            provenance: on(4),
            capture_path: on(5),
        }))));
    }
    let never: Vec<u64> = Level::ALL
        .iter()
        .filter(|l| !reached.contains(l))
        .map(|l| u64::from(l.value()))
        .collect();
    let level = spot.level(&h8[0])?;
    spot.at("the intact level no record's checks give").compare(
        out,
        &vec![u64::from(level.value())],
        &never,
    );
    let needs: Vec<bool> = lows.iter().map(|l| l.intact == level).collect();
    spot.at("which of the three pairs need that level").compare(
        out,
        &vec![true, false, false],
        &needs,
    );
    Ok(())
}

/// T8's sentence in section 2.3, as its seven values.
fn t8_sentence(d: &Documents) -> Read<Vec<String>> {
    let spot = Spot::new(CONTRACT, "section 2.3, T8");
    let part = section(CONTRACT, &d.contract, "### 2.3 Tests")?;
    let line = line_starting(&spot, part, "- **T8.**")?;
    spot.holes(
        line,
        "- **T8.** `scores.json`: {} {} scores {} and {} {} scores {}, and recall, which orders by tier first (design 7), puts the {} record first.",
    )
}

/// Sections 2.3 and 3.2: what T3, T7, T8 and T4 say the vectors hold.
fn contract_tests(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let part = section(CONTRACT, &d.contract, "### 2.3 Tests")?;

    let spot = Spot::new(CONTRACT, "section 2.3, T1");
    let line = line_starting(&spot, part, "- **T1.**")?;
    let h = spot.holes(
        line,
        "- **T1.** `levels.json` and `scores.json`: every one of the {} triples, its lowest level,",
    )?;
    spot.at("the triples")
        .compare(out, &spot.number(&h[0])?, &n(triples().len()));

    let spot = Spot::new(CONTRACT, "section 2.3, T3");
    let line = line_starting(&spot, part, "- **T3.**")?;
    let h = spot.holes(
        line,
        "- **T3.** `levels.json`: the products `\"{}\"`, `\"{}\"` and `\"{}\"`; counts {}, that is intact {}, linked {} and constraint {} with adaptation {}, give levels {} and `\"{}\"`; levels {} give `\"{}\"`.",
    )?;
    named_products(&spot, out, d, &h[..3])?;
    let counts = Counts {
        intact: spot.count(&h[4])?,
        linked: spot.count(&h[5])?,
        constraint: spot.count(&h[6])?,
        adaptation: spot.count(&h[7])?,
    };
    spot.at(format_args!("counts {} as its four counts", h[3]))
        .compare(
            out,
            &spot.list(&h[3])?,
            &vec![
                u64::from(counts.intact),
                u64::from(counts.linked),
                constraint_and_adaptation(&counts),
            ],
        );
    let l = levels(&counts);
    spot.at(format_args!("the levels and product of counts {}", h[3]))
        .compare(
            out,
            &(show(&spot.triple(&h[8])?), h[9].clone()),
            &(show(&l), product(&l).to_string()),
        );
    spot.at(format_args!("the product of levels {}", h[10]))
        .compare(out, &h[11], &product(&spot.triple(&h[10])?).to_string());

    let spot = Spot::new(CONTRACT, "section 2.3, T7");
    let line = line_starting(&spot, part, "- **T7.**")?;
    let h = spot.holes(
        line,
        "grade and score: {} {}, {} {}, {} {}; a session's first turn {} {} after the next prompt, then {} {}.",
    )?;
    let mut written = Vec::new();
    for pair in h.chunks(2) {
        written.push((pair[0].to_lowercase(), spot.number(&pair[1])?));
    }
    spot.at("design 5's example, its three moments and the first turn's two")
        .compare(out, &written, &example_code(d)?);

    case_t8(
        &Spot::new(CONTRACT, "section 2.3, T8"),
        out,
        &t8_sentence(d)?,
    )?;

    let spot = Spot::new(CONTRACT, "section 3.2, T4");
    let part = section(CONTRACT, &d.contract, "### 3.2 Tests")?;
    let line = line_starting(&spot, part, "- **T4.**")?;
    let h = spot.holes(
        line,
        "wherever it stands: {} are Collapsed; {} Thin; {} Established; {} Durable.",
    )?;
    for (list, name) in h.iter().zip(COUNTED) {
        for t in spot.triple_list(list)? {
            spot.at(format_args!("levels {}", show(&t))).compare(
                out,
                &name.to_lowercase(),
                &counted_grade(&t).name().to_string(),
            );
        }
    }
    Ok(())
}

/// Section 3.1: the grade each lowest level sets, the tally, and the tiers.
fn contract_counted(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let part = section(CONTRACT, &d.contract, "### 3.1 The rules")?;
    let spot = Spot::new(CONTRACT, "section 3.1, the counted grade");
    let line = line_starting(&spot, part, "- The lowest level sets the counted grade: ")?;
    let mut h = spot.holes(
        line,
        "- The lowest level sets the counted grade: {} Collapsed, {} Thin, {} Established, {} Durable (design 5;",
    )?;
    h.extend(spot.holes(
        line,
        "Over the {} triples: {} Collapsed, {} Thin, {} Established, {} Durable. The counted grade is never Disputed.",
    )?);
    let v: Vec<u64> = h.iter().map(|t| spot.number(t)).collect::<Read<_>>()?;
    counted(&spot, out, &v[..4], v[4], &v[5..]);
    if let Some(t) = triples()
        .iter()
        .find(|t| !COUNTED.contains(&capital(counted_grade(t)).as_str()))
    {
        out.push(format!(
            "{spot}: the document says the counted grade is never Disputed; the code gives {} at {}",
            counted_grade(t).name(),
            show(t)
        ));
    }

    let spot = Spot::new(CONTRACT, "section 3.1, the order of the grades");
    let line = line_starting(&spot, part, "- Grades in DSS's order, lowest first: ")?;
    let h = spot.holes(
        line,
        "- Grades in DSS's order, lowest first: {}, {}, {}, {}, {}. One step down that order: {} to {}, {} to {}, {} to {}, {} to {}; {} stays.",
    )?;
    let mut named = Vec::new();
    for text in &h {
        named.push(spot.grade(text)?);
    }
    let name = |g: &Grade| g.name().to_string();
    spot.at("the grades, lowest first").compare(
        out,
        &named[..5].iter().map(name).collect::<Vec<_>>(),
        &Grade::ALL.iter().map(name).collect(),
    );
    // Each step named, then the grade that stays, as a step to itself.
    let mut steps: Vec<(String, String)> = named[5..13]
        .chunks(2)
        .map(|pair| (name(&pair[0]), name(&pair[1])))
        .collect();
    steps.push((name(&named[13]), name(&named[13])));
    let code: Vec<(String, String)> = Grade::ALL
        .iter()
        .rev()
        .map(|g| (name(g), name(&g.step_down())))
        .collect();
    spot.at("one step down from each grade, highest first")
        .compare(out, &steps, &code);

    let spot = Spot::new(CONTRACT, "section 3.1, the recall tier");
    let line = line_starting(&spot, part, "- The recall tier: ")?;
    let h = spot.holes(
        line,
        "- The recall tier: Collapsed {}, Thin {}, Disputed {}, Established {}, Durable {} (design 5;",
    )?;
    tiers(&spot, out, &h)
}

/// A grade's name with its capital, as prose writes it.
fn capital(g: Grade) -> String {
    let name = g.name();
    name[..1].to_uppercase() + &name[1..]
}

/// The first case table: the rows whose cells state numbers.
fn contract_cases(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(CONTRACT, "the first case table");
    let part = section(
        CONTRACT,
        &d.contract,
        "### Levels, values and the counted grade",
    )?;
    let (_, rows) = table(&spot, part, "Case")?;
    let cell = |id: &str| value(&spot, &rows, id);
    case_t1(
        &spot.at("T1"),
        out,
        cell("T1")?,
        "All {} triples: grades {}, {}, {} and {}, {} products and the {} scores ({})",
    )?;
    case_t3(&spot.at("T3"), out, cell("T3")?, d)?;
    let at = spot.at("T6");
    let h = at.cell(
        cell("T6")?,
        "Constraint-and-adaptation: {} gives {}; {} level {}; {} level {}",
    )?;
    case_t6(&at, out, &h)?;
    case_t7(&spot.at("T7"), out, cell("T7")?, d)?;
    let at = spot.at("T8");
    let h = at.cell(cell("T8")?, T8_ROW)?;
    case_t8(&at, out, &h)
}

const T8_ROW: &str = "{} {} scores {} and {} {} scores {}, yet recall puts the {} record first";

/// T7's row: the example's three scores and the first turn's two.
fn case_t7(spot: &Spot, out: &mut Vec<String>, cell: &str, d: &Documents) -> Read<()> {
    let h = spot.cell(
        cell,
        "Design 5's example: {} {}, {} {}, {} {}; a first turn at {}, then {}",
    )?;
    let code = example_code(d)?;
    let mut written = Vec::new();
    for pair in h[..6].chunks(2) {
        written.push((pair[0].to_lowercase(), spot.number(&pair[1])?));
    }
    spot.at("the three moments")
        .compare(out, &written, &code[..3].to_vec());
    spot.at("the first turn").compare(
        out,
        &vec![spot.number(&h[6])?, spot.number(&h[7])?],
        &code[3..].iter().map(|c| c.1).collect(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// docs/foundation.md

/// Section 3.3's table for this crate.
fn foundation_table(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(FOUNDATION, "section 3.3, the `pneuma-grade` table");
    let part = section(FOUNDATION, &d.foundation, "#### `pneuma-grade` (F2)")?;
    let (_, rows) = table(&spot, part, "Item")?;

    let at = spot.at("Bands");
    let h = at.cell(
        value(&at, &rows, "Bands (count v)")?,
        "{} gives level {}; {}-{} give {}; {}-{} give {}; {} or more give {}",
    )?;
    let v: Vec<u64> = h.iter().map(|t| at.number(t)).collect::<Read<_>>()?;
    bands(
        &at,
        out,
        &[
            (v[1], band(v[0], Some(v[0]))),
            (v[4], band(v[2], Some(v[3]))),
            (v[7], band(v[5], Some(v[6]))),
            (v[9], band(v[8], None)),
        ],
    )?;

    let at = spot.at("Exact values");
    let h = at.cell(
        value(&at, &rows, "Exact values")?,
        "level L is L/{}; the stored product is l1·l2·l3/{} in lowest terms, written `\"n/d\"`; {} distinct values over {} triples",
    )?;
    fractions(&at, out, at.number(&h[0])?, at.number(&h[1])?);
    at.at("the distinct products")
        .compare(out, &at.number(&h[2])?, &n(products().len()));
    at.at("the triples")
        .compare(out, &at.number(&h[3])?, &n(triples().len()));

    // The third factor's name is not read: only its place and its numbers.
    let at = spot.at("Display values");
    let parts: Vec<&str> = value(&at, &rows, "Display values")?.split("; ").collect();
    let bad = || at.expected("`intact (...); linked (...); <the third factor> (...)`");
    if parts.len() != FACTORS.len() {
        return Err(bad());
    }
    for (i, part) in parts.iter().enumerate() {
        let (name, values) = part.split_once(' ').ok_or_else(bad)?;
        if i < 2 && name != FACTORS[i] {
            return Err(bad());
        }
        at.at(FACTORS[i])
            .compare(out, &at.list(values)?, &by_level(i));
    }

    let at = spot.at("Score");
    let h = at.cell(
        value(&at, &rows, "Score")?,
        "the product of display values; shown only, never read by a rule or sort; the full score, {}, only at levels {}",
    )?;
    at.at("the full score")
        .compare(out, &at.number(&h[0])?, &u64::from(display::FULL_SCORE));
    at.at("the triples at the full score").compare(
        out,
        &vec![show(&at.triple(&h[1])?)],
        &full_at(),
    );

    let at = spot.at("Counted grade");
    let h = at.cell(
        value(&at, &rows, "Counted grade")?,
        "the lowest level: {} Collapsed, {} Thin, {} Established, {} Durable; over {} triples, {}, {}, {} and {}",
    )?;
    let v: Vec<u64> = h.iter().map(|t| at.number(t)).collect::<Read<_>>()?;
    counted(&at, out, &v[..4], v[4], &v[5..]);

    let at = spot.at("Recall tier");
    let h = at.cell(
        value(&at, &rows, "Recall tier")?,
        "Collapsed {}; Thin {}; Disputed {}; Established {}; Durable {}",
    )?;
    tiers(&at, out, &h)?;

    // The row of the third factor's count is found by where it stands,
    // after the counted grade's; the names it gives the factor and its
    // halves are not read.
    let at = spot.at("the count of the third factor");
    let after = rows.iter().position(|r| r[0] == "Counted grade");
    let row = after
        .and_then(|i| rows.get(i + 1))
        .filter(|r| r[0].ends_with(" count") && r.len() > 1)
        .ok_or_else(|| at.expected("a row for its count after the row `Counted grade`"))?;
    let h = at.cell(&row[1], "{} + {} when both are at least {}, else {}")?;
    count_rule(&at, out, at.number(&h[2])?, at.number(&h[3])?);

    let at = spot.at("Period");
    let h = at.cell(
        value(&at, &rows, "Period")?,
        "{} s of `received_at`, never a client's time",
    )?;
    at.at("the period in seconds")
        .compare(out, &at.grouped(&h[0])?, &period_secs());

    let at = spot.at("Windows");
    let h = at.cell(
        value(&at, &rows, "Windows")?,
        "Thin rolls off at age {} or more; Disputed expires at age {} or more; a fade tick at each age {}, {}, {}, … when Established as that period starts; faded at {} ticks; Durable holds",
    )?;
    let v: Vec<u64> = h.iter().map(|t| at.number(t)).collect::<Read<_>>()?;
    at.at("the age Thin rolls off at").compare(
        out,
        &or_never(Some(v[0])),
        &or_never(out_at(Grade::Thin)),
    );
    at.at("the age Disputed expires at").compare(
        out,
        &or_never(Some(v[1])),
        &or_never(out_at(Grade::Disputed)),
    );
    at.at("the first ages with a fade tick")
        .compare(out, &v[2..5].to_vec(), &tick_ages(3));
    at.at("the fade ticks it is faded at").compare(
        out,
        &or_never(Some(v[5])),
        &or_never(out_at(Grade::Established).map(|age| ticks_at(Grade::Established, age))),
    );
    at.at("whether Durable is out of recall at any age")
        .compare(out, &None, &out_at(Grade::Durable));

    let at = spot.at("Demotion");
    let h = at.cell(
        value(&at, &rows, "Demotion")?,
        "one step in all, however many supersessions stand: {}, {}, {}, {}, {} ({} stays)",
    )?;
    order_down(&at, out, &h[..5])?;
    let stays: Vec<String> = Grade::ALL
        .iter()
        .filter(|g| g.step_down() == **g)
        .map(|g| g.name().to_string())
        .collect();
    at.at("the grade a step leaves as it is").compare(
        out,
        &vec![at.grade(&h[5])?.name().to_string()],
        &stays,
    );

    let at = spot.at("Model-written cap");
    let h = at.cell(
        value(&at, &rows, "Model-written cap")?,
        "at most {} until an item is counted after write",
    )?;
    let cap = Standing {
        cap: true,
        ..Standing::default()
    };
    let highest = triples()
        .iter()
        .filter_map(|t| Grade::from_name(&final_name(t, &cap)))
        .max()
        .map(|g| g.name().to_string());
    at.at("the highest grade of a capped record").compare(
        out,
        &Some(at.grade(&h[0])?.name().to_string()),
        &highest,
    );
    Ok(())
}

/// Section 5.3's case table: the rows whose cells state numbers. T6's
/// label, the third factor's name, is not read.
fn foundation_cases(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(FOUNDATION, "section 5.3's case table");
    let part = section(FOUNDATION, &d.foundation, "### 5.3 `pneuma-grade`")?;
    let (_, rows) = table(&spot, part, "Case")?;
    let cell = |id: &str| value(&spot, &rows, id);
    case_t1(
        &spot.at("T1"),
        out,
        cell("T1")?,
        "All {} triples: grades {} / {} / {} / {}, {} products, and the {} possible scores ({})",
    )?;
    case_t3(&spot.at("T3"), out, cell("T3")?, d)?;
    let at = spot.at("T6");
    let h = at.cell(
        cell("T6")?,
        "{}: {} gives {}; {} gives level {}; {} gives level {}",
    )?;
    case_t6(&at, out, &h[1..])?;
    case_t7(&spot.at("T7"), out, cell("T7")?, d)?;
    let at = spot.at("T8");
    let h = at.cell(cell("T8")?, T8_ROW)?;
    case_t8(&at, out, &h)?;

    let spot = Spot::new(FOUNDATION, "section 5.3, the reading checks");
    let line = line_starting(&spot, part, "Reading checks ride along: ")?;
    let h = spot.holes(
        line,
        "Reading checks ride along: a capped {} record can be marked {}; intact is {}; the linked count",
    )?;
    let (counted, marked) = (spot.grade(&h[0])?, spot.grade(&h[1])?);
    let both_set = Standing {
        cap: true,
        disputed: true,
        ..Standing::default()
    };
    let code = match final_grade(counted, &both_set) {
        Ok(g) => g.grade.name().to_string(),
        Err(e) => e.code().to_string(),
    };
    spot.at(format_args!(
        "the grade of a capped {} record with the mark",
        counted.name()
    ))
    .compare(out, &marked.name().to_string(), &code);
    spot.at("the intact counts").compare(
        out,
        &spot.list(&h[2])?,
        &intact_counts().into_iter().collect(),
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// development/INITIATION.md

/// "1 or 2 items give level 1, 3 to 5 level 2, and 6 or more level 3."
fn initiation_bands(d: &Documents, out: &mut Vec<String>) -> Read<()> {
    let spot = Spot::new(INITIATION, "\"Aim for the full score\"");
    let part = section(INITIATION, &d.initiation, "### Aim for the full score")?;
    let line = line_holding(&spot, part, "Each counts items; ")?;
    let h = spot.holes(
        line,
        "Each counts items; {} or {} items give level {}, {} to {} level {}, and {} or more level {}.",
    )?;
    let v: Vec<u64> = h.iter().map(|t| spot.number(t)).collect::<Read<_>>()?;
    bands(
        &spot,
        out,
        &[
            (v[2], band(v[0], Some(v[1]))),
            (v[5], band(v[3], Some(v[4]))),
            (v[7], band(v[6], None)),
        ],
    )
}

// ---------------------------------------------------------------------------

/// One part of one document: it adds a problem for each written number
/// that is not the crate's, and gives the problem of what it could not read.
type Check = fn(&Documents, &mut Vec<String>) -> Read<()>;

/// Every problem: each written number that is not the crate's, and each
/// table or sentence that is not where it is expected, said once however
/// many checks looked for it.
fn problems(d: &Documents) -> Vec<String> {
    let checks: [Check; 15] = [
        design_levels,
        design_full_score,
        design_grades,
        design_needs,
        design_example,
        design_change,
        contract_bands,
        contract_rules,
        contract_relation,
        contract_tests,
        contract_counted,
        contract_cases,
        foundation_table,
        foundation_cases,
        initiation_bands,
    ];
    let mut out = Vec::new();
    for check in checks {
        if let Err(problem) = check(d, &mut out) {
            if !out.contains(&problem) {
                out.push(problem);
            }
        }
    }
    out
}

#[test]
fn the_documents_write_the_crates_numbers() {
    let found = problems(&Documents::read());
    assert!(found.is_empty(), "\n{}\n", found.join("\n"));
}

/// A mistake planted in a copy of one document: `old`, which the section
/// headed `within` holds once, becomes `new`, and `report` is every problem
/// then found, in order: each whole, or, where it is long, as far as the
/// words that say what is wrong. The copy has its table rows written one
/// way ([`tidy`]), so `old` writes a row with one space each side of a cell.
struct Plant {
    what: &'static str,
    doc: &'static str,
    within: &'static str,
    old: &'static str,
    new: &'static str,
    report: &'static [&'static str],
}

/// Each is a wrong number, or a table or sentence no longer where it is
/// read, with the report it was seen to give. A report that named another
/// place, or that came with a problem not listed here, fails.
const PLANTS: &[Plant] = &[
    // docs/design.md
    Plant {
        what: "the levels table: a display value",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 3-5 | 2 | 2/3 | 4, 4, 5 |",
        new: "| 3-5 | 2 | 2/3 | 4, 4, 6 |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`, row 3, display values: the document says [4, 4, 6]; the code gives [4, 4, 5]",
        ],
    },
    Plant {
        what: "the levels table: a band's upper count",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 3-5 | 2 | 2/3 |",
        new: "| 3-6 | 2 | 2/3 |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`, row 3, evidence count: the document says \"3-6\"; the code gives \"3-5\"",
        ],
    },
    Plant {
        what: "the levels table: a band's lower count",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 6 or more | 3 | 1 |",
        new: "| 7 or more | 3 | 1 |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`, row 4, evidence count: the document says \"7 or more\"; the code gives \"6 or more\"",
        ],
    },
    Plant {
        what: "the levels table: an exact value",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 1-2 | 1 | 1/3 |",
        new: "| 1-2 | 1 | 1/4 |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`, row 2, exact value: the document says \"1/4\"; the code gives \"1/3\"",
        ],
    },
    Plant {
        what: "the levels table: a level",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 1-2 | 1 | 1/3 |",
        new: "| 1-2 | 2 | 1/3 |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`, row 2, level: the document says 2; the code gives 1",
        ],
    },
    Plant {
        what: "the levels table: its header",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Evidence count v |",
        new: "| Evidence counts |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`: expected one table headed `Evidence count v`",
        ],
    },
    Plant {
        what: "the levels table: the order of its display values",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "Display: intact, linked, constraint-and-adaptation |",
        new: "Display: linked, intact, constraint-and-adaptation |",
        report: &[
            "docs/design.md, section 5, the table headed `Evidence count v`: expected a fourth column headed `Display: intact, linked, constraint-and-adaptation`",
        ],
    },
    Plant {
        what: "the full-score sentence: a display value",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "it is full (6 × 7 × 8) only",
        new: "it is full (6 × 7 × 9) only",
        report: &[
            "docs/design.md, section 5, the full-score sentence, the three display values: the document says [6, 7, 9]; the code gives [6, 7, 8]",
            "docs/design.md, section 5, the full-score sentence, the three multiplied: the document says 378; the code gives 336",
        ],
    },
    Plant {
        what: "the full-score sentence: the level",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "only when all three levels are 3.",
        new: "only when all three levels are 2.",
        report: &[
            "docs/design.md, section 5, the full-score sentence, the three display values: the document says [6, 7, 8]; the code gives [4, 4, 5]",
            "docs/design.md, section 5, the full-score sentence, the triples whose score is full: the document says [\"(2, 2, 2)\"]; the code gives [\"(3, 3, 3)\"]",
        ],
    },
    Plant {
        what: "the full-score sentence: its wording",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "it is full (6 × 7 × 8) only",
        new: "it is whole (6 × 7 × 8) only",
        report: &[
            "docs/design.md, section 5, the full-score sentence: expected one line that holds `it is full (`",
        ],
    },
    Plant {
        what: "the grades table: a lowest level",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 2 | Established | 2 |",
        new: "| 1 | Established | 2 |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, grade: the document says [\"established\"]; the code gives [\"thin\"]",
        ],
    },
    Plant {
        what: "the grades table: a recall tier",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 2 | Established | 2 |",
        new: "| 2 | Established | 3 |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, recall tier: the document says \"3\"; the code gives \"2\"",
        ],
    },
    Plant {
        what: "the grades table: the marked grade's tier",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Disputed | 1 |",
        new: "| Disputed | 2 |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 3, recall tier: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "the example: the first score",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Thin, 48 |",
        new: "| Thin, 40 |",
        report: &[
            "docs/design.md, section 5, the example, row 1, grade and score: the document says (\"thin\", \"40\"); the code gives (\"thin\", \"48\")",
        ],
    },
    Plant {
        what: "the example: the second score",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Established, 120 |",
        new: "| Established, 125 |",
        report: &[
            "docs/design.md, section 5, the example, row 2, grade and score: the document says (\"established\", \"125\"); the code gives (\"established\", \"120\")",
        ],
    },
    Plant {
        what: "the example: a display value",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 6: 6 | 3: 4 | 1 + 2: 5 |",
        new: "| 6: 6 | 3: 4 | 1 + 2: 4 |",
        report: &[
            "docs/design.md, section 5, the example, row 2, display values: the document says [6, 4, 4]; the code gives [6, 4, 5]",
        ],
    },
    Plant {
        what: "the example: a count",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 6: 6 | 6: 7 | 4 + 5: 8 |",
        new: "| 6: 6 | 5: 7 | 4 + 5: 8 |",
        report: &[
            "docs/design.md, section 5, the example, row 3, display values: the document says [6, 7, 8]; the code gives [6, 4, 8]",
            "docs/design.md, section 5, the example, row 3, grade and score: the document says (\"durable\", \"full score\"); the code gives (\"established\", \"192\")",
            "docs/contracts/grades.md, section 2.3, T7, design 5's example, its three moments and the first turn's two: the document says [(\"thin\", 48), (\"established\", 120), (\"durable\", 336), (\"thin\", 60), (\"established\", 192)]; the code gives",
            "docs/contracts/grades.md, the first case table, T7, the three moments: the document says [(\"thin\", 48), (\"established\", 120), (\"durable\", 336)]; the code gives",
            "docs/foundation.md, section 5.3's case table, T7, the three moments: the document says [(\"thin\", 48), (\"established\", 120), (\"durable\", 336)]; the code gives",
        ],
    },
    Plant {
        what: "the example: the grade at the full score",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Durable, full score |",
        new: "| Established, full score |",
        report: &[
            "docs/design.md, section 5, the example, row 3, grade and score: the document says (\"established\", \"full score\"); the code gives (\"durable\", \"full score\")",
        ],
    },
    Plant {
        what: "the first turn: its first score",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "is thin (60) after",
        new: "is thin (61) after",
        report: &[
            "docs/design.md, section 5, the first turn's sentence, after the next prompt: the document says (\"thin\", 61); the code gives (\"thin\", 60)",
        ],
    },
    Plant {
        what: "the first turn: its second score",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "established (192) after",
        new: "established (190) after",
        report: &[
            "docs/design.md, section 5, the first turn's sentence, after the three quoting turns: the document says (\"established\", 190); the code gives (\"established\", 192)",
        ],
    },
    Plant {
        what: "section 5: its heading",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "## 5. The grade\n",
        new: "## 5. Grades\n",
        report: &[
            "docs/design.md: expected one section headed `## 5. The grade`",
        ],
    },
    Plant {
        what: "the grades table: the days in which Thin rolls off",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "within 4 days of its write",
        new: "within 5 days of its write",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 2, over time, the days it rolls off within: the document says \"5\"; the code gives \"4\"",
        ],
    },
    Plant {
        what: "the grades table: the age at which Thin rolls off",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "Rolls off once one period old",
        new: "Rolls off once two period old",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 2, over time, the periods old it rolls off at: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "the grades table: the last day Disputed expires",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "4 to 8 days after its write",
        new: "4 to 9 days after its write",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 3, over time, the days after its write it leaves recall: the document says (\"4\", \"9\"); the code gives (\"4\", \"8\")",
        ],
    },
    Plant {
        what: "the grades table: the first day Disputed expires",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "4 to 8 days after its write",
        new: "5 to 8 days after its write",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 3, over time, the days after its write it leaves recall: the document says (\"5\", \"8\"); the code gives (\"4\", \"8\")",
        ],
    },
    Plant {
        what: "the grades table: the age Disputed is over when it expires",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "Expires once over one period old",
        new: "Expires once over two period old",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 3, over time, the periods old it expires over: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "the grades table: the last day Established leaves recall",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "80 to 84 days after its write",
        new: "80 to 85 days after its write",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, over time, the days after its write it leaves recall: the document says (\"80\", \"85\"); the code gives (\"80\", \"84\")",
        ],
    },
    Plant {
        what: "the grades table: the first day Established leaves recall",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "80 to 84 days after its write",
        new: "81 to 84 days after its write",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, over time, the days after its write it leaves recall: the document says (\"81\", \"84\"); the code gives (\"80\", \"84\")",
        ],
    },
    Plant {
        what: "the grades table: the fade tick's period",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "A fade tick every seventh period",
        new: "A fade tick every sixth period",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, over time, the periods between fade ticks: the document says \"6\"; the code gives \"7\"",
        ],
    },
    Plant {
        what: "the grades table: the ticks that fade",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "leaves recall after three (proposed), 80",
        new: "leaves recall after four (proposed), 80",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 4, over time, the fade ticks it leaves recall after: the document says \"4\"; the code gives \"3\"",
        ],
    },
    Plant {
        what: "the grades table: what age does to Durable",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 3 | Durable | 3 | Holds |",
        new: "| 3 | Durable | 3 | Waits for new evidence |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 5, over time: the document says \"never in recall\"; the code gives \"in recall at every age\"",
        ],
    },
    Plant {
        what: "the grades table: what age does to Collapsed",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "never recalled | Waits for new evidence |",
        new: "never recalled | Holds |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 1, over time: the document says \"in recall at every age\"; the code gives \"never in recall\"",
        ],
    },
    Plant {
        what: "the grades table: the wording of a cell of \"Over time\"",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| 3 | Durable | 3 | Holds |",
        new: "| 3 | Durable | 3 | Stays |",
        report: &[
            "docs/design.md, section 5, the table headed `Lowest level`, row 5, over time: expected `Waits for new evidence` or `Holds`",
        ],
    },
    Plant {
        what: "the factor table: the linked items level 3 needs",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "once per pair | Six |",
        new: "once per pair | Five |",
        report: &[
            "docs/design.md, section 5, the table headed `Factor`, Linked, the least count of level 3: the document says \"5\"; the code gives \"6\"",
        ],
    },
    Plant {
        what: "the factor table: the intact items level 3 needs",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "schema valid | All six |",
        new: "schema valid | All five |",
        report: &[
            "docs/design.md, section 5, the table headed `Factor`, Intact, the least count of level 3: the document says \"5\"; the code gives \"6\"",
            "docs/design.md, section 5, the table headed `Factor`, Intact, every item intact can have: the document says \"5\"; the code gives \"6\"",
        ],
    },
    Plant {
        what: "the factor table: the third factor's items level 3 needs",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Six, one per half at least |",
        new: "| Five, one per half at least |",
        report: &[
            "docs/design.md, section 5, the table headed `Factor`, Constraint-and-adaptation, the least count of level 3: the document says \"5\"; the code gives \"6\"",
        ],
    },
    Plant {
        what: "the factor table: the items each half needs",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Six, one per half at least |",
        new: "| Six, two per half at least |",
        report: &[
            "docs/design.md, section 5, the table headed `Factor`, Constraint-and-adaptation, the least each half must have: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "the factor table: its header",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "| Level 3 needs |",
        new: "| The top level needs |",
        report: &[
            "docs/design.md, section 5, the table headed `Factor`: expected a cell that reads `Level {} needs`, each {} a value, not `The top level needs`",
        ],
    },
    Plant {
        what: "the example: the days in which a thin record rolls off",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "Without one it rolls off within four days;",
        new: "Without one it rolls off within five days;",
        report: &[
            "docs/design.md, section 5, the example without a next prompt, the days it rolls off within: the document says \"5\"; the code gives \"4\"",
        ],
    },
    Plant {
        what: "the decay item: the period's seconds",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "a period is 345,600 seconds",
        new: "a period is 345,601 seconds",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the period in seconds: the document says 345601; the code gives 345600",
        ],
    },
    Plant {
        what: "the decay item: the period's days",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "seconds, four days, as in DSS",
        new: "seconds, five days, as in DSS",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the period in days: the document says \"5\"; the code gives \"4\"",
        ],
    },
    Plant {
        what: "the decay item: the seconds a period's number divides by",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "divided by 345,600 and rounded down",
        new: "divided by 345,601 and rounded down",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the seconds a time is divided by: the document says 345601; the code gives 345600",
        ],
    },
    Plant {
        what: "the decay item: the age at which Thin rolls off",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "Thin records roll off at age 1 and",
        new: "Thin records roll off at age 2 and",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the age Thin rolls off at: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "the decay item: the age at which Disputed expires",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "disputed ones expire at age 2 (",
        new: "disputed ones expire at age 3 (",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the age Disputed expires at: the document says \"3\"; the code gives \"2\"",
        ],
    },
    Plant {
        what: "the decay item: the fade tick's multiple",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "at each age that is a multiple of 7,",
        new: "at each age that is a multiple of 8,",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the first ages with a fade tick: the document says [8, 16, 24]; the code gives [7, 14, 21]",
        ],
    },
    Plant {
        what: "the decay item: the ticks that fade",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "and leaves recall after three (proposed).",
        new: "and leaves recall after four (proposed).",
        report: &[
            "docs/design.md, section 5, \"Change over time\", decay, the fade ticks it leaves recall after: the document says \"4\"; the code gives \"3\"",
        ],
    },
    Plant {
        what: "the demotion item: the order",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "durable, established, disputed, thin, collapsed",
        new: "durable, established, thin, disputed, collapsed",
        report: &[
            "docs/design.md, section 5, \"Change over time\", demotion, the grades, each one step down from the one before: the document says [\"durable\", \"established\", \"thin\", \"disputed\", \"collapsed\"]; the code gives [\"durable\", \"established\", \"disputed\", \"thin\", \"collapsed\"]",
        ],
    },
    Plant {
        what: "the demotion item: its wording",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "drops its target one grade in DSS's order:",
        new: "drops its target a grade in DSS's order:",
        report: &[
            "docs/design.md, section 5, \"Change over time\", demotion: expected a sentence that reads `drops its target one grade in DSS's order: {}, {}, {}, {}, {}. The record stays intact`, each {} a value",
        ],
    },
    Plant {
        what: "a record that turns thin: the age",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "turns thin at age 1 or more",
        new: "turns thin at age 2 or more",
        report: &[
            "docs/design.md, section 5, the record that turns thin, the age Thin rolls off at: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "a demoted record: the age an established one is over",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "or an established one over one period old,",
        new: "or an established one over two period old,",
        report: &[
            "docs/design.md, section 5, the record that turns thin, the periods old an established record one step down is out of recall over: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "a contradiction: the grade it marks",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "makes a thin target disputed",
        new: "makes a established target disputed",
        report: &[
            "docs/design.md, section 5, the record a contradiction marks, the grade it marks, and the grade it gives: the document says [(\"established\", \"disputed\")]; the code gives [(\"thin\", \"disputed\")]",
        ],
    },
    Plant {
        what: "a contradiction: the grade it gives",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "makes a thin target disputed",
        new: "makes a thin target collapsed",
        report: &[
            "docs/design.md, section 5, the record a contradiction marks, the grade it marks, and the grade it gives: the document says [(\"thin\", \"collapsed\")]; the code gives [(\"thin\", \"disputed\")]",
        ],
    },
    Plant {
        what: "a contradiction: the lowest level it marks",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "a record whose lowest level is 1.",
        new: "a record whose lowest level is 2.",
        report: &[
            "docs/design.md, section 5, the record a contradiction marks, the lowest level of the records it marks: the document says [2]; the code gives [1]",
        ],
    },
    Plant {
        what: "one copy beside one constraint item: the count",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "gives constraint-and-adaptation 2, level 1,",
        new: "gives constraint-and-adaptation 3, level 1,",
        report: &[
            "docs/design.md, section 5, a model-written record's standing, the count: the document says 3; the code gives 2",
        ],
    },
    Plant {
        what: "one copy beside one constraint item: the level",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "gives constraint-and-adaptation 2, level 1,",
        new: "gives constraint-and-adaptation 2, level 2,",
        report: &[
            "docs/design.md, section 5, a model-written record's standing, its level: the document says 2; the code gives 1",
        ],
    },
    Plant {
        what: "one copy beside one constraint item: the acts it takes",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "so it takes two such acts",
        new: "so it takes three such acts",
        report: &[
            "docs/design.md, section 5, a model-written record's standing, the acts that give the level a standing needs: the document says \"3\"; the code gives \"2\"",
        ],
    },
    Plant {
        what: "one copy beside one constraint item: the copies",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "One copy beside one constraint item",
        new: "Two copy beside one constraint item",
        report: &[
            "docs/design.md, section 5, a model-written record's standing, the count: the document says 2; the code gives 3",
            "docs/design.md, section 5, a model-written record's standing, its level: the document says 1; the code gives 2",
        ],
    },
    Plant {
        what: "a model-written record's standing: the link items",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "It also needs three link items:",
        new: "It also needs four link items:",
        report: &[
            "docs/design.md, section 5, a model-written record's standing, the link items that give that level: the document says \"4\"; the code gives \"3\"",
        ],
    },
    Plant {
        what: "the score's sentence: the words the contract quotes",
        doc: DESIGN,
        within: "## 5. The grade",
        old: "is shown only and never sets a grade or order;",
        new: "is shown only;",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product: the document quotes design 5 as \"never sets a grade or order\"; section 5 of docs/design.md does not hold those words",
        ],
    },
    // docs/contracts/grades.md
    Plant {
        what: "section 1.3: a band's upper count",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "2 for 3 to 5; 3 for 6 or more (design",
        new: "2 for 3 to 6; 3 for 6 or more (design",
        report: &[
            "docs/contracts/grades.md, section 1.3, the counts of level 2: the document says \"3-6\"; the code gives \"3-5\"",
        ],
    },
    Plant {
        what: "section 1.3: a band's lower count",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "2 for 3 to 5; 3 for 6 or more (design",
        new: "2 for 3 to 5; 3 for 7 or more (design",
        report: &[
            "docs/contracts/grades.md, section 1.3, the counts of level 3: the document says \"7 or more\"; the code gives \"6 or more\"",
        ],
    },
    Plant {
        what: "section 1.3: its wording",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "A count's level is 0 for 0;",
        new: "A count has level 0 for 0;",
        report: &[
            "docs/contracts/grades.md, section 1.3: expected one line that starts `A count's level is `",
        ],
    },
    Plant {
        what: "section 2.1: a level's denominator",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "- Level L has the exact value L/3.",
        new: "- Level L has the exact value L/4.",
        report: &[
            "docs/contracts/grades.md, section 2.1, the exact values and the product, each level's exact value: the document says [\"0/1\", \"1/4\", \"1/2\", \"3/4\"]; the code gives [\"0/1\", \"1/3\", \"2/3\", \"1/1\"]",
        ],
    },
    Plant {
        what: "section 2.1: the product's denominator",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "The stored product is l1·l2·l3/27 in lowest terms",
        new: "The stored product is l1·l2·l3/9 in lowest terms",
        report: &[
            "docs/contracts/grades.md, section 2.1, the exact values and the product, the stored product at (1, 1, 1): the document says \"1/9\"; the code gives \"1/27\"",
        ],
    },
    Plant {
        what: "section 2.1: a named product",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "`\"1/27\"` at (1, 1, 1), `\"1/1\"`",
        new: "`\"1/27\"` at (1, 1, 2), `\"1/1\"`",
        report: &[
            "docs/contracts/grades.md, section 2.1, the exact values and the product, the stored product at (1, 1, 2): the document says \"1/27\"; the code gives \"2/27\"",
            "docs/contracts/grades.md, section 2.3, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"1/27\"]; the code gives [\"0/1\", \"1/1\", \"2/27\"]",
            "docs/contracts/grades.md, the first case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"1/27\"]; the code gives [\"0/1\", \"1/1\", \"2/27\"]",
            "docs/foundation.md, section 5.3's case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"1/27\"]; the code gives [\"0/1\", \"1/1\", \"2/27\"]",
        ],
    },
    Plant {
        what: "section 2.1: the distinct products",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "there are 11 distinct products",
        new: "there are 12 distinct products",
        report: &[
            "docs/contracts/grades.md, section 2.1, the exact values and the product, the distinct products: the document says 12; the code gives 11",
        ],
    },
    Plant {
        what: "section 2.1: a display value",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "linked (0, 2, 4, 7), constraint-and-adaptation (0, 2, 5, 8), by level.",
        new: "linked (0, 2, 4, 6), constraint-and-adaptation (0, 2, 5, 8), by level.",
        report: &[
            "docs/contracts/grades.md, section 2.1, the display values, linked: the document says [0, 2, 4, 6]; the code gives [0, 2, 4, 7]",
        ],
    },
    Plant {
        what: "section 2.1: the number of scores",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "it takes 24 values",
        new: "it takes 25 values",
        report: &[
            "docs/contracts/grades.md, section 2.1, the score, the number of scores: the document says 25; the code gives 24",
        ],
    },
    Plant {
        what: "section 2.1: the full score",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "6 × 7 × 8 = 336, only at (3, 3, 3)",
        new: "6 × 7 × 8 = 335, only at (3, 3, 3)",
        report: &[
            "docs/contracts/grades.md, section 2.1, the score, the full score: the document says 335; the code gives 336",
        ],
    },
    Plant {
        what: "section 2.1: where the score is full",
        doc: CONTRACT,
        within: "### 2.1 The rules",
        old: "6 × 7 × 8 = 336, only at (3, 3, 3)",
        new: "6 × 7 × 8 = 336, only at (3, 3, 2)",
        report: &[
            "docs/contracts/grades.md, section 2.1, the score, the three display values: the document says [6, 7, 8]; the code gives [6, 7, 5]",
            "docs/contracts/grades.md, section 2.1, the score, the triples at the full score: the document says [\"(3, 3, 2)\"]; the code gives [\"(3, 3, 3)\"]",
        ],
    },
    Plant {
        what: "section 2.2: the divisor",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "divided by 3 and rounded down",
        new: "divided by 4 and rounded down",
        report: &[
            "docs/contracts/grades.md, section 2.2, each display value from its top value, intact by level: the document says [0, 1, 3, 4]; the code gives [0, 2, 4, 6]",
            "docs/contracts/grades.md, section 2.2, each display value from its top value, linked by level: the document says [0, 1, 3, 5]; the code gives [0, 2, 4, 7]",
            "docs/contracts/grades.md, section 2.2, each display value from its top value, constraint-and-adaptation by level: the document says [0, 2, 4, 6]; the code gives [0, 2, 5, 8]",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says that number is the three values of the rule before rounding, multiplied; the code gives",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says the score is the three values of the rule, each rounded down, multiplied; the code gives 8 at (1, 1, 1)",
        ],
    },
    Plant {
        what: "section 2.2: the third top value",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "The top values are 6, 7 and 8.",
        new: "The top values are 6, 7 and 9.",
        report: &[
            "docs/contracts/grades.md, section 2.2, each display value from its top value, the top values: the document says [6, 7, 9]; the code gives [6, 7, 8]",
            "docs/contracts/grades.md, section 2.2, each display value from its top value, constraint-and-adaptation by level: the document says [0, 3, 6, 9]; the code gives [0, 2, 5, 8]",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says that number is the three values of the rule before rounding, multiplied; the code gives",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says the score is the three values of the rule, each rounded down, multiplied; the code gives 8 at (1, 1, 1)",
        ],
    },
    Plant {
        what: "section 2.2: the first top value",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "The top values are 6, 7 and 8.",
        new: "The top values are 5, 7 and 8.",
        report: &[
            "docs/contracts/grades.md, section 2.2, each display value from its top value, the top values: the document says [5, 7, 8]; the code gives [6, 7, 8]",
            "docs/contracts/grades.md, section 2.2, each display value from its top value, intact by level: the document says [0, 1, 3, 5]; the code gives [0, 2, 4, 6]",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says that number is the three values of the rule before rounding, multiplied; the code gives",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says the score is the three values of the rule, each rounded down, multiplied; the code gives 8 at (1, 1, 1)",
        ],
    },
    Plant {
        what: "section 2.2: the second top value",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "The top values are 6, 7 and 8.",
        new: "The top values are 6, 8 and 8.",
        report: &[
            "docs/contracts/grades.md, section 2.2, each display value from its top value, the top values: the document says [6, 8, 8]; the code gives [6, 7, 8]",
            "docs/contracts/grades.md, section 2.2, each display value from its top value, linked by level: the document says [0, 2, 5, 8]; the code gives [0, 2, 4, 7]",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says that number is the three values of the rule before rounding, multiplied; the code gives",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product: the document says the score is the three values of the rule, each rounded down, multiplied; the code gives 16 at (1, 2, 1)",
        ],
    },
    Plant {
        what: "section 2.2: the full score",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "the full score, 336, times the stored product",
        new: "the full score, 335, times the stored product",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the full score: the document says 335; the code gives 336",
        ],
    },
    Plant {
        what: "section 2.2: the triples where the two are equal",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "equal at 40 of the 64 triples",
        new: "equal at 41 of the 64 triples",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the triples where the two are equal: the document says 41; the code gives 40",
        ],
    },
    Plant {
        what: "section 2.2: the triples",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "equal at 40 of the 64 triples",
        new: "equal at 40 of the 63 triples",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the triples: the document says 63; the code gives 64",
        ],
    },
    Plant {
        what: "section 2.2: the level that makes them equal",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "exactly where some level is 0 or linked",
        new: "exactly where some level is 1 or linked",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, where the two are equal: the document says exactly where some level is 1 or linked and constraint-and-adaptation are both 3; the code gives",
        ],
    },
    Plant {
        what: "section 2.2: the two levels that make them equal",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "are both 3; at the other 24",
        new: "are both 2; at the other 24",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, where the two are equal: the document says exactly where some level is 0 or linked and constraint-and-adaptation are both 2; the code gives",
        ],
    },
    Plant {
        what: "section 2.2: the triples where the score is lower",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "are both 3; at the other 24",
        new: "are both 3; at the other 23",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the triples where the score is lower: the document says 23; the code gives 24",
        ],
    },
    Plant {
        what: "section 2.2: the most the score is lower by",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "by 32 at most",
        new: "by 33 at most",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the most the score is lower by: the document says \"33\"; the code gives \"32\"",
        ],
    },
    Plant {
        what: "section 2.2: where it is lower by the most",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "at (3, 2, 3): 192 against 224",
        new: "at (3, 2, 2): 192 against 224",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, where the score is lower by the most: the document says [\"(3, 2, 2)\"]; the code gives [\"(3, 2, 3)\"]",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the score at (3, 2, 2): the document says 192; the code gives 120",
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the full score times the stored product at (3, 2, 2): the document says \"224\"; the code gives \"448/3\"",
        ],
    },
    Plant {
        what: "section 2.2: the score there",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "at (3, 2, 3): 192 against 224",
        new: "at (3, 2, 3): 193 against 224",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the score at (3, 2, 3): the document says 193; the code gives 192",
        ],
    },
    Plant {
        what: "section 2.2: the scaled product there",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "at (3, 2, 3): 192 against 224",
        new: "at (3, 2, 3): 192 against 225",
        report: &[
            "docs/contracts/grades.md, section 2.2, the score against the full score times the stored product, the full score times the stored product at (3, 2, 3): the document says \"225\"; the code gives \"224\"",
        ],
    },
    Plant {
        what: "section 2.2: the higher grade's score",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "with score 80 and product `\"8/27\"`",
        new: "with score 81 and product `\"8/27\"`",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (2, 2, 2): the document says (\"established\", 81, \"8/27\"); the code gives (\"established\", 80, \"8/27\")",
        ],
    },
    Plant {
        what: "section 2.2: the higher grade's product",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "with score 80 and product `\"8/27\"`",
        new: "with score 80 and product `\"7/27\"`",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (2, 2, 2): the document says (\"established\", 80, \"7/27\"); the code gives (\"established\", 80, \"8/27\")",
        ],
    },
    Plant {
        what: "section 2.2: the higher grade's triple",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "Established (2, 2, 2), with score 80",
        new: "Established (2, 2, 3), with score 80",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (2, 2, 3): the document says (\"established\", 80, \"8/27\"); the code gives (\"established\", 128, \"4/9\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, the pairs where the higher grade has the lower of both: the document says [(\"(2, 2, 3)\", \"(1, 3, 3)\"), (\"(2, 2, 3)\", \"(3, 1, 3)\"), (\"(2, 2, 3)\", \"(3, 3, 1)\")]; the code gives",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, T8's pair: the document says T8 is the first pair, (2, 2, 3) against (1, 3, 3); section 2.3's T8 has (1, 3, 3) and (2, 2, 2)",
        ],
    },
    Plant {
        what: "section 2.2: the first triple of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "against Thin (1, 3, 3), (3, 1, 3) and (3, 3, 1), with",
        new: "against Thin (1, 3, 2), (3, 1, 3) and (3, 3, 1), with",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (1, 3, 2): the document says (\"thin\", 112, \"1/3\"); the code gives (\"thin\", 70, \"2/9\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, the pairs where the higher grade has the lower of both: the document says [(\"(2, 2, 2)\", \"(1, 3, 2)\"), (\"(2, 2, 2)\", \"(3, 1, 3)\"), (\"(2, 2, 2)\", \"(3, 3, 1)\")]; the code gives",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, T8's pair: the document says T8 is the first pair, (2, 2, 2) against (1, 3, 2); section 2.3's T8 has (1, 3, 3) and (2, 2, 2)",
        ],
    },
    Plant {
        what: "section 2.2: the third triple of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "against Thin (1, 3, 3), (3, 1, 3) and (3, 3, 1), with",
        new: "against Thin (1, 3, 3), (3, 1, 3) and (3, 2, 1), with",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 2, 1): the document says (\"thin\", 84, \"1/3\"); the code gives (\"thin\", 48, \"2/9\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, the pairs where the higher grade has the lower of both: the document says [(\"(2, 2, 2)\", \"(1, 3, 3)\"), (\"(2, 2, 2)\", \"(3, 1, 3)\"), (\"(2, 2, 2)\", \"(3, 2, 1)\")]; the code gives",
        ],
    },
    Plant {
        what: "section 2.2: the first score of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "with scores 112, 96 and 84 and product",
        new: "with scores 111, 96 and 84 and product",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (1, 3, 3): the document says (\"thin\", 111, \"1/3\"); the code gives (\"thin\", 112, \"1/3\")",
        ],
    },
    Plant {
        what: "section 2.2: the third score of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "with scores 112, 96 and 84 and product",
        new: "with scores 112, 96 and 85 and product",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 3, 1): the document says (\"thin\", 85, \"1/3\"); the code gives (\"thin\", 84, \"1/3\")",
        ],
    },
    Plant {
        what: "section 2.2: the second triple of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "against Thin (1, 3, 3), (3, 1, 3) and (3, 3, 1), with",
        new: "against Thin (1, 3, 3), (3, 1, 2) and (3, 3, 1), with",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 1, 2): the document says (\"thin\", 96, \"1/3\"); the code gives (\"thin\", 60, \"2/9\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, the pairs where the higher grade has the lower of both: the document says [(\"(2, 2, 2)\", \"(1, 3, 3)\"), (\"(2, 2, 2)\", \"(3, 1, 2)\"), (\"(2, 2, 2)\", \"(3, 3, 1)\")]; the code gives",
        ],
    },
    Plant {
        what: "section 2.2: a pair left out",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "against Thin (1, 3, 3), (3, 1, 3) and (3, 3, 1), with",
        new: "against Thin (1, 3, 3), (3, 1, 3) and (3, 1, 3), with",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 1, 3): the document says (\"thin\", 84, \"1/3\"); the code gives (\"thin\", 96, \"1/3\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, the pairs where the higher grade has the lower of both: the document says [(\"(2, 2, 2)\", \"(1, 3, 3)\"), (\"(2, 2, 2)\", \"(3, 1, 3)\"), (\"(2, 2, 2)\", \"(3, 1, 3)\")]; the code gives",
        ],
    },
    Plant {
        what: "section 2.2: the second score of the lower grade",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "with scores 112, 96 and 84 and product",
        new: "with scores 112, 97 and 84 and product",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 1, 3): the document says (\"thin\", 97, \"1/3\"); the code gives (\"thin\", 96, \"1/3\")",
        ],
    },
    Plant {
        what: "section 2.2: the lower grade's product",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "and 84 and product `\"1/3\"`",
        new: "and 84 and product `\"1/9\"`",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (1, 3, 3): the document says (\"thin\", 112, \"1/9\"); the code gives (\"thin\", 112, \"1/3\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 1, 3): the document says (\"thin\", 96, \"1/9\"); the code gives (\"thin\", 96, \"1/3\")",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, levels (3, 3, 1): the document says (\"thin\", 84, \"1/9\"); the code gives (\"thin\", 84, \"1/3\")",
        ],
    },
    Plant {
        what: "section 2.2: the intact level no record has",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "It needs intact at level 1, which",
        new: "It needs intact at level 2, which",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, T8's pair, the intact level no record's checks give: the document says [2]; the code gives [1]",
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product, T8's pair, which of the three pairs need that level: the document says [true, false, false]; the code gives [false, false, false]",
        ],
    },
    Plant {
        what: "section 2.2: its heading",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "### 2.2 The score beside the stored product",
        new: "### 2.2 The score and the stored product",
        report: &[
            "docs/contracts/grades.md: expected one section headed `### 2.2 The score beside the stored product`",
        ],
    },
    Plant {
        what: "section 2.2: a sentence's wording",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "- **Neither number is ordered like the grade.**",
        new: "- **Neither number orders like the grade.**",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product: expected one line that starts `- **Neither number is ordered like the grade.**`",
        ],
    },
    Plant {
        what: "T3: the levels of its counts",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "give levels (1, 2, 3) and `\"2/9\"`",
        new: "give levels (1, 2, 2) and `\"2/9\"`",
        report: &[
            "docs/contracts/grades.md, section 2.3, T3, the levels and product of counts (2, 4, 7): the document says (\"(1, 2, 2)\", \"2/9\"); the code gives (\"(1, 2, 3)\", \"2/9\")",
        ],
    },
    Plant {
        what: "T3: a product",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "give levels (1, 2, 3) and `\"2/9\"`; levels (1, 1, 2) give `\"2/27\"`.",
        new: "give levels (1, 2, 3) and `\"2/9\"`; levels (1, 1, 2) give `\"1/27\"`.",
        report: &[
            "docs/contracts/grades.md, section 2.3, T3, the product of levels (1, 1, 2): the document says \"1/27\"; the code gives \"2/27\"",
        ],
    },
    Plant {
        what: "T7: a score",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "a session's first turn Thin 60 after",
        new: "a session's first turn Thin 61 after",
        report: &[
            "docs/contracts/grades.md, section 2.3, T7, design 5's example, its three moments and the first turn's two: the document says [(\"thin\", 48), (\"established\", 120), (\"durable\", 336), (\"thin\", 61), (\"established\", 192)]; the code gives",
        ],
    },
    Plant {
        what: "T8: the first score",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 80, and recall",
        new: "Thin (1, 3, 3) scores 113 and Established (2, 2, 2) scores 80, and recall",
        report: &[
            "docs/contracts/grades.md, section 2.3, T8, levels (1, 3, 3): the document says (\"thin\", 113); the code gives (\"thin\", 112)",
        ],
    },
    Plant {
        what: "T8: the second score",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 80, and recall",
        new: "Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 81, and recall",
        report: &[
            "docs/contracts/grades.md, section 2.3, T8, levels (2, 2, 2): the document says (\"established\", 81); the code gives (\"established\", 80)",
        ],
    },
    Plant {
        what: "T8: the record recall puts first",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "(design 7), puts the Established record first.",
        new: "(design 7), puts the Thin record first.",
        report: &[
            "docs/contracts/grades.md, section 2.3, T8, the record recall puts first: the document says \"thin\"; the code gives \"established\"",
        ],
    },
    Plant {
        what: "section 3.1: a grade's lowest level",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "0 Collapsed, 1 Thin, 2 Established, 3 Durable (design 5;",
        new: "0 Collapsed, 1 Thin, 1 Established, 3 Durable (design 5;",
        report: &[
            "docs/contracts/grades.md, section 3.1, the counted grade, the lowest level of Collapsed, Thin, Established and Durable: the document says [\"0\", \"1\", \"1\", \"3\"]; the code gives [\"0\", \"1\", \"2\", \"3\"]",
        ],
    },
    Plant {
        what: "section 3.1: the tally",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "37 Collapsed, 19 Thin, 7 Established, 1 Durable.",
        new: "36 Collapsed, 20 Thin, 7 Established, 1 Durable.",
        report: &[
            "docs/contracts/grades.md, section 3.1, the counted grade, the triples of Collapsed, Thin, Established and Durable: the document says [36, 20, 7, 1]; the code gives [37, 19, 7, 1]",
        ],
    },
    Plant {
        what: "section 3.1: a recall tier",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "Established 2, Durable 3 (design 5;",
        new: "Established 3, Durable 3 (design 5;",
        report: &[
            "docs/contracts/grades.md, section 3.1, the recall tier, the tiers of Collapsed, Thin, Disputed, Established and Durable: the document says [\"none\", \"1\", \"1\", \"3\", \"3\"]; the code gives",
        ],
    },
    Plant {
        what: "T4: a triple",
        doc: CONTRACT,
        within: "### 3.2 Tests",
        old: "(1, 2, 0) are Collapsed",
        new: "(1, 2, 1) are Collapsed",
        report: &[
            "docs/contracts/grades.md, section 3.2, T4, levels (1, 2, 1): the document says \"collapsed\"; the code gives \"thin\"",
        ],
    },
    Plant {
        what: "the case table, T1: the tally",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T1 | All 64 triples: grades 37, 19, 7 and 1, 11 products",
        new: "| T1 | All 64 triples: grades 37, 18, 7 and 1, 11 products",
        report: &[
            "docs/contracts/grades.md, the first case table, T1, the triples of Collapsed, Thin, Established and Durable: the document says [37, 18, 7, 1]; the code gives [37, 19, 7, 1]",
        ],
    },
    Plant {
        what: "the case table, T1: the products",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T1 | All 64 triples: grades 37, 19, 7 and 1, 11 products",
        new: "| T1 | All 64 triples: grades 37, 19, 7 and 1, 12 products",
        report: &[
            "docs/contracts/grades.md, the first case table, T1, the distinct products: the document says 12; the code gives 11",
        ],
    },
    Plant {
        what: "the case table, T1: a score",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "120, 128, 140, 192, 210, 224, 336) | `levels.json`",
        new: "120, 128, 144, 192, 210, 224, 336) | `levels.json`",
        report: &[
            "docs/contracts/grades.md, the first case table, T1, the scores: the document says [0, 8, 16, 20, 24, 28, 32, 40, 48, 56, 60, 64, 70, 80, 84, 96, 112, 120, 128, 144, 192, 210, 224, 336]; the code gives",
        ],
    },
    Plant {
        what: "the case table, T3: a product",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`; counts (2, 4, 7) give `\"2/9\"`",
        new: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`; counts (2, 4, 7) give `\"1/9\"`",
        report: &[
            "docs/contracts/grades.md, the first case table, T3, the product of counts (2, 4, 7): the document says \"1/9\"; the code gives \"2/9\"",
        ],
    },
    Plant {
        what: "the case table, T6: a level",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "(4, 5) level 3 |",
        new: "(4, 5) level 2 |",
        report: &[
            "docs/contracts/grades.md, the first case table, T6, the level of (4, 5): the document says 2; the code gives 3",
        ],
    },
    Plant {
        what: "the case table, T7: a score",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T7 | Design 5's example: Thin 48, Established 120,",
        new: "| T7 | Design 5's example: Thin 48, Established 125,",
        report: &[
            "docs/contracts/grades.md, the first case table, T7, the three moments: the document says [(\"thin\", 48), (\"established\", 125), (\"durable\", 336)]; the code gives",
        ],
    },
    Plant {
        what: "the case table, T8: a score",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T8 | Thin (1, 3, 3) scores 112 and",
        new: "| T8 | Thin (1, 3, 3) scores 113 and",
        report: &[
            "docs/contracts/grades.md, the first case table, T8, levels (1, 3, 3): the document says (\"thin\", 113); the code gives (\"thin\", 112)",
        ],
    },
    Plant {
        what: "the case table: a row",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T7 | Design 5's example:",
        new: "| T7a | Design 5's example:",
        report: &[
            "docs/contracts/grades.md, the first case table: expected one row whose first cell is `T7`",
        ],
    },
    Plant {
        what: "section 1.3: the count a count with no sign is at least",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "DSS's \"0 or less\" is 0.",
        new: "DSS's \"0 or less\" is 1.",
        report: &[
            "docs/contracts/grades.md, section 1.3, the counts it is said to be: the document says \"1\"; the code gives \"0\"",
        ],
    },
    Plant {
        what: "section 1.3: the lowest band's upper count",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "DSS's \"0 or less\" is 0.",
        new: "DSS's \"1 or less\" is 0.",
        report: &[
            "docs/contracts/grades.md, section 1.3, the counts DSS's lowest band has here: the document says \"0-1\"; the code gives \"0\"",
        ],
    },
    Plant {
        what: "section 2.2: the design's words",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "the score \"never sets a grade or order\" (design 5)",
        new: "the score \"never sets a grade or an order\" (design 5)",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product: the document quotes design 5 as \"never sets a grade or an order\"; section 5 of docs/design.md does not hold those words",
        ],
    },
    Plant {
        what: "T1: the triples",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "every one of the 64 triples",
        new: "every one of the 65 triples",
        report: &[
            "docs/contracts/grades.md, section 2.3, T1, the triples: the document says 65; the code gives 64",
        ],
    },
    Plant {
        what: "T3: a named product",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "the products `\"1/27\"`, `\"1/1\"` and `\"0/1\"`",
        new: "the products `\"4/9\"`, `\"1/1\"` and `\"0/1\"`",
        report: &[
            "docs/contracts/grades.md, section 2.3, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"4/9\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "T3: a named product, as another the crate gives",
        doc: CONTRACT,
        within: "### 2.3 Tests",
        old: "the products `\"1/27\"`, `\"1/1\"` and `\"0/1\"`",
        new: "the products `\"2/27\"`, `\"1/1\"` and `\"0/1\"`",
        report: &[
            "docs/contracts/grades.md, section 2.3, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"2/27\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "section 3.1: the order, lowest first",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "lowest first: Collapsed, Thin, Disputed, Established, Durable.",
        new: "lowest first: Collapsed, Disputed, Thin, Established, Durable.",
        report: &[
            "docs/contracts/grades.md, section 3.1, the order of the grades, the grades, lowest first: the document says [\"collapsed\", \"disputed\", \"thin\", \"established\", \"durable\"]; the code gives [\"collapsed\", \"thin\", \"disputed\", \"established\", \"durable\"]",
        ],
    },
    Plant {
        what: "section 3.1: the step down from Established",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "Established to Disputed, Disputed to Thin",
        new: "Established to Thin, Disputed to Thin",
        report: &[
            "docs/contracts/grades.md, section 3.1, the order of the grades, one step down from each grade, highest first: the document says [(\"durable\", \"established\"), (\"established\", \"thin\"), (\"disputed\", \"thin\"), (\"thin\", \"collapsed\"), (\"collapsed\", \"collapsed\")]; the code gives [(\"durable\", \"established\"), (\"established\", \"disputed\"), (\"disputed\", \"thin\"), (\"thin\", \"collapsed\"), (\"collapsed\", \"collapsed\")]",
        ],
    },
    Plant {
        what: "section 3.1: the step down from Disputed",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "Disputed to Thin, Thin to Collapsed",
        new: "Disputed to Collapsed, Thin to Collapsed",
        report: &[
            "docs/contracts/grades.md, section 3.1, the order of the grades, one step down from each grade, highest first: the document says [(\"durable\", \"established\"), (\"established\", \"disputed\"), (\"disputed\", \"collapsed\"), (\"thin\", \"collapsed\"), (\"collapsed\", \"collapsed\")]; the code gives [(\"durable\", \"established\"), (\"established\", \"disputed\"), (\"disputed\", \"thin\"), (\"thin\", \"collapsed\"), (\"collapsed\", \"collapsed\")]",
        ],
    },
    Plant {
        what: "section 3.1: the grade that stays",
        doc: CONTRACT,
        within: "### 3.1 The rules",
        old: "Thin to Collapsed; Collapsed stays.",
        new: "Thin to Collapsed; Thin stays.",
        report: &[
            "docs/contracts/grades.md, section 3.1, the order of the grades, one step down from each grade, highest first: the document says [(\"durable\", \"established\"), (\"established\", \"disputed\"), (\"disputed\", \"thin\"), (\"thin\", \"collapsed\"), (\"thin\", \"thin\")]; the code gives [(\"durable\", \"established\"), (\"established\", \"disputed\"), (\"disputed\", \"thin\"), (\"thin\", \"collapsed\"), (\"collapsed\", \"collapsed\")]",
        ],
    },
    Plant {
        what: "the case table, T3: a named product",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`;",
        new: "| T3 | Products `\"4/9\"`, `\"1/1\"`, `\"0/1\"`;",
        report: &[
            "docs/contracts/grades.md, the first case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"4/9\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "the case table, T3: a named product, as another the crate gives",
        doc: CONTRACT,
        within: "### Levels, values and the counted grade",
        old: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`;",
        new: "| T3 | Products `\"2/27\"`, `\"1/1\"`, `\"0/1\"`;",
        report: &[
            "docs/contracts/grades.md, the first case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"2/27\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "section 1.3: the levels of a triple",
        doc: CONTRACT,
        within: "### 1.3 Bands",
        old: "The three levels are intact's,",
        new: "The four levels are intact's,",
        report: &[
            "docs/contracts/grades.md, section 1.3, the levels of a triple: the document says 4; the code gives 3",
        ],
    },
    Plant {
        what: "section 2.2: the levels each is computed from",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "each from the three levels alone",
        new: "each from the four levels alone",
        report: &[
            "docs/contracts/grades.md, section 2.2, what the two are computed from, the levels of a triple: the document says 4; the code gives 3",
        ],
    },
    Plant {
        what: "section 2.2: the triples of a pair",
        doc: CONTRACT,
        within: "### 2.2 The score beside the stored product",
        old: "Between two triples of different counted grades",
        new: "Between three triples of different counted grades",
        report: &[
            "docs/contracts/grades.md, section 2.2, the grade against the score and the stored product: expected a sentence that reads `Between two triples of different counted grades, the higher grade has",
        ],
    },
    // docs/foundation.md
    Plant {
        what: "section 3.3: a band",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Bands (count v) | 0 gives level 0; 1-2 give 1; 3-5 give 2;",
        new: "| Bands (count v) | 0 gives level 0; 1-2 give 1; 3-6 give 2;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Bands, the counts of level 2: the document says \"3-6\"; the code gives \"3-5\"",
        ],
    },
    Plant {
        what: "section 3.3: the product's denominator",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Exact values | level L is L/3; the stored product is l1·l2·l3/27 in",
        new: "| Exact values | level L is L/3; the stored product is l1·l2·l3/9 in",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Exact values, the stored product at (1, 1, 1): the document says \"1/9\"; the code gives \"1/27\"",
        ],
    },
    Plant {
        what: "section 3.3: the distinct products",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "11 distinct values over 64 triples |",
        new: "12 distinct values over 64 triples |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Exact values, the distinct products: the document says 12; the code gives 11",
        ],
    },
    Plant {
        what: "section 3.3: a display value",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Display values | intact (0, 2, 4, 6); linked (0, 2, 4, 7);",
        new: "| Display values | intact (0, 2, 4, 6); linked (0, 2, 4, 6);",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Display values, linked: the document says [0, 2, 4, 6]; the code gives [0, 2, 4, 7]",
        ],
    },
    Plant {
        what: "section 3.3: the third factor's display value",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "(0, 2, 5, 8) |",
        new: "(0, 2, 5, 9) |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Display values, constraint-and-adaptation: the document says [0, 2, 5, 9]; the code gives [0, 2, 5, 8]",
        ],
    },
    Plant {
        what: "section 3.3: the full score",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "the full score, 336, only at levels (3, 3, 3) |",
        new: "the full score, 335, only at levels (3, 3, 3) |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Score, the full score: the document says 335; the code gives 336",
        ],
    },
    Plant {
        what: "section 3.3: a grade's lowest level",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Counted grade | the lowest level: 0 Collapsed, 1 Thin, 2 Established,",
        new: "| Counted grade | the lowest level: 0 Collapsed, 1 Thin, 1 Established,",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Counted grade, the lowest level of Collapsed, Thin, Established and Durable: the document says [\"0\", \"1\", \"1\", \"3\"]; the code gives",
        ],
    },
    Plant {
        what: "section 3.3: the tally",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "over 64 triples, 37, 19, 7 and 1 |",
        new: "over 64 triples, 37, 19, 8 and 1 |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Counted grade, the triples of Collapsed, Thin, Established and Durable: the document says [37, 19, 8, 1]; the code gives [37, 19, 7, 1]",
        ],
    },
    Plant {
        what: "section 3.3: a recall tier",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Recall tier | Collapsed none; Thin 1; Disputed 1; Established 2;",
        new: "| Recall tier | Collapsed none; Thin 1; Disputed 1; Established 1;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Recall tier, the tiers of Collapsed, Thin, Disputed, Established and Durable: the document says [\"none\", \"1\", \"1\", \"1\", \"3\"]; the code gives",
        ],
    },
    Plant {
        what: "section 3.3: a row",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Bands (count v) |",
        new: "| Bands |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Bands: expected one row whose first cell is `Bands (count v)`",
        ],
    },
    Plant {
        what: "section 3.3: a level's denominator",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Exact values | level L is L/3;",
        new: "| Exact values | level L is L/2;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Exact values, each level's exact value: the document says [\"0/1\", \"1/2\", \"1/1\", \"3/2\"]; the code gives [\"0/1\", \"1/3\", \"2/3\", \"1/1\"]",
        ],
    },
    Plant {
        what: "section 3.3: the table's heading",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "#### `pneuma-grade` (F2)\n",
        new: "#### `pneuma-grade`\n",
        report: &[
            "docs/foundation.md: expected one section headed `#### `pneuma-grade` (F2)`",
        ],
    },
    Plant {
        what: "section 5.3, T1: the tally",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "| T1 | All 64 triples: grades 37 / 19 / 7 / 1,",
        new: "| T1 | All 64 triples: grades 37 / 18 / 7 / 1,",
        report: &[
            "docs/foundation.md, section 5.3's case table, T1, the triples of Collapsed, Thin, Established and Durable: the document says [37, 18, 7, 1]; the code gives [37, 19, 7, 1]",
        ],
    },
    Plant {
        what: "section 5.3, T1: the scores",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "grades 37 / 19 / 7 / 1, 11 products, and the 24 possible scores",
        new: "grades 37 / 19 / 7 / 1, 11 products, and the 25 possible scores",
        report: &[
            "docs/foundation.md, section 5.3's case table, T1, the number of scores: the document says 25; the code gives 24",
        ],
    },
    Plant {
        what: "section 5.3, T3: a product",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "levels (1, 1, 2) give `\"2/27\"` |",
        new: "levels (1, 1, 2) give `\"2/9\"` |",
        report: &[
            "docs/foundation.md, section 5.3's case table, T3, the product of levels (1, 1, 2): the document says \"2/9\"; the code gives \"2/27\"",
        ],
    },
    Plant {
        what: "section 5.3, T6: a level",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "(4, 5) gives level 3 |",
        new: "(4, 5) gives level 2 |",
        report: &[
            "docs/foundation.md, section 5.3's case table, T6, the level of (4, 5): the document says 2; the code gives 3",
        ],
    },
    Plant {
        what: "section 5.3, T7: a score",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "a first turn at 60, then 192 |",
        new: "a first turn at 60, then 190 |",
        report: &[
            "docs/foundation.md, section 5.3's case table, T7, the first turn: the document says [60, 190]; the code gives [60, 192]",
        ],
    },
    Plant {
        what: "section 5.3, T8: a score",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "Established (2, 2, 2) scores 80, yet recall puts the Established record first |",
        new: "Established (2, 2, 2) scores 84, yet recall puts the Established record first |",
        report: &[
            "docs/foundation.md, section 5.3's case table, T8, levels (2, 2, 2): the document says (\"established\", 84); the code gives (\"established\", 80)",
        ],
    },
    Plant {
        what: "section 3.3: the least count of each half",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "when both are at least 1, else 0 |",
        new: "when both are at least 2, else 0 |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, the count of the third factor, the least each half must have: the document says \"2\"; the code gives \"1\"",
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, the count of the third factor: the document says the halves are added when both are at least 2, and the count is 0 otherwise; the code gives 2 for (1, 1)",
        ],
    },
    Plant {
        what: "section 3.3: the count when a half is empty",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "when both are at least 1, else 0 |",
        new: "when both are at least 1, else 1 |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, the count of the third factor, the count when a half has less: the document says 1; the code gives 0",
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, the count of the third factor: the document says the halves are added when both are at least 1, and the count is 1 otherwise; the code gives 0 for (0, 0)",
        ],
    },
    Plant {
        what: "section 3.3: the period's seconds",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Period | 345,600 s of",
        new: "| Period | 345,601 s of",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Period, the period in seconds: the document says 345601; the code gives 345600",
        ],
    },
    Plant {
        what: "section 3.3: the age at which Thin rolls off",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "Thin rolls off at age 1 or more;",
        new: "Thin rolls off at age 2 or more;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the age Thin rolls off at: the document says \"2\"; the code gives \"1\"",
        ],
    },
    Plant {
        what: "section 3.3: the age at which Disputed expires",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "Disputed expires at age 2 or more;",
        new: "Disputed expires at age 3 or more;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the age Disputed expires at: the document says \"3\"; the code gives \"2\"",
        ],
    },
    Plant {
        what: "section 3.3: the first fade tick's age",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "a fade tick at each age 7, 14, 21,",
        new: "a fade tick at each age 8, 14, 21,",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the first ages with a fade tick: the document says [8, 14, 21]; the code gives [7, 14, 21]",
        ],
    },
    Plant {
        what: "section 3.3: the second fade tick's age",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "a fade tick at each age 7, 14, 21,",
        new: "a fade tick at each age 7, 15, 21,",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the first ages with a fade tick: the document says [7, 15, 21]; the code gives [7, 14, 21]",
        ],
    },
    Plant {
        what: "section 3.3: the third fade tick's age",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "a fade tick at each age 7, 14, 21,",
        new: "a fade tick at each age 7, 14, 22,",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the first ages with a fade tick: the document says [7, 14, 22]; the code gives [7, 14, 21]",
        ],
    },
    Plant {
        what: "section 3.3: the ticks that fade",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "faded at 3 ticks;",
        new: "faded at 4 ticks;",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Windows, the fade ticks it is faded at: the document says \"4\"; the code gives \"3\"",
        ],
    },
    Plant {
        what: "section 3.3: the demotion order",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "Durable, Established, Disputed, Thin, Collapsed (Collapsed stays)",
        new: "Durable, Established, Thin, Disputed, Collapsed (Collapsed stays)",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Demotion, the grades, each one step down from the one before: the document says [\"durable\", \"established\", \"thin\", \"disputed\", \"collapsed\"]; the code gives [\"durable\", \"established\", \"disputed\", \"thin\", \"collapsed\"]",
        ],
    },
    Plant {
        what: "section 3.3: the grade that stays",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "Thin, Collapsed (Collapsed stays)",
        new: "Thin, Collapsed (Thin stays)",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Demotion, the grade a step leaves as it is: the document says [\"thin\"]; the code gives [\"collapsed\"]",
        ],
    },
    Plant {
        what: "section 3.3: the model-written cap",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Model-written cap | at most Thin until",
        new: "| Model-written cap | at most Established until",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, Model-written cap, the highest grade of a capped record: the document says Some(\"established\"); the code gives Some(\"thin\")",
        ],
    },
    Plant {
        what: "section 3.3: the row of the third factor's count",
        doc: FOUNDATION,
        within: "#### `pneuma-grade` (F2)",
        old: "| Truth-and-care count |",
        new: "| Truth-and-care sum |",
        report: &[
            "docs/foundation.md, section 3.3, the `pneuma-grade` table, the count of the third factor: expected a row for its count after the row `Counted grade`",
        ],
    },
    Plant {
        what: "section 5.3, T3: a named product",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`;",
        new: "| T3 | Products `\"4/9\"`, `\"1/1\"`, `\"0/1\"`;",
        report: &[
            "docs/foundation.md, section 5.3's case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"4/9\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "section 5.3, T3: a named product, as another the crate gives",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "| T3 | Products `\"1/27\"`, `\"1/1\"`, `\"0/1\"`;",
        new: "| T3 | Products `\"2/27\"`, `\"1/1\"`, `\"0/1\"`;",
        report: &[
            "docs/foundation.md, section 5.3's case table, T3, the products named, at the levels section 2.1 names: the document says [\"0/1\", \"1/1\", \"2/27\"]; the code gives [\"0/1\", \"1/1\", \"1/27\"]",
        ],
    },
    Plant {
        what: "section 5.3, the reading checks: an intact count",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "intact is 0, 4, 5 or 6;",
        new: "intact is 0, 3, 5 or 6;",
        report: &[
            "docs/foundation.md, section 5.3, the reading checks, the intact counts: the document says [0, 3, 5, 6]; the code gives [0, 4, 5, 6]",
        ],
    },
    Plant {
        what: "section 5.3, the reading checks: the mark",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "a capped Thin record can be marked Disputed;",
        new: "a capped Thin record can be marked Established;",
        report: &[
            "docs/foundation.md, section 5.3, the reading checks, the grade of a capped thin record with the mark: the document says \"established\"; the code gives \"disputed\"",
        ],
    },
    Plant {
        what: "section 5.3, the reading checks: the capped grade",
        doc: FOUNDATION,
        within: "### 5.3 `pneuma-grade`",
        old: "a capped Thin record can be marked Disputed;",
        new: "a capped Collapsed record can be marked Disputed;",
        report: &[
            "docs/foundation.md, section 5.3, the reading checks, the grade of a capped collapsed record with the mark: the document says \"disputed\"; the code gives \"disputed-not-thin\"",
        ],
    },
    // development/INITIATION.md
    Plant {
        what: "the bands: an upper count",
        doc: INITIATION,
        within: "### Aim for the full score",
        old: "3 to 5 level 2, and 6 or more level 3.",
        new: "3 to 6 level 2, and 6 or more level 3.",
        report: &[
            "development/INITIATION.md, \"Aim for the full score\", the counts of level 2: the document says \"3-6\"; the code gives \"3-5\"",
        ],
    },
    Plant {
        what: "the bands: a lower count",
        doc: INITIATION,
        within: "### Aim for the full score",
        old: "1 or 2 items give level 1,",
        new: "2 or 2 items give level 1,",
        report: &[
            "development/INITIATION.md, \"Aim for the full score\", the counts of level 1: the document says \"2\"; the code gives \"1-2\"",
        ],
    },
    Plant {
        what: "the bands: a level",
        doc: INITIATION,
        within: "### Aim for the full score",
        old: "3 to 5 level 2, and 6 or more level 3.",
        new: "3 to 5 level 2, and 6 or more level 2.",
        report: &[
            "development/INITIATION.md, \"Aim for the full score\", the counts of level 2: the document says \"6 or more\"; the code gives \"3-5\"",
        ],
    },
    Plant {
        what: "the bands: the sentence's wording",
        doc: INITIATION,
        within: "### Aim for the full score",
        old: "Each counts items; ",
        new: "Each counts things; ",
        report: &[
            "development/INITIATION.md, \"Aim for the full score\": expected one line that holds `Each counts items; `",
        ],
    },
];

#[test]
fn each_planted_mistake_is_reported() {
    let read = Documents::read();
    // A problem the documents have as they stand would be found again under
    // every plant, and hide what each plant gives.
    assert!(
        problems(&read).is_empty(),
        "the documents have problems as they stand, which the_documents_write_the_crates_numbers lists; no mistake is planted until they are gone"
    );
    let tidied = Documents {
        design: tidy(&read.design),
        contract: tidy(&read.contract),
        foundation: tidy(&read.foundation),
        initiation: tidy(&read.initiation),
    };
    let found = problems(&tidied);
    assert!(
        found.is_empty(),
        "with each table row written one way, the documents read otherwise:\n{}\n",
        found.join("\n")
    );
    let mut wrong = Vec::new();
    for (i, p) in PLANTS.iter().enumerate() {
        let mut d = tidied.clone();
        let text = d.text_mut(p.doc);
        let place = section_at(p.doc, text, p.within)
            .ok()
            .filter(|part| text[part.clone()].matches(p.old).count() == 1)
            .and_then(|part| text[part.clone()].find(p.old).map(|at| part.start + at));
        let Some(at) = place else {
            wrong.push(format!(
                "plant {i}, {}, {}: the section headed `{}` should hold `{}` once, for the mistake to be planted there",
                p.doc, p.what, p.within, p.old
            ));
            continue;
        };
        text.replace_range(at..at + p.old.len(), p.new);
        let found = problems(&d);
        let listed = found.len() == p.report.len()
            && found.iter().zip(p.report).all(|(f, r)| f.starts_with(r));
        if !listed {
            wrong.push(format!(
                "plant {i}, {}, {}: {:?} as {:?}\n  found {found:?}\n  expected {:?}",
                p.doc, p.what, p.old, p.new, p.report
            ));
        }
    }
    assert!(wrong.is_empty(), "\n{}\n", wrong.join("\n"));
}
