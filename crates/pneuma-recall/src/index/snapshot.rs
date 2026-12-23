//! Load the thin exact index through the vault's checked snapshot.

use pneuma_decide::Shipped;
use pneuma_profile::{FactLog, RecordId, Seq};
use pneuma_vault::{Key, Ledger, Vault, VaultError};

use std::collections::BTreeMap;

use super::{document, header, ExactIndex, Scope, TextSource, SAVED_FORMAT};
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
        vault.seal_index_snapshot(self.seq, &rule_hashes(shipped), self.saved())?;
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

    /// Read the saved form (contract section 2.3a). Any other format id,
    /// the text form's included, is not this form and gives nothing, so
    /// the caller rebuilds.
    fn decode(bytes: &[u8], seq: Seq, key: &Key, log: &dyn FactLog) -> Option<Self> {
        if !bytes.ends_with(b"\n") {
            return None;
        }
        let rows = std::str::from_utf8(bytes)
            .ok()?
            .strip_prefix(&header(SAVED_FORMAT, seq))?;
        let mut ix = Self::new(key);
        ix.seq = seq;
        let mut scopes = Vec::new();
        let mut terms = Vec::new();
        for row in rows.split_terminator('\n') {
            match row.split_once(' ')? {
                ("doc", fields) if scopes.is_empty() => ix.decode_doc(fields, log)?,
                ("scope", fields) => {
                    let (client, scope) = fields.split_once(' ')?;
                    scopes.push(Scope {
                        client: client.to_string(),
                        scope: scope.to_string(),
                    });
                }
                // A row stands under the last scope line before it.
                ("term", fields) => terms.push((scopes.len().checked_sub(1)?, fields)),
                _ => return None,
            }
        }
        // Records were held in id order, so a record's place is its handle.
        let places: Vec<&Scope> = ix.docs.values().map(|held| &held.doc.scope).collect();
        let read = read_postings(&places, &scopes, &terms)?;
        ix.postings = take_postings(scopes, read)?;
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

/// One posting row: the scope line it stands under, counted from 0, its
/// term and its handles.
type Posting = (usize, TermId, Vec<usize>);

/// The postings of decoded rows, in the bytes' order: each scope after
/// the one before it and with at least one row, and within a scope each
/// term after the last. Each scope's rows are built into its map at once.
fn take_postings(
    scopes: Vec<Scope>,
    rows: Vec<Posting>,
) -> Option<BTreeMap<Scope, BTreeMap<TermId, Vec<usize>>>> {
    if scopes.windows(2).any(|w| w[0] >= w[1]) {
        return None;
    }
    let mut postings = BTreeMap::new();
    let mut rows = rows.into_iter().peekable();
    for (at, scope) in scopes.into_iter().enumerate() {
        let mut run: Vec<(TermId, Vec<usize>)> = Vec::new();
        while rows.peek().is_some_and(|(under, _, _)| *under == at) {
            let (_, term, handles) = rows.next()?;
            if run.last().is_some_and(|(last, _)| *last >= term) {
                return None;
            }
            run.push((term, handles));
        }
        if run.is_empty() {
            return None;
        }
        postings.insert(scope, run.into_iter().collect());
    }
    // A row left over stands under no scope line in order.
    rows.next().is_none().then_some(postings)
}

/// Decode the posting rows against the held records' scopes, by place.
/// Each row depends on those and itself alone, so the rows are split
/// across the machine's cores; they come back in the bytes' order, and
/// any row that does not decode refuses the whole snapshot, as one thread
/// would.
fn read_postings(
    places: &[&Scope],
    scopes: &[Scope],
    rows: &[(usize, &str)],
) -> Option<Vec<Posting>> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|scope| {
        let readers: Vec<_> = rows
            .chunks(part_len(rows.len(), cores))
            .map(|part| {
                scope.spawn(move || {
                    part.iter()
                        .map(|(under, row)| {
                            let (term, handles) = read_posting(places, scopes.get(*under)?, row)?;
                            Some((*under, term, handles))
                        })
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

/// One posting row under `scope`: its term, then the places of its
/// records, the first as it is and each later one as what it adds to the
/// one before. Every place must be a held record of that scope, so the
/// handles come out in strictly rising order with none twice.
fn read_posting(places: &[&Scope], scope: &Scope, fields: &str) -> Option<(TermId, Vec<usize>)> {
    let mut fields = fields.split(' ');
    let term = TermId::from_hex(fields.next()?)?;
    let mut last: Option<usize> = None;
    let mut handles = Vec::new();
    for field in fields {
        let n = number(field)?;
        let place = match last {
            None => n,
            Some(_) if n == 0 => return None,
            Some(last) => last.checked_add(n)?,
        };
        if *places.get(place)? != scope {
            return None;
        }
        handles.push(place);
        last = Some(place);
    }
    if handles.is_empty() {
        return None;
    }
    handles.shrink_to_fit();
    Some((term, handles))
}

/// A whole number in its one decimal form: digits only, and no leading
/// zero but in `0` itself.
fn number(field: &str) -> Option<usize> {
    let digits = field.as_bytes();
    if digits.is_empty()
        || (digits.len() > 1 && digits[0] == b'0')
        || !digits.iter().all(u8::is_ascii_digit)
    {
        return None;
    }
    field.parse().ok()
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
        let mut loaded =
            ExactIndex::decode(&three.saved(), Seq(3), &key, &log).expect("the saved form decodes");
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

    #[test]
    fn the_saved_form_does_not_depend_on_the_order_records_were_applied() {
        // The fourth record is applied last and its id sorts first, so its
        // handle is 3 and its place among the record lines is 0.
        let mut items = Facts::new().0.to_vec();
        let mut fourth = items[0].clone();
        fourth.seq = Seq(4);
        fourth.id = RecordId::parse(&format!("sha256:{:064x}", 0)).expect("a record id");
        items.push(fourth);
        let log = Four(items);
        let key = Key::new(&[7; 32]).expect("a synthetic term key");
        let mut texts = MemTexts::new();
        for item in &log.0 {
            texts.insert(item.id.clone(), vec![(Form::Text, "almond".into())]);
        }
        let built = ExactIndex::rebuild(&log, Seq(4), &texts, &key).expect("four documents");
        let saved = String::from_utf8(built.saved()).unwrap();
        let almond = built.term_id("almond").to_hex();
        // Scope 1 holds the records at places 0, 1 and 2; scope 2 the last.
        assert!(saved.contains(&format!("term {almond} 0 1 1\n")), "{saved}");
        assert!(saved.ends_with(&format!("term {almond} 3\n")), "{saved}");
        let loaded = ExactIndex::decode(saved.as_bytes(), Seq(4), &key, &log)
            .expect("the saved form decodes");
        assert_eq!(loaded.bytes(), built.bytes());
        assert_eq!(loaded.saved(), built.saved());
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
        let mut loaded = ExactIndex::decode(&built.saved(), Seq(37), &key, &log)
            .expect("the saved form decodes");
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
    fn the_saved_form_writes_each_record_id_once_and_decodes_to_the_same_index() {
        let facts = Facts::new();
        let ix = facts.index();
        let almond = ix.term_id("almond").to_hex();
        let saved = String::from_utf8(ix.saved()).unwrap();
        let text = String::from_utf8(ix.bytes()).unwrap();
        // The identity lines but the first, and the record lines, are the
        // text form's own.
        let docs: Vec<&str> = text.lines().filter(|l| l.starts_with("doc ")).collect();
        let mut want: Vec<String> = vec![super::SAVED_FORMAT.to_string()];
        want.extend(text.lines().skip(1).take(4).map(str::to_string));
        want.extend(docs.iter().map(|l| l.to_string()));
        want.extend([
            format!("scope desktop {:032x}", 1),
            format!("term {almond} 0 1"),
            format!("scope desktop {:032x}", 2),
            format!("term {almond} 2"),
        ]);
        assert_eq!(saved.lines().collect::<Vec<_>>(), want);
        for item in &facts.0 {
            assert_eq!(saved.matches(item.id.as_str()).count(), 1);
        }
        let loaded = ExactIndex::decode(saved.as_bytes(), ix.seq, &ix.key, &facts)
            .expect("the saved form decodes");
        assert_eq!(loaded.bytes(), ix.bytes());
        assert_eq!(loaded.saved(), ix.saved());
    }

    #[test]
    fn the_text_form_and_other_format_ids_are_not_read_as_the_saved_form() {
        let facts = Facts::new();
        let ix = facts.index();
        // The text form is what the snapshot held before the saved form.
        assert_eq!(
            ExactIndex::decode(&ix.bytes(), ix.seq, &ix.key, &facts),
            None
        );
        let saved = String::from_utf8(ix.saved()).unwrap();
        for id in [super::super::INDEX_FORMAT, "pneuma-exact-index/2"] {
            let other = saved.replacen(super::SAVED_FORMAT, id, 1);
            assert_eq!(
                ExactIndex::decode(other.as_bytes(), ix.seq, &ix.key, &facts),
                None,
                "{id}"
            );
        }
        // Its rows under the text form's id are not that form either.
        assert_eq!(
            ExactIndex::decode(saved.as_bytes(), Seq(2), &ix.key, &facts),
            None
        );
    }

    #[test]
    fn snapshot_decoder_requires_canonical_document_and_posting_rows() {
        let facts = Facts::new();
        let ix = facts.index();
        let canonical = String::from_utf8(ix.saved()).unwrap();
        assert_eq!(
            ExactIndex::decode(canonical.as_bytes(), ix.seq, &ix.key, &facts),
            Some(ix.clone())
        );
        let prefix = header(super::SAVED_FORMAT, ix.seq);
        let rows: Vec<_> = canonical.strip_prefix(&prefix).unwrap().lines().collect();
        let [first, second, third, scope_one, term, scope_two, other] = rows[..] else {
            panic!("the fixture gives three documents and a posting in each of two scopes");
        };
        let wrong_metadata = first.replace("hook-stop", "paste");
        let (term_key, _) = term.split_at(term.len() - " 0 1".len());
        let row = |places: &str| format!("{term_key} {places}");
        let later = term.replace(&term_key[5..], &format!("{:032x}", u128::MAX));
        let other_scope = row("0 2");
        let twice = row("0 0");
        let past = row("0 1 2");
        let zero = row("0 01");
        let cases: Vec<(&str, Vec<&str>)> = vec![
            (
                "document metadata",
                vec![
                    &wrong_metadata,
                    second,
                    third,
                    scope_one,
                    term,
                    scope_two,
                    other,
                ],
            ),
            (
                "document order",
                vec![second, first, third, scope_one, term, scope_two, other],
            ),
            (
                "document after a scope",
                vec![first, second, scope_one, third, term, scope_two, other],
            ),
            (
                "scope order",
                vec![first, second, third, scope_two, other, scope_one, term],
            ),
            (
                "scope twice",
                vec![
                    first, second, third, scope_one, term, scope_one, &later, scope_two, other,
                ],
            ),
            (
                "scope with no row",
                vec![first, second, third, scope_one, scope_two, other],
            ),
            (
                "row under no scope",
                vec![
                    first, second, third, term, scope_one, term, scope_two, other,
                ],
            ),
            (
                "posting in another scope",
                vec![
                    first,
                    second,
                    third,
                    scope_one,
                    &other_scope,
                    scope_two,
                    other,
                ],
            ),
            (
                "a record twice",
                vec![first, second, third, scope_one, &twice, scope_two, other],
            ),
            (
                "a place past the last record",
                vec![first, second, third, scope_one, &past, scope_two, other],
            ),
            (
                "a leading zero",
                vec![first, second, third, scope_one, &zero, scope_two, other],
            ),
            (
                "empty posting",
                vec![first, second, third, scope_one, term_key, scope_two, other],
            ),
            (
                "duplicate term",
                vec![
                    first, second, third, scope_one, term, term, scope_two, other,
                ],
            ),
            (
                "an unknown line",
                vec![
                    first, second, third, scope_one, term, "note", scope_two, other,
                ],
            ),
        ];
        for (case, rows) in cases {
            let bytes = format!("{prefix}{}\n", rows.join("\n"));
            assert!(
                ExactIndex::decode(bytes.as_bytes(), ix.seq, &ix.key, &facts).is_none(),
                "{case}"
            );
        }
        // No final line end, and a blank line, are refused too.
        let cut = canonical.trim_end_matches('\n');
        assert!(ExactIndex::decode(cut.as_bytes(), ix.seq, &ix.key, &facts).is_none());
        let blank = format!("{canonical}\n");
        assert!(ExactIndex::decode(blank.as_bytes(), ix.seq, &ix.key, &facts).is_none());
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
        let row = |under: usize, t: u8| (under, term(t), vec![usize::from(t)]);
        let taken = super::take_postings(
            vec![scope(1), scope(3)],
            vec![row(0, 1), row(0, 2), row(0, 5), row(1, 1), row(1, 2)],
        )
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
        assert_eq!(
            super::take_postings(Vec::new(), Vec::new()),
            Some(Default::default())
        );
        // A term again or back within a scope, a scope back or again, a
        // scope with no row, and a row under no scope in order: each is
        // refused.
        for (scopes, rows) in [
            (vec![scope(1)], vec![row(0, 2), row(0, 2)]),
            (vec![scope(1)], vec![row(0, 2), row(0, 1)]),
            (vec![scope(2), scope(1)], vec![row(0, 1), row(1, 2)]),
            (vec![scope(1), scope(1)], vec![row(0, 1), row(1, 2)]),
            (vec![scope(1), scope(2)], vec![row(0, 1)]),
            (vec![scope(1), scope(2)], vec![row(1, 1)]),
            (
                vec![scope(1), scope(2)],
                vec![row(0, 1), row(1, 1), row(0, 2)],
            ),
            (vec![scope(1)], vec![row(0, 1), row(1, 1)]),
            (Vec::new(), vec![row(0, 1)]),
        ] {
            assert_eq!(super::take_postings(scopes, rows), None);
        }
    }

    #[test]
    fn a_posting_row_names_held_records_of_its_scope_by_rising_place_once_each() {
        // Records at places 0 to 3: scope 1, scope 2, scope 1, scope 1.
        let held = [scope(1), scope(2), scope(1), scope(1)];
        let places: Vec<&super::Scope> = held.iter().collect();
        let fields = |parts: &str| format!("{:032x} {parts}", 7);
        let (got, handles) =
            super::read_posting(&places, &scope(1), &fields("0 2 1")).expect("a good row");
        assert_eq!(got, term(7));
        // The places, with no spare capacity.
        assert_eq!(handles, vec![0, 2, 3]);
        assert_eq!(handles.capacity(), handles.len());
        assert_eq!(
            super::read_posting(&places, &scope(2), &fields("1")),
            Some((term(7), vec![1]))
        );
        for bad in [
            fields(""),
            fields("0 0"),
            fields("0 1"),
            fields("1"),
            fields("0 2 2"),
            fields("4"),
            fields("0 +2"),
            fields("0 02"),
            fields("0  2"),
            fields("0 2 "),
            fields("00"),
            fields("0 18446744073709551615"),
            fields("0 99999999999999999999"),
            format!("{:032x}", 7),
            format!("{:031x} 0", 7),
            format!("{:032X} 0", 0xab),
        ] {
            assert_eq!(super::read_posting(&places, &scope(1), &bad), None, "{bad}");
        }
    }

    #[test]
    fn a_number_has_one_decimal_form() {
        for (text, want) in [("0", Some(0)), ("7", Some(7)), ("120", Some(120))] {
            assert_eq!(super::number(text), want, "{text}");
        }
        for bad in ["", "00", "07", "+7", "-7", " 7", "7 ", "7a", "٧", "1e3"] {
            assert_eq!(super::number(bad), None, "{bad}");
        }
    }
}
