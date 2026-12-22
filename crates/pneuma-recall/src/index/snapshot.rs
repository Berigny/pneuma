//! Load the thin exact index through the vault's checked snapshot.

use pneuma_decide::Shipped;
use pneuma_profile::{FactLog, RecordId, Seq};
use pneuma_vault::{Key, Ledger, Vault, VaultError};

use std::collections::{BTreeMap, HashMap};

use super::{document, header, ExactIndex, Held, Scope, TextSource};
use crate::{RecallError, TermId};

/// Where a vault's usable exact index came from.
#[derive(Debug)]
pub enum OpenedIndex {
    /// The checked, authenticated snapshot decoded successfully.
    Loaded(ExactIndex),
    /// The intact vault had no usable snapshot and supplied a rebuild.
    Rebuilt(ExactIndex),
}

impl ExactIndex {
    /// Save the index built from this checked vault, under its current
    /// snapshot key and the hashes of the shipped rule sets.
    pub fn seal_snapshot<L: Ledger>(
        &self,
        vault: &mut Vault<L>,
        shipped: &Shipped,
    ) -> Result<(), RecallError> {
        if self.key.as_bytes() != vault.term_key().as_bytes() {
            return Err(VaultError::BadLayout.into());
        }
        vault.seal_index_snapshot(self.seq, &rule_hashes(shipped), self.bytes())?;
        Ok(())
    }

    /// Load an index from a vault after its normal open-time check. A
    /// stale, missing, unauthenticated or malformed snapshot rebuilds on
    /// an intact vault. A damaged log refuses both paths.
    pub fn open_snapshot<L: Ledger>(
        vault: &Vault<L>,
        shipped: &Shipped,
        texts: &dyn TextSource,
    ) -> Result<OpenedIndex, RecallError> {
        let facts = vault.facts();
        let last = facts.items().last().map_or(Seq(0), |item| item.seq);
        if let Some(bytes) = vault.open_index_snapshot(&rule_hashes(shipped))? {
            if let Some(mut index) = Self::decode(&bytes, last, vault.term_key(), facts) {
                index.shrink();
                return Ok(OpenedIndex::Loaded(index));
            }
        }
        Ok(OpenedIndex::Rebuilt(Self::rebuild(
            facts,
            last,
            texts,
            vault.term_key(),
        )?))
    }

    fn decode(bytes: &[u8], seq: Seq, key: &Key, log: &dyn FactLog) -> Option<Self> {
        if !bytes.ends_with(b"\n") {
            return None;
        }
        let rows = std::str::from_utf8(bytes)
            .ok()?
            .strip_prefix(&header(seq))?;
        let mut ix = Self::new(key);
        ix.seq = seq;
        let mut terms = Vec::new();
        for row in rows.split_terminator('\n') {
            match row.split_once(' ')? {
                ("doc", fields) if terms.is_empty() => ix.decode_doc(fields, log)?,
                ("term", fields) => terms.push(fields),
                _ => return None,
            }
        }
        ix.postings = take_postings(read_postings(&ix.docs, &terms)?)?;
        Some(ix)
    }

    fn decode_doc(&mut self, fields: &str, log: &dyn FactLog) -> Option<()> {
        let mut fields = fields.split(' ');
        let id = RecordId::parse(fields.next()?)?;
        let doc = document(log.by_id(&id)?)?;
        let seq = doc.seq.0.to_string();
        let expected = [
            seq.as_str(),
            doc.kind.name(),
            doc.path.as_deref().unwrap_or("-"),
            doc.scope.client.as_str(),
            doc.scope.scope.as_str(),
        ];
        if doc.seq > self.seq
            || !fields.eq(expected)
            || self
                .docs
                .last_key_value()
                .is_some_and(|(last, _)| last >= &id)
        {
            return None;
        }
        self.hold(&id, doc);
        Some(())
    }
}

/// One posting row and its handles.
type Posting = (Scope, TermId, Vec<usize>);

/// The postings of decoded rows, in the bytes' order: scopes do not go
/// back, and within a scope each term follows the last. Each scope's rows
/// are one run, built into its map at once.
fn take_postings(rows: Vec<Posting>) -> Option<BTreeMap<Scope, BTreeMap<TermId, Vec<usize>>>> {
    let mut postings = BTreeMap::new();
    let mut rows = rows.into_iter().peekable();
    while let Some((scope, term, handles)) = rows.next() {
        let mut run = vec![(term, handles)];
        while rows.peek().is_some_and(|(next, _, _)| *next == scope) {
            let (_, term, handles) = rows.next()?;
            if run.last().is_some_and(|(last, _)| last >= &term) {
                return None;
            }
            run.push((term, handles));
        }
        if postings
            .last_key_value()
            .is_some_and(|(last, _)| last > &scope)
        {
            return None;
        }
        postings.insert(scope, run.into_iter().collect());
    }
    Some(postings)
}

