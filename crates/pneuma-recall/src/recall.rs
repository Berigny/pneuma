//! A recall call (contract, sections 3, 6 and 7): the caller, the
//! refusals, the lookup of the query's terms in the caller's scope, each
//! candidate read from the state, the answer, and the use fact.

use std::collections::BTreeMap;

use pneuma_grade::ticks;
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, Kind, Record, RecordId, Subject,
    SubjectType, Timestamp,
};
use pneuma_state::{Counted, State};
use pneuma_vault::{HitCheck, Ledger, Vault};

use crate::answer::{answer, Answer, Candidate, Search};
use crate::error::{RecallError, Refusal};
use crate::index::{ExactIndex, Scope};
use crate::query::Query;
use crate::terms::terms;

/// The clients the profile names.
pub const CLIENTS: [&str; 5] = ["claude-code", "codex-cli", "cursor", "desktop", "other"];

/// Who calls: a client, the project's scope key, which is the caller's
/// read scope by default (design 7, step 1), and the session a use fact
/// names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caller {
    /// The client.
    pub client: String,
    /// The project's scope key.
    pub scope: String,
    /// The calling session's key.
    pub session: String,
}

impl Caller {
    /// The read scope.
    pub fn read_scope(&self) -> Scope {
        Scope {
            client: self.client.clone(),
            scope: self.scope.clone(),
        }
    }

    /// Whether the client is one the profile names and both keys are 32
    /// lowercase hex digits.
    fn is_valid(&self) -> bool {
        CLIENTS.contains(&self.client.as_str()) && is_key(&self.scope) && is_key(&self.session)
    }
}

fn is_key(k: &str) -> bool {
    k.len() == 32 && k.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Where a hit is checked (foundation 3.3, `pneuma-vault`, "Hit
/// verification").
pub trait Verifier {
    /// Whether the record verifies: its entry checked at open or along the
    /// chain, its object's bytes, and its blob.
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError>;
}

/// The vault checks a hit with no proof: one object read, one decryption
/// and two hashes.
impl<L: Ledger> Verifier for Vault<L> {
    fn verified(&self, record: &RecordId) -> Result<bool, RecallError> {
        Ok(self.verify_hit(record)? == HitCheck::Verified)
    }
}

/// The use fact a call writes (design 7, "Use facts"): a `use` record of
/// the calling session, naming the client and every record id returned,
/// never the query's words. The caller writes it through the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UseFact {
    /// The record's id.
    pub id: RecordId,
    /// The record.
    pub record: Record,
}

/// A query that ran: its answer, and the use fact to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    /// The answer.
    pub answer: Answer,
    /// The use fact.
    pub use_fact: UseFact,
}

/// What a call gives (section 3.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The query was refused before any search; nothing was read and no
    /// use fact is written.
    Refused(Vec<Refusal>),
    /// The query ran.
    Answered(Box<Answered>),
}

/// Answer a query in the caller's scope as of the state's head, in the
/// period of the caller's clock `now` (sections 3 to 7). `bad-caller` for a
/// caller out of the profile's form, then the refusals, then `not-in-step`
/// when the index and the state are at different seqs.
pub fn recall(
    ix: &ExactIndex,
    state: &State,
    verify: &dyn Verifier,
    q: &Query,
    caller: &Caller,
    now: Timestamp,
) -> Result<Reply, RecallError> {
    if !caller.is_valid() {
        return Err(RecallError::BadCaller);
    }
    let refused = q.refusals();
    if !refused.is_empty() {
        return Ok(Reply::Refused(refused));
    }
    if ix.seq() != state.head() {
        return Err(RecallError::NotInStep);
    }
    let shipped = pneuma_decide::shipped()?;
    let mut distinct: Vec<String> = Vec::new();
    for t in terms(&q.text) {
        if !distinct.contains(&t) {
            distinct.push(t);
        }
    }
    let scope = caller.read_scope();
    let mut held: BTreeMap<&RecordId, usize> = BTreeMap::new();
    let mut unknown = 0;
    for t in &distinct {
        match ix.lookup(&scope, &ix.term_id(t)) {
            Some(ids) => {
                for id in ids {
                    *held.entry(id).or_default() += 1;
                }
            }
            None => unknown += 1,
        }
    }
    let period = period_of(now);
    let w = &shipped.decay.windows;
    let mut cands = Vec::new();
    for (id, n) in held {
        let (Some(v), Some(doc)) = (state.record(id), ix.doc(id)) else {
            continue;
        };
        let t =
            ticks(&v.history, period.0, w).map_err(|e| RecallError::Batch(e.code().to_string()))?;
        cands.push(Candidate {
            record: id.clone(),
            seq: v.seq,
            kind: v.kind,
            path: doc.path.clone(),
            matched: v.matched,
            written: v.written,
            grade: v.graded.grade,
            score: v.score,
            ticks: t,
            erased: v.erased,
            withdrawn: v.withdrawn,
            place: v.place.as_ref().map(|p| p.place.clone()),
            also: v.place.as_ref().map(|p| p.also.clone()).unwrap_or_default(),
            citations: v
                .items
                .iter()
                .filter(|(c, _)| *c == Counted::Citation)
                .count() as u64,
            terms: n,
        });
    }
    let search = Search {
        read: state.head(),
        now: period,
        place: q.place.clone(),
        includes: q.includes.clone(),
        filter: q.filter(),
        limit: q.limit,
        of: distinct.len(),
        unknown,
    };
    let a = answer(shipped, &search, &cands, &mut |id| verify.verified(id))?;
    let use_fact = use_fact(caller, now, &a)?;
    Ok(Reply::Answered(Box::new(Answered {
        answer: a,
        use_fact,
    })))
}

/// The use fact of an answer: the session as subject, the service as
/// actor, the caller's clock as `at`, and inline the client, the call and
/// the hits' ids; `inferred` is empty until the similarity half (F9.1b).
pub fn use_fact(caller: &Caller, now: Timestamp, a: &Answer) -> Result<UseFact, RecallError> {
    let hits = a.hits.iter().map(|h| Data::text(h.record.as_str()));
    let record = Record {
        kind: Kind::Use,
        subject: Subject {
            kind: SubjectType::Session,
            key: caller.session.clone(),
        },
        actor: Actor::Service,
        at: deterministic_at(now, &[]),
        prev: Vec::new(),
        content: Content::Inline(Data::map([
            ("client", Data::text(caller.client.as_str())),
            ("call", Data::text("recall")),
            ("hits", Data::set(hits)),
            ("inferred", Data::set([])),
        ])),
        data: Data::map(Vec::<(String, Data)>::new()),
    };
    let (id, _) = seal(&record).map_err(|_| RecallError::BadCaller)?;
    Ok(UseFact { id, record })
}
