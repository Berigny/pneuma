//! The layered fold (contract, reading 61): each item derives only what it
//! can change. A record's grade decides how it changes by itself: a Durable
//! record holds, a Collapsed one is never recalled, and one already rolled
//! off or expired stays so; such a record is settled, and is derived again
//! only when an item names it or reads it. Every other record carries the
//! period at which its view next changes by itself: a Thin record's
//! roll-off, a Disputed record's expiry, an Established record's next fade
//! tick. An item derives the records it names, those whose period has come,
//! and those whose items, standing, place or links read something it
//! changed; the standing run runs again only when its batch's input
//! changes; and the records with an event due are kept as they change. The
//! fold from scratch derives every record at every seq, and the two are
//! equal at every seq of every vector log (T17).

use std::collections::{BTreeMap, BTreeSet};

use pneuma_grade::{Grade, History, Windows};
use pneuma_profile::{period_of, Kind};

use crate::due::plan;
use crate::error::{Refusal, StateError};
use crate::fold::{final_of, moves, Derived, Evidence, Fold, Rec, Work};
use crate::log::{chat_session, text, texts, Pair, GRADED};
use crate::state::{partners, view, State};

/// What the layered fold keeps beside the views, each part changed only by
/// the items that change it.
#[derive(Clone, Debug, Default)]
pub(crate) struct Layers {
    /// The graded records of each write batch, in log order.
    batch_recs: BTreeMap<usize, Vec<String>>,
    /// The graded records of each session, in log order.
    session_recs: BTreeMap<String, Vec<String>>,
    /// The supersessions, in log order.
    sups: Vec<String>,
    /// The records the standing batch lists: each supersession and its
    /// target, each contradiction's target and note.
    involved: BTreeSet<String>,
    /// Each unsettled record's next period at which its view changes by
    /// itself, and the records of each such period.
    next: BTreeMap<String, i64>,
    schedule: BTreeMap<i64, BTreeSet<String>>,
    /// The records with an event due, by seq.
    pub pending: BTreeMap<u64, String>,
    /// The records whose due age event an age event of the period holds
    /// back until the next (reading 25).
    held: BTreeSet<String>,
    /// The confirmed pairs one of whose records moved after the pair's
    /// latest link event.
    pub moved: BTreeSet<Pair>,
    /// Each record's moves, by seq.
    pub moves_of: BTreeMap<String, Vec<u64>>,
    /// The head's period.
    period: Option<i64>,
}

/// The first multiple of `every` at or after `from`, for `every` above 0.
fn multiple_from(from: i64, every: i64) -> i64 {
    let q = from.div_euclid(every);
    if from.rem_euclid(every) == 0 {
        q.saturating_mul(every)
    } else {
        q.saturating_add(1).saturating_mul(every)
    }
}

/// The first period after `now` at which a record's ticks or recall state
/// can change with no item naming it, or none when neither ever does: a
/// settled record. Ticks change only at a positive multiple of the fade
/// age within a span of its history that is Established; the recall state
/// changes only there, or at the roll-off age of a Thin grade or the expiry
/// age of a Disputed one (design 5; grades contract, reading 2).
pub(crate) fn next_change(h: &History, grade: Grade, now: i64, w: &Windows) -> Option<i64> {
    let write = h.write();
    let age = now.saturating_sub(write);
    let mut ages: Vec<i64> = Vec::new();
    match grade {
        Grade::Thin => ages.push(i64::from(w.thin_rolloff)),
        Grade::Disputed => ages.push(i64::from(w.disputed_expiry)),
        _ => {}
    }
    let every = i64::from(w.fade_every);
    if every > 0 {
        let spans = h.spans();
        for (i, &(start, g)) in spans.iter().enumerate() {
            if g != Grade::Established {
                continue;
            }
            let start = i64::try_from(start).unwrap_or(i64::MAX);
            let end = spans
                .get(i + 1)
                .map_or(i64::MAX, |&(s, _)| i64::try_from(s).unwrap_or(i64::MAX) - 1);
            let m = multiple_from(start.max(1).max(age.saturating_add(1)), every);
            if m <= end {
                ages.push(m);
            }
        }
    }
    ages.into_iter()
        .filter(|a| *a > age)
        .min()
        .map(|a| write.saturating_add(a))
}

