//! Shared application projection. The caller owns admission and the read
//! boundary. Postings carry no text, permissions or evidence of correctness.
use super::*;
use pneuma_lattice::{Category, Place};
use pneuma_recall::{Doc, ReadIndex, Scope};
use pneuma_walks::{check_steps, derive_walk, Open, Verdict};
use std::collections::BTreeMap;

// The row number belongs only to this admitted projection. Never encode
// it in receipts, reuse it across cuts or infer it from the log sequence.
#[cfg(feature = "trial-lookup")]
struct Binding {
    id: RecordId,
    seq: Seq,
    log_row: Option<usize>,
}

pub(crate) struct Projection {
    #[cfg(feature = "trial-lookup")]
    bindings: Option<Vec<Binding>>,
    index: ReadIndex,
    scope: Scope,
}

impl Projection {
    fn new(key: &Key, scope: &str) -> Self {
        Self {
            #[cfg(feature = "trial-lookup")]
            bindings: Some(Vec::new()),
            index: ReadIndex::new(key),
            scope: Scope {
                client: Client::Other.name().into(),
                scope: scope.into(),
            },
        }
    }

    fn add(&mut self, id: &RecordId, seq: Seq, kind: Kind, text: &str) -> Result<(), BridgeError> {
        self.add_at(id, seq, kind, text, None)
    }

    fn add_at(
        &mut self,
        id: &RecordId,
        seq: Seq,
        kind: Kind,
        text: &str,
        _log_row: Option<usize>,
    ) -> Result<(), BridgeError> {
        let doc = Doc {
            seq,
            kind,
            scope: self.scope.clone(),
            path: None,
        };
        self.index
            .insert(id, doc, text)
            .then_some(())
            .ok_or(BridgeError::TrialCut)?;
        #[cfg(feature = "trial-lookup")]
        if let Some(bindings) = &mut self.bindings {
            bindings.push(Binding {
                id: id.clone(),
                seq,
                log_row: _log_row,
            });
        }
        Ok(())
    }

    fn hits(&self, query: &str) -> BTreeMap<&RecordId, usize> {
        self.index.matches(&self.scope, query)
    }

    #[cfg(feature = "trial-lookup")]
    fn visit(&self, query: &str) -> Result<Vec<(&Binding, usize)>, BridgeError> {
        let bindings = self.bindings.as_ref().ok_or(BridgeError::TrialCut)?;
        let mut result = Vec::new();
        let mut refused = false;
        self.index
            .visit_matches(&self.scope, query, |offset, id, n| {
                match bindings.get(offset) {
                    Some(binding) if binding.id == *id => result.push((binding, n)),
                    _ => refused = true,
                }
            });
        if refused {
            return Err(BridgeError::TrialCut);
        }
        Ok(result)
    }

    fn ranked(&self, query: &str) -> Result<Vec<&RecordId>, BridgeError> {
        #[cfg(feature = "trial-lookup")]
        if self.bindings.is_some() {
            let mut rows = self.visit(query)?;
            // Match the stable map order for duplicate sequence numbers.
            rows.sort_unstable_by(|(a, na), (b, nb)| {
                (nb, b.seq).cmp(&(na, a.seq)).then_with(|| a.id.cmp(&b.id))
            });
            return Ok(rows.into_iter().map(|(row, _)| &row.id).collect());
        }
        let mut hits: Vec<_> = self.hits(query).into_iter().collect();
        hits.sort_by_key(|(id, count)| {
            std::cmp::Reverse((*count, self.index.doc(id).map(|doc| doc.seq)))
        });
        Ok(hits.into_iter().map(|(id, _)| id).collect())
    }

