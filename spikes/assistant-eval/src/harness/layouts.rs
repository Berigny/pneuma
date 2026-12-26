//! E59-T07. Only the measurement build takes this path. Index rows are
//! ephemeral offsets into one checked read. Keep timings off the replay log.
use super::*;
use pneuma_lasting_facts::axes::{Axes, Columns, Predicate, Query as Region, Rows, Tree};
use std::{hint::black_box, time::Instant};

fn timed<T>(f: impl FnOnce() -> T) -> (T, u128) {
    let start = Instant::now();
    let answer = black_box(f());
    (answer, start.elapsed().as_nanos())
}

fn layout(
    rows: &Rows<'_>,
    q: &Region,
    name: &str,
    expected: &[usize],
) -> Result<Vec<usize>, HarnessError> {
    macro_rules! measure {
        ($kind:ident) => {{
            let (index, build) = timed(|| $kind::new(rows));
            let (ids, query) = timed(|| index.find(q));
            (ids, build, query, index.payload_bytes())
        }};
    }
    let (ids, build, query, bytes) = match name {
        "columns" => measure!(Columns),
        "tree" => measure!(Tree),
        "axes" => measure!(Axes),
        _ => return Err(bad("layout", "unknown layout")),
    };
    if ids != expected {
        return Err(bad("layout", "different rows or order from the plain scan"));
    }
    eprintln!("layout {name} {bytes} {build} {query}");
    Ok(ids)
}

/// The reader receives only the question and the evidence already available
/// at this cut. A miss in the grammar leaves the full input untouched.
pub(super) fn select(
    v: &VaultArm,
    text: &str,
    held: &[stated::Held],
) -> Result<Vec<usize>, HarnessError> {
    let list = &stated::PREDICATES;
    let question = stated::asks(text);
    let predicate = question
        .map(|s| Predicate::in_list(list, s).ok_or_else(|| bad("layout", "unknown predicate")))
        .transpose()?;
    let q = Region {
        predicate: predicate.map(|p| p..=p),
        ..Default::default()
    };
    let key = v.vault()?.term_key();
    let facts = held.iter().map(|h| h.accepted.clone()).collect::<Vec<_>>();
    let (rows, prepare) = timed(|| Rows::from_checked(&v.state, key, list, &facts));
    let rows = rows.map_err(fail("layout-rows"))?;
    let (expected, scan) = timed(|| rows.filter(&q));
    let direct = facts
        .iter()
        .enumerate()
        .filter_map(|(i, f)| question.is_none_or(|s| s == f.fact.predicate).then_some(i))
        .collect::<Vec<_>>();
    if direct != expected {
        return Err(bad(
            "layout",
            "the predicate scan disagrees with the checked rows",
        ));
    }
    eprintln!(
        "scan {} {} {} {prepare} {scan}",
        facts.len(),
        expected.len(),
        u8::from(question.is_some())
    );
    // Rotate to avoid measuring one implementation always after the scan.
    let mut names = ["columns", "tree", "axes"];
    names.rotate_left(v.state.head().0 as usize % 3);
    let mut chosen = None;
    for name in names {
        let ids = layout(&rows, &q, name, &expected)?;
        if name == "axes" {
            chosen = Some(ids);
        }
    }
    chosen.ok_or_else(|| bad("layout", "no range reader"))
}

pub(super) fn keep<T>(rows: Vec<T>, ids: &[usize]) -> Vec<T> {
    let mut selected = ids.iter().copied().peekable();
    rows.into_iter()
        .enumerate()
        .filter_map(|(i, r)| selected.next_if_eq(&i).map(|_| r))
        .collect()
}

/// E59-T09's current project pool and ordinary hits, at the same cut.
/// This arm measures a full brief. A candidate in it need not be an answer.
pub(super) fn briefs(
    v: &VaultArm,
    text: &str,
    asked: &brief::Asked,
    base: &Recalled,
    held: &[stated::Held],
    widen: bool,
) -> Result<Answer, HarnessError> {
    let vault = v.vault()?;
    let reads = brief::Reads {
        state: &v.state,
        index: &v.index,
        texts: &Texts(vault),
        verify: vault,
        list: &stated::PREDICATES,
    };
    // The project pool follows the shipped fade. The question may
    // additionally select a current fact that only the lasting list kept.
    let predicate = if widen { stated::asks(text) } else { None };
    let rows = held
        .iter()
        .filter(|h| h.by_word && h.lasting)
        .map(|h| brief::RangeFact {
            accepted: &h.accepted,
            from: None,
            project: h.shipped,
        })
        .collect::<Vec<_>>();
    let questions = predicate.map(brief::QuestionRange::Predicate);
    let (project, filter_ns) = timed(|| {
        rows.iter()
            .filter(|r| r.project || predicate == Some(r.accepted.fact.predicate.as_str()))
            .map(|r| r.accepted.clone())
            .collect::<Vec<_>>()
    });
    let added = project.len() - rows.iter().filter(|r| r.project).count();
    let flat = brief::Given {
        conflicts: &[],
        lasting: &[],
        project: &project,
        hits: &base.hits,
    };
    let (ranges, build) =
        timed(|| brief::ProjectRanges::new(&rows, vault.term_key(), &asked.scope, &reads));
    let ranges = ranges.map_err(fail("range-build"))?;
    let (selected, _) = ranges.select(questions.as_slice());
    if selected.into_iter().ne(project.iter()) {
        return Err(bad("layout", "range lost or added a question candidate"));
    }
    let indexed = brief::RangedGiven {
        conflicts: &[],
        lasting: &[],
        project: &ranges,
        questions: questions.as_slice(),
        hits: &base.hits,
    };
    let flat = || timed(|| brief::assemble(asked, &brief::SHARES, &flat, &reads));
    let ranged = || timed(|| brief::assemble_ranges(asked, &brief::SHARES, &indexed, &reads));
    let ((a, list_ns), (b, range_ns)) = if v.state.head().0.is_multiple_of(2) {
        (flat(), ranged())
    } else {
        let result = ranged();
        (flat(), result)
    };
    let a = a.map_err(fail("brief-list"))?;
    let (b, cost) = b.map_err(fail("brief-ranges"))?;
    if a != b || a.shown() != b.shown() || a.spent() > asked.budget {
        return Err(bad("layout", "different working sets or over budget"));
    }
    eprintln!(
        "brief {} {} {} {build} {list_ns} {range_ns} {added} {filter_ns}",
        project.len(),
        cost.postings,
        cost.rows
    );
    let mut result = Answer::default();
    for item in &b.placed {
        match &item.rests {
            brief::Rests::Hit { record, .. } => push_turn(&mut result, v, record, 0)?,
            brief::Rests::Fact(f) => add_fact(&mut result, v, f)?,
            brief::Rests::Conflict(_) => return Err(bad("layout", "no conflicts were supplied")),
        }
    }
    result.bytes = b.shown().len() as u64;
    Ok(result)
}