/// Decode the posting rows against the held documents. Each row depends
/// on the documents and itself alone, so the rows are split across the
/// machine's cores; they come back in the bytes' order, and any row that
/// does not decode refuses the whole snapshot, as one thread would.
fn read_postings(docs: &BTreeMap<RecordId, Held>, rows: &[&str]) -> Option<Vec<Posting>> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    // Each id is looked up by its text: one the documents hold is in the
    // form, so it needs no parse of its own.
    let docs: &HashMap<&str, &Held> = &docs.iter().map(|(id, held)| (id.as_str(), held)).collect();
    std::thread::scope(|scope| {
        let readers: Vec<_> = rows
            .chunks(part_len(rows.len(), cores))
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|row| read_posting(docs, row))
                        .collect::<Option<Vec<_>>>()
                })
            })
            .collect();
        let mut postings = Vec::with_capacity(rows.len());
        for reader in readers {
            match reader.join() {
                Ok(read) => postings.extend(read?),
                Err(panic) => std::panic::resume_unwind(panic),
            }
        }
        Some(postings)
    })
}

/// One posting row: its scope, its term, and the handles of its ids,
/// which must be held documents of that scope in strictly rising order.
fn read_posting(docs: &HashMap<&str, &Held>, fields: &str) -> Option<Posting> {
    let mut fields = fields.split(' ');
    let scope = Scope {
        client: fields.next()?.to_string(),
        scope: fields.next()?.to_string(),
    };
    let term = TermId::from_hex(fields.next()?)?;
    // Text orders as ids do.
    let mut last: Option<&str> = None;
    let mut handles = Vec::new();
    for field in fields {
        let held = docs.get(field)?;
        if held.doc.scope != scope || last.is_some_and(|last| last >= field) {
            return None;
        }
        handles.push(held.handle);
        last = Some(field);
    }
    if handles.is_empty() {
        return None;
    }
    handles.sort_unstable();
    handles.shrink_to_fit();
    Some((scope, term, handles))
}

/// How many rows each reader takes: the rows shared as evenly as can be
/// among the cores, at most [`MAX_READERS`] of them, and at least one.
fn part_len(rows: usize, cores: usize) -> usize {
    rows.div_ceil(cores.clamp(1, MAX_READERS)).max(1)
}

/// The most threads that decode one snapshot's posting rows.
const MAX_READERS: usize = 8;

fn rule_hashes(shipped: &Shipped) -> [&str; 6] {
    shipped.sets().map(|set| set.hash())
}

#[cfg(test)]
mod tests {
    use super::{header, ExactIndex, FactLog, Key, RecordId, Seq};
    use crate::MemTexts;
    use pneuma_match::Form;
    use pneuma_profile::{Actor, Content, Data, Kind, LogItem, Record, Subject, SubjectType};

    // The decoder only reads the checked facts. Give it two documents in
    // one scope and a third in another, all containing the same term.
    struct Facts([LogItem; 3]);

    impl Facts {
        fn new() -> Self {
            Self(std::array::from_fn(|i| {
                let seq = u64::try_from(i + 1).expect("three document seqs");
                LogItem {
                    seq: Seq(seq),
                    received_at: pneuma_evidence::time::parse("2026-12-01T00:00:00Z")
                        .expect("a fixture time"),
                    id: RecordId::parse(&format!("sha256:{seq:064x}")).expect("a record id"),
                    record: Record {
                        kind: Kind::Turn,
                        subject: Subject {
                            kind: SubjectType::SelfKey,
                            key: format!("{seq:032x}"),
                        },
                        actor: Actor::Service,
                        at: "2026-12-01T00:00:00.000Z".into(),
                        prev: Vec::new(),
                        content: Content::Blob {
                            hash: format!("sha256:{:064x}", 0),
                        },
                        data: Data::map([
                            ("client", Data::text("desktop")),
                            (
                                "scope",
                                Data::text(format!("{:032x}", if i < 2 { 1 } else { 2 })),
                            ),
                            ("path", Data::text("hook-stop")),
                        ]),
                    },
                }
            }))
        }

        fn index(&self) -> ExactIndex {
            let key = Key::new(&[7; 32]).expect("a synthetic term key");
            let mut texts = MemTexts::new();
            for item in &self.0 {
                texts.insert(item.id.clone(), vec![(Form::Text, "almond".into())]);
            }
            ExactIndex::rebuild(self, Seq(3), &texts, &key).expect("an index of three documents")
        }
    }

    impl FactLog for Facts {
        fn upto(&self, seq: Seq) -> &[LogItem] {
            &self.0[..self.0.partition_point(|item| item.seq <= seq)]
        }