    fn candidates<'a>(
        &self,
        vault: &'a Vault<SqliteLog>,
        query: &str,
        all: bool,
        mut take: impl FnMut(&'a pneuma_profile::LogItem, usize),
    ) -> Result<(), BridgeError> {
        #[cfg(feature = "trial-lookup")]
        if self.bindings.is_some() && !all {
            let items = vault.facts().items();
            for (binding, n) in self.visit(query)? {
                let item = items
                    .get(binding.log_row.ok_or(BridgeError::TrialCut)?)
                    .filter(|item| item.id == binding.id && item.seq == binding.seq)
                    .ok_or(BridgeError::TrialCut)?;
                take(item, n);
            }
            return Ok(());
        }
        let mut hits = self.hits(query);
        if all {
            hits.extend(vault.facts().items().iter().map(|item| (&item.id, 0)));
        }
        for (id, count) in hits {
            take(vault.facts().by_id(id).ok_or(BridgeError::TrialCut)?, count);
        }
        Ok(())
    }
}

// Each call is confined to a single verified session or project snapshot.
// Only original identities leave the projection, never a new declaration.
pub(crate) fn focus<'a>(
    vault: &Vault<SqliteLog>,
    position: &str,
    query: &str,
    texts: impl IntoIterator<Item = (&'a str, &'a str, String)>,
) -> Result<Vec<String>, BridgeError> {
    let mut projection = Projection::new(vault.term_key(), position);
    let mut rows = BTreeMap::new();
    // An owner declaration is an attested event. Its linked payload,
    // not the event, is the profile record with a seq and stored kind.
    for (raw, citation, text) in texts {
        let id = RecordId::parse(raw).ok_or(BridgeError::TrialCut)?;
        let item = vault.facts().by_id(&id).ok_or(BridgeError::TrialCut)?;
        projection.add(&id, item.seq, item.record.kind, &text)?;
        rows.insert(id, citation);
    }
    Ok(projection
        .ranked(query)?
        .into_iter()
        .map(|id| rows[id].to_owned())
        .collect())
}

// A lawful walk supports grouping, never the truth of a statement. The
// shipped opening set is the same one used by capture. A placement claim
// cannot open its own parents.
fn checked_subject(
    place: Place,
    linked: u32,
    constraint: bool,
    adaptation: bool,
    open: &Open,
) -> bool {
    if !constraint || !adaptation {
        return false;
    }
    // Each ancestor must itself be reachable under the opening set.
    // The native walk includes the centre pass and exit at each hop.
    place.category().lineage().all(|level| open.is_open(level))
        && matches!(
            check_steps(
                &derive_walk(place, linked, constraint, adaptation),
                open,
                constraint,
                adaptation
            ),
            Verdict::Lawful
        )
}

fn subjects(view: &pneuma_state::RecordView, open: &Open) -> BTreeSet<Category> {
    let Some(places) = &view.place else {
        return BTreeSet::new();
    };
    if view.standing.disputed || view.tainted || view.withdrawn || view.erased {
        return BTreeSet::new();
    }
    std::iter::once(&places.place)
        .chain(&places.also)
        .filter_map(|name| Place::parse(name))
        .filter(|place| {
            let c = view.counts.constraint > 0;
            let a = view.counts.adaptation > 0;
            checked_subject(*place, view.counts.linked, c, a, open)
        })
        .map(Place::category)
        .collect()
}

// Memoise failure as well as success. Nothing here survives one read.
#[derive(Default)]
struct Bodies(BTreeMap<RecordId, Option<String>>);
impl Bodies {
    fn get(&mut self, vault: &Vault<SqliteLog>, id: &RecordId) -> Option<&str> {
        self.0
            .entry(id.clone())
            .or_insert_with(|| open_record_text(vault, id))
            .as_deref()
            .filter(|s| !s.is_empty() && !session_read::private_instruction(s))
    }

    fn admitted(
        &mut self,
        vault: &Vault<SqliteLog>,
        item: &pneuma_profile::LogItem,
    ) -> Option<&str> {
        if item.record.kind == Kind::Turn {
            let [source] = item.record.data.get("prompt")?.as_list()? else {
                return None;
            };
            let id = RecordId::parse(source.as_text()?)?;
            let prompt = &vault.facts().by_id(&id)?.record;
            if prompt.kind != Kind::Prompt
                || trial_field(&prompt.data, "scope") != Some(SCOPE)
                || trial_field(&prompt.data, "session") != trial_field(&item.record.data, "session")
            {
                return None;
            }
            self.get(vault, &id)?;
        }
        self.get(vault, &item.id)
    }
}