impl State {
    /// Folds the item at the head into what the layered fold keeps: it
    /// derives only what the item can change, in the scratch fold's order,
    /// so a refusal is the one the scratch fold gives. What is changed is
    /// changed as it goes; a refusal folds the log again without the item
    /// ([`State::apply`]).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn commit_layered(&mut self) -> Result<(), Refusal> {
        let State {
            shipped,
            without,
            order,
            log,
            timeline,
            moves: moved_at,
            derived,
            views,
            index,
            runs,
            layers: l,
            ..
        } = self;
        let shipped = *shipped;
        let Some(e) = log.entries.last() else {
            return Ok(());
        };
        let fold = Fold {
            log,
            shipped,
            without: *without,
            order: *order,
            scratch: false,
            recount_uses: false,
        };
        runs.work = Work::default();
        let d = derived.get_or_insert_with(Derived::default);
        let (h, b, kind, now) = (e.seq, e.batch, e.kind(), period_of(e.time));
        let id = e.id.clone();
        let subject = e.subject().to_string();
        // The records whose own items are derived again; whose place run
        // runs again; whose view is built again; whose due events are
        // asked again; and whether the standing batch's input changed.
        let mut dirty: BTreeSet<String> = BTreeSet::new();
        let mut placing: BTreeSet<String> = BTreeSet::new();
        let mut viewing: BTreeSet<String> = BTreeSet::new();
        let mut recheck: BTreeSet<String> = BTreeSet::new();
        let mut standing = false;
        let session_of = |l: &Layers, s: &str| l.session_recs.get(s).cloned().unwrap_or_default();

        // -- A graded record: its own fields, and what reads them.
        if GRADED.contains(&kind) {
            let r = Rec::of(e);
            if let Some(s) = &r.session {
                l.session_recs
                    .entry(s.clone())
                    .or_default()
                    .push(id.clone());
            }
            l.batch_recs.entry(b).or_default().push(id.clone());
            if kind == Kind::Supersession {
                l.sups.push(id.clone());
                l.involved.insert(id.clone());
                if let Some(t) = &r.target {
                    l.involved.insert(t.clone());
                }
                standing = true;
            }
            if kind == Kind::Turn {
                // A turn that names a prompt no other turn of its key names,
                // where all named one, takes the turn id from all of them
                // (reading 16).
                let key = (r.client.clone(), r.session.clone(), r.turn.clone());
                if let Some(k) = log.keyed(&key) {
                    let prompt: Vec<String> = r.prompt.clone();
                    if k.prompts.len() == 2 && k.prompts.get(&prompt) == Some(&1) {
                        for &i in &k.turns {
                            dirty.insert(log.entries[i].id.clone());
                        }
                    }
                }
            }
            d.recs.insert(id.clone(), r);
            d.order.push(id.clone());
            dirty.insert(id.clone());
        }

        // -- What the item names.
        match kind {
            Kind::NextPrompt => {
                dirty.insert(subject.clone());
            }
            Kind::Witness => {
                // A display witness counts for its turn; any other joins two
                // copy groups, whose turns read each other's pastes.
                if text(e.inline(), "copy") == Some(subject.as_str()) {
                    dirty.insert(subject.clone());
                } else {
                    dirty.extend(log.copies(&subject).iter().cloned());
                }
            }
            Kind::Act => {
                dirty.insert(subject.clone());
                dirty.extend(texts(e.inline(), "with").into_iter().map(str::to_string));
            }
            Kind::PlaceClaim => {
                placing.insert(subject.clone());
            }
            Kind::Retraction => match log.get(&subject) {
                Some(c) if c.kind() == Kind::PlaceClaim => {
                    placing.insert(c.subject().to_string());
                }
                Some(_) => standing = true,
                None => {}
            },
            Kind::Contradiction => {
                l.involved.insert(subject.clone());
                if let Some(note) = text(e.inline(), "note") {
                    l.involved.insert(note.to_string());
                }
                standing = true;
            }
            Kind::Grade => {
                recheck.insert(subject.clone());
            }
            Kind::Erasure => {
                // Its own items stop, and a link of it counts for neither
                // record of the pair (reading 30). An erased prompt is no
                // graded record, and names no pair.
                dirty.insert(subject.clone());
                for ((a, c), _) in log.pairs_of(&subject) {
                    dirty.insert(a.clone());
                    dirty.insert(c.clone());
                }
            }
            Kind::Link => {
                if let Some((a, c)) = subject.split_once(',') {
                    dirty.insert(a.to_string());
                    dirty.insert(c.to_string());
                    l.moved.remove(&(a.to_string(), c.to_string()));
                }
            }
            Kind::Setting => {
                // A card's session resolves at the first chat setting with
                // capture on that names it (reading 15).
                if let Some(s) = chat_session(e) {
                    if log.chat_on(s) == Some(h) {
                        dirty.extend(session_of(l, s).into_iter().filter(|x| {
                            d.recs
                                .get(x)
                                .is_some_and(|r| r.path.as_deref() == Some("card"))
                        }));
                    }
                }
            }
            Kind::Taint => {
                // A flag taints its session from the turn it names; any
                // other taint event only the session's later records
                // (reading 55). The standing batch lists every taint.
                if let Some(from) = fold.taint_event(e).from {
                    dirty.extend(
                        session_of(l, &subject)
                            .into_iter()
                            .filter(|x| d.recs.get(x).is_some_and(|r| r.seq >= from)),
                    );
                }
                standing = true;
            }
            _ => {}
        }