        fn by_id(&self, id: &RecordId) -> Option<&LogItem> {
            self.0.iter().find(|item| &item.id == id)
        }
    }

    /// The fixture's three documents and a fourth after them, whose id
    /// sorts before theirs.
    struct Four(Vec<LogItem>);

    impl FactLog for Four {
        fn upto(&self, seq: Seq) -> &[LogItem] {
            &self.0[..self.0.partition_point(|item| item.seq <= seq)]
        }

        fn by_id(&self, id: &RecordId) -> Option<&LogItem> {
            self.0.iter().find(|item| &item.id == id)
        }
    }

    #[test]
    fn a_loaded_index_takes_later_records_as_a_rebuild_does() {
        let mut items = Facts::new().0.to_vec();
        let mut fourth = items[0].clone();
        fourth.seq = Seq(4);
        fourth.id = RecordId::parse(&format!("sha256:{:064x}", 0)).expect("a record id");
        items.push(fourth.clone());
        let log = Four(items);
        let key = Key::new(&[7; 32]).expect("a synthetic term key");
        let mut texts = MemTexts::new();
        for item in &log.0 {
            texts.insert(item.id.clone(), vec![(Form::Text, "almond".into())]);
        }
        let three = ExactIndex::rebuild(&log, Seq(3), &texts, &key).expect("three documents");
        let mut loaded = ExactIndex::decode(&three.bytes(), Seq(3), &key, &log)
            .expect("the canonical bytes decode");
        loaded.apply(&fourth, &texts).expect("the fourth applies");
        let rebuilt = ExactIndex::rebuild(&log, Seq(4), &texts, &key).expect("four documents");
        assert_eq!(loaded.bytes(), rebuilt.bytes());
        let scope = super::Scope {
            client: "desktop".into(),
            scope: format!("{:032x}", 1),
        };
        let almond = loaded.term_id("almond");
        assert_eq!(
            loaded.lookup(&scope, &almond),
            rebuilt.lookup(&scope, &almond)
        );
        assert_eq!(
            loaded
                .lookup(&scope, &almond)
                .expect("almond is held")
                .first(),
            Some(&&fourth.id)
        );
    }

    /// No posting, and not the list of ids, keeps spare capacity once the
    /// index is built or loaded: that capacity is memory Gate C counts.
    fn tight(ix: &ExactIndex) -> bool {
        ix.ids.capacity() == ix.ids.len()
            && ix
                .postings
                .values()
                .flat_map(|rows| rows.values())
                .all(|handles| handles.capacity() == handles.len())
    }

    #[test]
    fn a_built_or_loaded_index_keeps_no_spare_capacity() {
        let mut items = Facts::new().0.to_vec();
        // More records under one term than a vector's first growth steps.
        for n in 4..=37u64 {
            let mut item = items[0].clone();
            item.seq = Seq(n);
            item.id = RecordId::parse(&format!("sha256:{n:064x}")).expect("a record id");
            items.push(item);
        }
        let log = Four(items);
        let key = Key::new(&[7; 32]).expect("a synthetic term key");
        let mut texts = MemTexts::new();
        for item in &log.0 {
            texts.insert(item.id.clone(), vec![(Form::Text, "almond".into())]);
        }
        let built = ExactIndex::rebuild(&log, Seq(37), &texts, &key).expect("37 documents");
        assert!(tight(&built));
        let mut stepped = ExactIndex::new(&key);
        for item in log.upto(Seq(37)) {
            stepped.apply(item, &texts).expect("each item applies");
        }
        assert!(
            !tight(&stepped),
            "applying one at a time grows spare capacity"
        );
        let mut loaded = ExactIndex::decode(&built.bytes(), Seq(37), &key, &log)
            .expect("the canonical bytes decode");
        loaded.shrink();
        assert!(tight(&loaded));
    }

    #[test]
    fn posting_rows_are_shared_among_at_most_eight_readers_of_at_least_one_row() {
        assert_eq!(super::part_len(1000, 4), 250);
        assert_eq!(super::part_len(10, 4), 3);
        assert_eq!(super::part_len(1000, 64), 125);
        assert_eq!(super::part_len(5, 0), 5);
        assert_eq!(super::part_len(3, 16), 1);
        assert_eq!(super::part_len(0, 4), 1);
    }

