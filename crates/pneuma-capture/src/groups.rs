//! A batch's copy groups, listed from the log (contract section 7; decide
//! contract, readings 74 and 80): the turns the witness events join, each
//! group past [`COPY_GROUP`] turns cut as the reference's `copy_group`
//! cuts it.

use std::collections::{BTreeMap, BTreeSet};

use pneuma_decide::COPY_GROUP;
use pneuma_profile::{Content, Kind, LogItem, RecordId};

use crate::error::CaptureError;

/// The copy groups of the batch whose record ids are `batch`, from the log
/// `items` through the batch's last item: the turns the witness events
/// join, a display witness (a turn's own) left out and a turn erased
/// before the batch left out. Each group that holds a turn of the batch
/// and another turn is listed, in the order of the batch's first turn in
/// it, by [`cut`]. A batch is one run of the log, so a turn of a group
/// that is not the batch's own is before it. `copy-group` when a group's own turns and the two
/// earliest of the log's of each capture path pass [`COPY_GROUP`].
pub fn copy_groups(
    items: &[LogItem],
    batch: &[RecordId],
) -> Result<Vec<Vec<RecordId>>, CaptureError> {
    let mine: BTreeSet<&str> = batch.iter().map(RecordId::as_str).collect();
    let seqs: BTreeMap<&str, u64> = items.iter().map(|i| (i.id.as_str(), i.seq.0)).collect();
    let of_batch: Vec<u64> = batch
        .iter()
        .filter_map(|r| seqs.get(r.as_str()).copied())
        .collect();
    let (Some(&first), Some(&last)) = (of_batch.iter().min(), of_batch.iter().max()) else {
        return Ok(Vec::new());
    };
    // Each turn of the log: its id, seq and capture path.
    let turns: BTreeMap<&str, (&RecordId, u64, &str)> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Turn)
        .map(|i| {
            let path = i.record.data.get("path").and_then(|d| d.as_text());
            (i.id.as_str(), (&i.id, i.seq.0, path.unwrap_or_default()))
        })
        .collect();
    let gone: BTreeSet<&str> = items
        .iter()
        .filter(|i| i.record.kind == Kind::Erasure && i.seq.0 < first)
        .map(|i| i.record.subject.key.as_str())
        .collect();
    // Each turn a witness has joined, with its group's label: a turn of
    // the group. Joining two groups relabels the second's turns.
    let mut label: BTreeMap<String, String> = BTreeMap::new();
    for i in items {
        if i.record.kind != Kind::Witness || i.seq.0 > last {
            continue;
        }
        let a = i.record.subject.key.as_str();
        let Content::Inline(inline) = &i.record.content else {
            continue;
        };
        let Some(b) = inline.get("copy").and_then(|d| d.as_text()) else {
            continue;
        };
        if a == b {
            continue;
        }
        let la = label
            .entry(a.to_string())
            .or_insert_with(|| a.to_string())
            .clone();
        let lb = label
            .entry(b.to_string())
            .or_insert_with(|| b.to_string())
            .clone();
        for l in label.values_mut() {
            if *l == lb {
                l.clone_from(&la);
            }
        }
    }
    let mut out = Vec::new();
    let mut done: BTreeSet<String> = BTreeSet::new();
    for rid in batch {
        let Some(l) = label.get(rid.as_str()) else {
            continue;
        };
        if !turns.contains_key(rid.as_str()) || !done.insert(l.clone()) {
            continue;
        }
        let mut own = Vec::new();
        let mut older = Vec::new();
        for (x, _) in label.iter().filter(|(_, m)| *m == l) {
            let Some(&(id, seq, path)) = turns.get(x.as_str()) else {
                continue;
            };
            if gone.contains(x.as_str()) {
                continue;
            }
            let turn = (id.clone(), seq, path.to_string());
            if mine.contains(x.as_str()) {
                own.push(turn);
            } else {
                older.push(turn);
            }
        }
        if own.len() + older.len() < 2 {
            continue;
        }
        out.push(cut(own, older)?);
    }
    Ok(out)
}

/// The copy group plain code lists for one batch (decide contract, reading
/// 74), from the batch's own turns, `own`, and the log's, `older`, each
/// (id, seq, path): every turn of `own`, the two earliest of `older` of
/// each capture path, then the earliest others of `older`, [`COPY_GROUP`]
/// turns at most, as ids in log order. `copy-group` when `own` and those
/// two of each path pass [`COPY_GROUP`].
pub fn cut(
    own: Vec<(RecordId, u64, String)>,
    mut older: Vec<(RecordId, u64, String)>,
) -> Result<Vec<RecordId>, CaptureError> {
    older.sort_by_key(|t| t.1);
    let (mut firsts, mut others) = (Vec::new(), Vec::new());
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for t in older {
        let k = seen.entry(t.2.clone()).or_default();
        *k += 1;
        if *k <= 2 {
            firsts.push(t);
        } else {
            others.push(t);
        }
    }
    let room = COPY_GROUP
        .checked_sub(own.len() + firsts.len())
        .ok_or(CaptureError::CopyGroup)?;
    others.truncate(room);
    let mut all: Vec<(RecordId, u64, String)> =
        own.into_iter().chain(firsts).chain(others).collect();
    all.sort_by_key(|t| t.1);
    Ok(all.into_iter().map(|t| t.0).collect())
}