        // -- The head's write batch: its evidence, read at its last seq,
        // which is the head, and the caps its model records end at.
        if let Some(own) = l.batch_recs.get(&b) {
            let own: Vec<&String> = own.iter().collect();
            let before = d.evidence.remove(b);
            let group = |rid: &str| log.copies(rid).to_vec();
            let decided = fold.evidence_one(b, &own, &d.recs, &d.evidence, &group, runs)?;
            if let Some((got, _)) = &decided {
                dirty.extend(Evidence::named(got));
            }
            dirty.extend(before);
            d.evidence.insert(b, h, decided);
            dirty.extend(
                own.iter()
                    .filter(|rid| d.recs.get(rid.as_str()).is_some_and(Rec::is_model))
                    .map(|rid| (*rid).clone()),
            );
        }

        // -- The period: each record whose view changes by itself by now,
        // and, when the period moves on, each whose age event the last
        // period's held back.
        while let Some((&at, _)) = l.schedule.first_key_value() {
            if at > now.0 {
                break;
            }
            for rid in l.schedule.remove(&at).unwrap_or_default() {
                l.next.remove(&rid);
                runs.work.timed += 1;
                viewing.insert(rid);
            }
        }
        if l.period.is_some_and(|p| p != now.0) {
            recheck.extend(l.held.iter().cloned());
        }
        l.period = Some(now.0);

        // -- Places, in log order of their records, and the moves.
        let mut placing: Vec<String> = placing
            .into_iter()
            .filter(|r| d.recs.contains_key(r))
            .collect();
        placing.sort_by_key(|r| d.recs[r].seq);
        for rid in placing {
            let placed = fold.place(&rid, &d.recs[&rid], runs)?;
            let old = d.places.get(&rid).and_then(Option::as_ref);
            if let (Some(old), Some(new)) = (old, placed.as_ref()) {
                if moves(old, new) {
                    moved_at.push((rid.clone(), h));
                    l.moves_of.entry(rid.clone()).or_default().push(h);
                    for (pair, link) in log.pairs_of(&rid) {
                        if link.state == "confirmed" {
                            l.moved.insert(pair.clone());
                        }
                    }
                }
            }
            d.places.insert(rid.clone(), placed);
            viewing.insert(rid);
        }

        // -- Each dirty record's own items; a change to the counts or cap
        // of a record the standing batch lists changes its input.
        for rid in &dirty {
            let Some(r) = d.recs.get(rid) else {
                continue;
            };
            let own = fold.own(rid, r, &d.recs, &d.evidence);
            runs.work.derived += 1;
            if l.involved.contains(rid)
                && (d.tallies.get(rid) != Some(&own.tally) || d.caps.get(rid) != Some(&own.cap))
            {
                standing = true;
            }
            d.keep(rid, own);
        }
        let mut grading: BTreeSet<String> = dirty
            .into_iter()
            .filter(|r| d.recs.contains_key(r))
            .collect();

        // -- The standing run, when its input changed; the records whose
        // standing flags it changes.
        if standing {
            let run = fold.standing(&l.sups, &d.recs, &d.tallies, &d.caps, runs)?;
            let keys: BTreeSet<&String> = run.flags.keys().chain(d.flags.keys()).collect();
            for rid in keys {
                let was = d.flags.get(rid).copied().unwrap_or_default();
                let now = run.flags.get(rid).copied().unwrap_or_default();
                if was != now && d.recs.contains_key(rid) {
                    grading.insert(rid.clone());
                }
            }
            d.flags = run.flags;
            d.made = run.made;
            d.standing = run.decision;
        }

        // -- Final grades, and each change onto the record's grade line.
        for rid in &grading {
            let flags = d.flags.get(rid).copied().unwrap_or_default();
            let f = final_of(rid, &d.tallies[rid], d.caps[rid], flags, h)?;
            let line = timeline.entry(rid.clone()).or_default();
            if line.last().is_none_or(|(_, g)| *g != f.graded.grade) {
                line.push((now, f.graded.grade));
            }
            d.finals.insert(rid.clone(), f);
        }
        viewing.extend(grading);