#[derive(Default)]
pub(super) struct Cache {
    // One actor owns one vault with a fixed client and scope. This cache
    // never serves sealed declarations or the session-only suffix.
    saved: Option<(pneuma_store::Head, bool, Projection)>,
    #[cfg(test)]
    pub(super) last_sources: usize,
    #[cfg(all(test, feature = "trial-lookup"))]
    reference_map: bool,
}

fn allowed(c: &Capturer<'_, SqliteLog>, item: &pneuma_profile::LogItem, evidence: bool) -> bool {
    let r = &item.record;
    if !matches!(r.content, Content::Blob { .. }) || trial_field(&r.data, "scope") != Some(SCOPE) {
        return false;
    }
    match r.kind {
        Kind::Prompt => true,
        Kind::Turn => c.view(&item.id).is_some_and(|v| {
            if v.erased || v.withdrawn || v.tainted {
                return false;
            }
            // The opt-in use experiment also checks direct quotations of
            // a captured transcript. An immature hook reply is context
            // only. Imported and aged-out records cannot take this path.
            let transcript = v.state == pneuma_grade::RecallState::Never
                && trial_field(&r.data, "path") == Some("hook-stop");
            !evidence
                || (!v.standing.disputed
                    && (v.state == pneuma_grade::RecallState::In || transcript))
        }),
        _ => false,
    }
}

#[cfg(test)]
#[derive(Default, Serialize)]
pub(super) struct ReadTiming {
    pub(super) head_start_us: u128,
    pub(super) projection_build_us: Option<u128>,
    pub(super) lookup_rank_us: u128,
    pub(super) source_check_and_excerpt_us: u128,
    pub(super) head_finish_us: u128,
}

#[cfg(test)]
struct ReadClock<'a> {
    at: Instant,
    timing: &'a mut ReadTiming,
}

#[cfg(test)]
impl ReadClock<'_> {
    fn boundary(&mut self, finish: impl FnOnce(&mut ReadTiming, u128)) {
        let now = Instant::now();
        finish(self.timing, now.duration_since(self.at).as_micros());
        self.at = now;
    }
}

impl Cache {
    #[cfg(all(test, feature = "trial-lookup"))]
    pub(super) fn reference() -> Self {
        Self {
            reference_map: true,
            ..Self::default()
        }
    }

    pub(super) fn read(
        &mut self,
        c: &Capturer<'_, SqliteLog>,
        req: RecallRequest,
        bound: bool,
        search: bool,
    ) -> Result<RecallResponse, BridgeError> {
        self.read_inner(
            c,
            req,
            bound,
            search,
            #[cfg(test)]
            None,
        )
    }

    #[cfg(test)]
    pub(super) fn read_timed(
        &mut self,
        c: &Capturer<'_, SqliteLog>,
        req: RecallRequest,
    ) -> (Result<RecallResponse, BridgeError>, ReadTiming) {
        let mut timing = ReadTiming::default();
        let result = self.read_inner(c, req, true, true, Some(&mut timing));
        (result, timing)
    }

