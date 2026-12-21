//! Load the thin exact index through the vault's checked snapshot.

use pneuma_decide::Shipped;
use pneuma_profile::{FactLog, RecordId, Seq};
use pneuma_vault::{Key, Ledger, Vault, VaultError};

use super::{document, header, ExactIndex, Scope, TextSource};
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
        for row in rows.split_terminator('\n') {
            match row.split_once(' ')? {
                ("doc", fields) if ix.postings.is_empty() => ix.decode_doc(fields, log)?,
                ("term", fields) => ix.decode_posting(fields)?,
                _ => return None,
            }
        }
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

    fn decode_posting(&mut self, fields: &str) -> Option<()> {
        let mut fields = fields.split(' ');
        let scope = Scope {
            client: fields.next()?.to_string(),
            scope: fields.next()?.to_string(),
        };
        let term = TermId::from_hex(fields.next()?)?;
        if self
            .postings
            .last_key_value()
            .is_some_and(|(last, _)| last > &scope)
        {
            return None;
        }
        let mut last: Option<RecordId> = None;
        let mut handles = Vec::new();
        for field in fields {
            let id = RecordId::parse(field)?;
            let held = self.docs.get(&id)?;
            if held.doc.scope != scope || last.as_ref().is_some_and(|last| last >= &id) {
                return None;
            }
            handles.push(held.handle);
            last = Some(id);
        }
        handles.sort_unstable();
        let terms = self.postings.entry(scope).or_default();
        if handles.is_empty()
            || terms
                .last_key_value()
                .is_some_and(|(last, _)| last >= &term)
        {
            return None;
        }
        terms.insert(term, handles);
        Some(())
    }
}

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
}
