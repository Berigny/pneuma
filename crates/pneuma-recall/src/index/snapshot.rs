//! Load the thin exact index through the vault's checked snapshot.

use std::collections::BTreeSet;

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
            if let Some(index) = Self::decode(&bytes, last, vault.term_key(), facts) {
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
        self.docs.insert(id, doc);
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
        let mut ids = BTreeSet::new();
        for field in fields {
            let id = RecordId::parse(field)?;
            if self.docs.get(&id)?.scope != scope || ids.last().is_some_and(|last| last >= &id) {
                return None;
            }
            ids.insert(id);
        }
        let terms = self.postings.entry(scope).or_default();
        if ids.is_empty()
            || terms
                .last_key_value()
                .is_some_and(|(last, _)| last >= &term)
        {
            return None;
        }
        terms.insert(term, ids);
        Some(())
    }
}

fn rule_hashes(shipped: &Shipped) -> [&str; 6] {
    shipped.sets().map(|set| set.hash())
}