    #[test]
    fn snapshot_decoder_requires_canonical_document_and_posting_rows() {
        let facts = Facts::new();
        let ix = facts.index();
        let canonical = String::from_utf8(ix.bytes()).unwrap();
        assert_eq!(
            ExactIndex::decode(canonical.as_bytes(), ix.seq, &ix.key, &facts),
            Some(ix.clone())
        );
        let prefix = header(ix.seq);
        let rows: Vec<_> = canonical.strip_prefix(&prefix).unwrap().lines().collect();
        let [first, second, third, term, other] = rows[..] else {
            panic!("the fixture gives three documents and two postings");
        };
        let wrong_metadata = first.replace("hook-stop", "paste");
        let (term_key, _) = term.rsplit_once(' ').unwrap();
        let (term_key, _) = term_key.rsplit_once(' ').unwrap();
        let [one, two, three] = facts.0.each_ref().map(|item| item.id.as_str());
        let foreign_document = format!("{term_key} {three}");
        let reversed_ids = format!("{term_key} {two} {one}");
        let cases: [(&str, &[&str]); 8] = [
            (
                "document metadata",
                &[&wrong_metadata, second, third, term, other],
            ),
            ("document order", &[second, first, third, term, other]),
            (
                "document after a posting",
                &[first, second, term, third, other],
            ),
            ("scope order", &[first, second, third, other, term]),
            (
                "posting in another scope",
                &[first, second, third, &foreign_document, other],
            ),
            (
                "posting record order",
                &[first, second, third, &reversed_ids, other],
            ),
            ("empty posting", &[first, second, third, term_key, other]),
            ("duplicate term", &[first, second, third, term, term, other]),
        ];
        for (case, rows) in cases {
            let bytes = format!("{prefix}{}\n", rows.join("\n"));
            assert!(
                ExactIndex::decode(bytes.as_bytes(), ix.seq, &ix.key, &facts).is_none(),
                "{case}"
            );
        }
    }

    fn scope(n: u8) -> super::Scope {
        super::Scope {
            client: "desktop".into(),
            scope: format!("{n:032x}"),
        }
    }

    fn term(n: u8) -> crate::TermId {
        crate::TermId::from_hex(&format!("{n:032x}")).expect("a term id")
    }

    #[test]
    fn decoded_postings_are_taken_in_order_and_refused_out_of_it() {
        let row = |s: u8, t: u8| (scope(s), term(t), vec![usize::from(t)]);
        let taken =
            super::take_postings(vec![row(1, 1), row(1, 2), row(1, 5), row(3, 1), row(3, 2)])
                .expect("rows in order");
        assert_eq!(taken.len(), 2);
        assert_eq!(
            taken[&scope(1)]
                .iter()
                .map(|(t, h)| (*t, h.clone()))
                .collect::<Vec<_>>(),
            vec![(term(1), vec![1]), (term(2), vec![2]), (term(5), vec![5])]
        );
        assert_eq!(taken[&scope(3)].len(), 2);
        assert_eq!(super::take_postings(Vec::new()), Some(Default::default()));
        // A term again or back within a scope, a scope back, and a scope
        // taken up again after another: each is refused.
        for rows in [
            vec![row(1, 2), row(1, 2)],
            vec![row(1, 2), row(1, 1)],
            vec![row(2, 1), row(1, 2)],
            vec![row(1, 1), row(2, 1), row(1, 2)],
        ] {
            assert_eq!(super::take_postings(rows), None);
        }
    }

    #[test]
    fn a_posting_row_names_held_records_of_its_scope_in_id_order_once_each() {
        let doc = |s: u8| crate::Doc {
            seq: Seq(1),
            kind: Kind::Turn,
            path: None,
            scope: scope(s),
        };
        let ids: Vec<String> = (1..=3).map(|n| format!("sha256:{n:064x}")).collect();
        let held: Vec<super::Held> = [(1, 2), (1, 0), (2, 1)]
            .into_iter()
            .map(|(s, handle)| super::Held {
                doc: doc(s),
                handle,
            })
            .collect();
        let docs: std::collections::HashMap<&str, &super::Held> =
            ids.iter().map(String::as_str).zip(&held).collect();
        let fields = |parts: &[&str]| {
            [scope(1).client, scope(1).scope, format!("{:032x}", 7)]
                .into_iter()
                .chain(parts.iter().map(|p| p.to_string()))
                .collect::<Vec<_>>()
                .join(" ")
        };
        let (got_scope, got_term, handles) =
            super::read_posting(&docs, &fields(&[&ids[0], &ids[1]])).expect("a good row");
        assert_eq!((got_scope, got_term), (scope(1), term(7)));
        // Handles sorted, with no spare capacity.
        assert_eq!(handles, vec![0, 2]);
        assert_eq!(handles.capacity(), handles.len());
        let unknown = format!("sha256:{:064x}", 9);
        for bad in [
            fields(&[]),
            fields(&[&ids[1], &ids[0]]),
            fields(&[&ids[0], &ids[0]]),
            fields(&[&ids[0], &ids[2]]),
            fields(&[&unknown]),
            fields(&[&ids[0][7..]]),
            fields(&[&ids[0].to_uppercase()]),
        ] {
            assert_eq!(super::read_posting(&docs, &bad), None, "{bad}");
        }
    }
}