        // -- Views, and the period each next changes in by itself.
        let windows = &shipped.decay.windows;
        for rid in viewing {
            let links = partners(log, &rid);
            runs.work.views += 1;
            let v = view(shipped, d, timeline, &rid, now, links).map_err(|code| {
                Refusal::at(StateError::RunFailed, h, format!("{rid}'s history: {code}"))
            })?;
            if let Some(at) = l.next.remove(&rid) {
                if let Some(set) = l.schedule.get_mut(&at) {
                    set.remove(&rid);
                    if set.is_empty() {
                        l.schedule.remove(&at);
                    }
                }
            }
            if let Some(at) = next_change(&v.history, v.graded.grade, now.0, windows) {
                l.next.insert(rid.clone(), at);
                l.schedule.entry(at).or_default().insert(rid.clone());
            }
            match index.get(&rid) {
                Some(&i) => views[i] = v,
                None => {
                    index.insert(rid.clone(), views.len());
                    views.push(v);
                }
            }
            recheck.insert(rid);
        }

        // -- The records with an event due.
        for rid in recheck {
            let Some(v) = index.get(&rid).and_then(|&i| views.get(i)) else {
                continue;
            };
            let Some(f) = d.finals.get(&rid) else {
                continue;
            };
            runs.work.asked += 1;
            // A record whose grade events cannot be read is asked at
            // `due_events`, which refuses as the scratch fold does.
            let (due, held) =
                plan(log, shipped, f, v, now, h).map_or((true, false), |p| (p.due(), p.held()));
            if due {
                l.pending.insert(v.seq.0, rid.clone());
            } else {
                l.pending.remove(&v.seq.0);
            }
            if held {
                l.held.insert(rid);
            } else {
                l.held.remove(&rid);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pneuma_grade::{recall_state, ticks};

    /// The period after `now` at which the record's ticks or recall state
    /// first differ from the period before's, within `horizon` periods, by
    /// asking each period in turn.
    fn first_change(h: &History, g: Grade, now: i64, w: &Windows, horizon: i64) -> Option<i64> {
        let at = |p: i64| {
            let t = ticks(h, p, w).unwrap();
            (t, recall_state(g, p - h.write(), t, w).unwrap())
        };
        (now + 1..=now + horizon).find(|&p| at(p) != at(p - 1))
    }

    /// Every history of up to three spans over the first 30 periods, in
    /// each grade, at every period up to 60 past the write, under the
    /// shipped windows, a fade every 3 periods and no fade: the period
    /// `next_change` gives is the first at which the view changes, and
    /// none means it never does within 60 periods.
    #[test]
    fn the_next_change_is_the_first_period_the_view_changes() {
        let grades = [
            Grade::Collapsed,
            Grade::Thin,
            Grade::Disputed,
            Grade::Established,
            Grade::Durable,
        ];
        let shipped = Windows {
            thin_rolloff: 1,
            disputed_expiry: 2,
            fade_every: 7,
            fade_out: 3,
        };
        let windows = [
            shipped,
            Windows {
                fade_every: 3,
                ..shipped
            },
            Windows {
                fade_every: 0,
                ..shipped
            },
        ];
        let mut histories = Vec::new();
        for &a in &grades {
            histories.push(vec![(0, a)]);
            for &b in &grades {
                for s in [1u64, 6, 7, 8, 14, 21] {
                    if a != b {
                        histories.push(vec![(0, a), (s, b)]);
                    }
                    for &c in &grades {
                        if a != b && b != c {
                            histories.push(vec![(0, a), (s, b), (s + 7, c)]);
                        }
                    }
                }
            }
        }
        let write = 5;
        for spans in histories {
            let g = spans.last().unwrap().1;
            let h = History::new(write, spans.clone()).unwrap();
            for w in &windows {
                for now in write..write + 60 {
                    assert_eq!(
                        next_change(&h, g, now, w),
                        first_change(&h, g, now, w, 60),
                        "{spans:?} at {now} every {}",
                        w.fade_every
                    );
                }
            }
        }
    }

    #[test]
    fn a_multiple_from_is_the_first_at_or_after() {
        assert_eq!(multiple_from(1, 7), 7);
        assert_eq!(multiple_from(7, 7), 7);
        assert_eq!(multiple_from(8, 7), 14);
        assert_eq!(multiple_from(0, 7), 0);
        assert_eq!(multiple_from(-1, 7), 0);
        assert_eq!(multiple_from(i64::MAX, 7), i64::MAX);
    }
}
