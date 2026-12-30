//! Verified use at the immediate text bridge. The caller supplies its own
//! observed returns, never a client's assertion that a match occurred.
//! Refusing credit must not lose the captured turn.
use std::collections::{BTreeMap, BTreeSet};

use pneuma_match::{citations, normalise, words};
use pneuma_place::PartKind;
use pneuma_profile::{Content, Data, Kind, Record, RecordId};
use pneuma_vault::{HitCheck, Ledger};

use crate::{batch::derived, decode_body, Capturer, ClosedTurn};

const MIN_WORDS: usize = 12;
const MAX_OTHER: usize = 2;

fn text(bytes: &[u8]) -> Option<String> {
    let parts = decode_body(bytes).ok()?;
    let [part] = &parts[..] else { return None };
    if part.kind != PartKind::Text {
        return None;
    }
    Some(std::str::from_utf8(&part.bytes).ok()?.to_owned())
}

fn includes(body: &str, span: &str) -> bool {
    // Equality at word boundaries rejects partial first or last words.
    let offsets: Vec<_> = words(body).collect();
    offsets.iter().enumerate().any(|(i, word)| {
        body[word.start..].starts_with(span)
            && offsets[i..]
                .binary_search_by_key(&(word.start + span.len()), |w| w.end)
                .is_ok()
    })
}

fn quoted(reply: &str, source: &str, competitors: &[&str], scope: &[&str]) -> bool {
    let terms: Vec<_> = words(source).collect();
    let reply_terms: Vec<_> = words(reply).collect();
    // A qualifying span stays unique when extended. For each matching
    // start only the longest common whole-word run needs the scope check.
    let mut matches = 0;
    for window in terms.windows(MIN_WORDS) {
        let start = window[0].start;
        let end = window[MIN_WORDS - 1].end;
        for r in reply_terms.windows(MIN_WORDS) {
            let at = r[0].start;
            if source[start..end] != reply[at..r[MIN_WORDS - 1].end] {
                continue;
            }
            // Bound work on highly repetitive input. Exhaustion cannot
            // establish uniqueness, so it never supplies quote evidence.
            matches += 1;
            if matches > 32 {
                return false;
            }
            let mut last = end;
            let i = terms.partition_point(|w| w.end <= end);
            let j = reply_terms.partition_point(|w| w.end <= r[MIN_WORDS - 1].end);
            for (a, b) in terms[i..].iter().zip(&reply_terms[j..]) {
                if source[last..a.end] != reply[at + (last - start)..b.end] {
                    break;
                }
                last = a.end;
            }
            let span = &source[start..last];
            if !competitors.iter().any(|s| includes(s, span))
                && scope
                    .iter()
                    .filter(|s| includes(s, span))
                    .take(MAX_OTHER + 1)
                    .count()
                    <= MAX_OTHER
            {
                return true;
            }
        }
    }
    false
}

pub(crate) fn checks<L: Ledger>(
    capturer: &Capturer<'_, L>,
    turn: &ClosedTurn,
    reply: &RecordId,
    bytes: &[u8],
    returned: &[(RecordId, String)],
) -> Vec<Record> {
    let Some(body) = text(bytes) else {
        return Vec::new();
    };
    let cited = citations(&body);
    let body = normalise(&body);
    let vault = capturer.vault();
    let mut scope = BTreeMap::new();
    let mut hits = BTreeSet::new();
    for (id, _) in returned {
        if !hits.insert(id.clone()) {
            return Vec::new();
        }
    }
    // This bounded path is for isolated, text-only projects. An unavailable
    // scope member could hide a common span. Never count a partial scan.
    let mut total = 0;
    let mut eligible = BTreeSet::new();
    if body.len() > 8192 || hits.len() > 16 {
        return Vec::new();
    }
    for item in vault.facts().items() {
        let record = &item.record;
        // Under recount a match is an observation, even when the evidence
        // rules currently refuse the citation. A later human clearance
        // can reconsider it. A missing match can never be manufactured.
        if !capturer.state().recounts_uses()
            && record.kind == Kind::Taint
            && record.subject.key == turn.session
        {
            return Vec::new();
        }
        if !matches!(record.content, Content::Blob { .. }) {
            continue;
        }
        let Some(project) = record.data.get("scope").and_then(Data::as_text) else {
            return Vec::new();
        };
        if project != turn.scope {
            continue;
        }
        if !matches!(record.kind, Kind::Turn | Kind::Prompt)
            || !matches!(vault.verify_hit(&item.id), Ok(HitCheck::Verified))
        {
            return Vec::new();
        }
        let Ok((_, Some(bytes))) = vault.open_blob(&item.id) else {
            return Vec::new();
        };
        let Some(plain) = text(&bytes) else {
            return Vec::new();
        };
        total += plain.len();
        if total > 1_048_576 || scope.len() >= 4096 {
            return Vec::new();
        }
        if hits.contains(&item.id) {
            if record.data.get("screen") != Some(&crate::ScreenCounts::default().data()) {
                return Vec::new();
            }
            // A returned prompt can defeat uniqueness but has no grade.
            if record.kind == Kind::Turn {
                let Some(view) = capturer.view(&item.id) else {
                    return Vec::new();
                };
                if view.erased || view.withdrawn || view.tainted {
                    return Vec::new();
                }
                eligible.insert(item.id.clone());
            }
        }
        scope.insert(item.id.clone(), plain);
    }
    if returned.iter().any(|(id, shown)| {
        scope
            .get(id)
            .is_none_or(|s| s.trim() != shown || s.len() > 8192)
    }) || turn.versions[0].captured.screen != crate::ScreenCounts::default()
    {
        return Vec::new();
    }
    for plain in scope.values_mut() {
        *plain = normalise(plain);
    }
    let mut out = Vec::new();
    for id in &eligible {
        let others: Vec<_> = scope
            .iter()
            .filter(|(k, _)| *k != id)
            .map(|(_, s)| s.as_str())
            .collect();
        let rivals: Vec<_> = hits
            .iter()
            .filter(|k| *k != id)
            .map(|k| scope[k].as_str())
            .collect();
        let how = if quoted(&body, &scope[id], &rivals, &others) {
            "quote-match"
        } else if cited.iter().any(|c| c == id.as_str()) {
            "id-match"
        } else {
            continue;
        };
        for (subject, check, target) in [(reply, how, id), (id, "verified", reply)] {
            out.push(derived(
                turn,
                Kind::Check,
                subject,
                Data::map([
                    ("check", Data::text(check)),
                    ("record", Data::List(vec![Data::text(target.as_str())])),
                ]),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: &str = "One two three four five six seven eight nine ten eleven twelve";

    #[test]
    fn boundaries_competitors_and_scope() {
        assert!(quoted(A, A, &[], &[A, A]));
        assert!(!quoted(A, A, &[A], &[A]));
        assert!(!quoted(A, A, &[], &[A, A, A]));
        assert!(!quoted(&format!("x{A}"), A, &[], &[]));
        assert!(!quoted(&format!("{A}x"), A, &[], &[]));
        assert!(!quoted(&A[4..], A, &[], &[]));
        let longer = format!("{A} thirteen");
        assert!(quoted(&longer, &longer, &[A], &[A, A, A]));
        assert!(quoted(
            "甲乙丙丁戊己庚辛壬癸甲乙",
            "甲乙丙丁戊己庚辛壬癸甲乙",
            &[],
            &[]
        ));
    }
}