    fn read_inner(
        &mut self,
        c: &Capturer<'_, SqliteLog>,
        req: RecallRequest,
        bound: bool,
        search: bool,
        #[cfg(test)] timing: Option<&mut ReadTiming>,
    ) -> Result<RecallResponse, BridgeError> {
        #[cfg(test)]
        let mut clock = timing.map(|timing| ReadClock {
            at: Instant::now(),
            timing,
        });
        let vault = c.vault();
        let head = session_read::checked_head(vault)?;
        #[cfg(test)]
        if let Some(clock) = &mut clock {
            clock.boundary(|time, us| time.head_start_us = us);
        }
        let mut bodies = Bodies::default();
        let evidence = bound && !search;
        if self
            .saved
            .as_ref()
            .is_none_or(|(at, mode, _)| *at != head || *mode != evidence)
        {
            self.saved = None;
            let mut ix = Projection::new(vault.term_key(), SCOPE);
            #[cfg(all(test, feature = "trial-lookup"))]
            if self.reference_map || std::env::var_os("PNEUMA_TEST_REFERENCE_SEARCH").is_some() {
                ix.bindings = None;
            }
            for (row, item) in vault
                .facts()
                .items()
                .iter()
                .enumerate()
                .filter(|(_, item)| allowed(c, item, evidence))
            {
                if let Some(text) = bodies.admitted(vault, item) {
                    ix.add_at(&item.id, item.seq, item.record.kind, text, Some(row))?;
                }
            }
            self.saved = Some((head.clone(), evidence, ix));
            #[cfg(test)]
            if let Some(clock) = &mut clock {
                clock.boundary(|time, us| time.projection_build_us = Some(us));
            }
        }
        let ix = &self.saved.as_ref().ok_or(BridgeError::TrialCut)?.2;
        let terms: BTreeSet<_> = pneuma_recall::terms(&req.query).into_iter().collect();
        let all = req.query.trim().is_empty() && (!bound || search);
        let distinct = terms.len();
        let mut ranked = Vec::new();
        let mut focus = BTreeSet::new();
        let open = Open::none();
        ix.candidates(vault, &req.query, all, |item, count| {
            let id = &item.id;
            if !allowed(c, item, bound && !search) {
                return;
            }
            let view = c.view(id);
            let classes = view.map(|v| subjects(v, &open)).unwrap_or_default();
            if count > 0 && count == distinct {
                focus.extend(classes.iter().copied());
            }
            ranked.push((item, count, classes, view));
        })?;
        // A shared subject breaks ties only among exact hits. Unknown
        // placements remain candidates and never grant access to a peer.
        ranked.sort_by_key(|(item, count, classes, view)| {
            std::cmp::Reverse((
                *count,
                !classes.is_disjoint(&focus),
                view.map_or(0, |v| v.score),
                item.seq,
            ))
        });
        #[cfg(test)]
        if let Some(clock) = &mut clock {
            clock.boundary(|time, us| time.lookup_rank_us = us);
        }
        let mut records = Vec::new();
        for (item, _, _, view) in ranked {
            if records.len() >= req.limit {
                break;
            }
            let Some(text) = bodies.admitted(vault, item) else {
                continue;
            };
            let excerpt = if search {
                search_excerpt(text, &terms)
            } else {
                text.chars().take(1500).collect()
            };
            let matched_terms = search.then(|| {
                let visible: BTreeSet<_> = pneuma_recall::terms(&excerpt).into_iter().collect();
                visible.intersection(&terms).take(8).cloned().collect()
            });
            records.push(RecalledRecord {
                matched_terms,
                id: item.id.to_string(),
                kind: if item.record.kind == Kind::Prompt {
                    "prompt"
                } else {
                    "turn"
                }
                .into(),
                text: excerpt,
                grade: view.map(|v| v.graded.grade.name().to_string()),
                score: view.map(|v| v.score.to_string()),
                context_only: view.is_none_or(|v| {
                    v.state != pneuma_grade::RecallState::In || v.standing.disputed
                }),
            });
        }
        #[cfg(test)]
        if let Some(clock) = &mut clock {
            clock.boundary(|time, us| time.source_check_and_excerpt_us = us);
        }
        if session_read::checked_head(vault)? != head {
            self.saved = None;
            return Err(BridgeError::TrialCut);
        }
        // A transient failure can hide a source without moving the log
        // head. Do not turn that absence into a cached negative lookup.
        if bodies.0.values().any(Option::is_none) {
            self.saved = None;
        }
        #[cfg(test)]
        {
            if let Some(clock) = &mut clock {
                clock.boundary(|time, us| time.head_finish_us = us);
            }
            self.last_sources = bodies.0.len();
        }
        Ok(RecallResponse {
            query: req.query,
            records,
            receipt: None,
            next_turn: None,
        })
    }
}

#[cfg(test)]
mod probes;

#[cfg(test)]
mod subject_distance;
