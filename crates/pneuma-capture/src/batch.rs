//! One closed turn, or a late delivery, as its write batch (contract
//! section 5): a pure
//! function of the turn's ids, keys, content hashes and screen counts, the
//! fact log's head before the batch, the capturer's clock reading and the
//! shipped place set. The vectors pin it.

use std::collections::BTreeSet;

use pneuma_decide::Shipped;
use pneuma_place::{Open, Part, PartKind};
use pneuma_profile::{
    deterministic_at, period_of, seal, Actor, Content, Data, Kind, Record, RecordId, Seq, Subject,
    SubjectType, Timestamp,
};

use crate::error::CaptureError;
use crate::event::{Client, How, Label, Origin};
use crate::streams::ScreenCounts;

/// The capture path a reply arrived by: the profile's `path`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CapturePath {
    /// The client's stop hook.
    HookStop,
    /// The client's display hook.
    DisplayHook,
    /// The person's paste (contract section 8.2).
    Paste,
    /// A capture card (contract section 8.3).
    Card,
}

impl CapturePath {
    /// Every path capture writes, in the contract's order.
    pub const ALL: [CapturePath; 4] = [
        CapturePath::HookStop,
        CapturePath::DisplayHook,
        CapturePath::Paste,
        CapturePath::Card,
    ];

    /// The profile's name.
    pub fn name(self) -> &'static str {
        match self {
            CapturePath::HookStop => "hook-stop",
            CapturePath::DisplayHook => "display-hook",
            CapturePath::Paste => "paste",
            CapturePath::Card => "card",
        }
    }

    /// The path of this name.
    pub fn from_name(name: &str) -> Option<CapturePath> {
        Self::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// What every blob record of a batch carries: its own key, its blob's
/// content hash, the turn key, its provenance labels, its screen counts
/// and whether it was delivered late.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Captured {
    /// Its `self` subject key: 32 lowercase hex, random.
    pub key: String,
    /// `content.hash` of its blob's plaintext.
    pub hash: String,
    /// The turn's key: 32 lowercase hex, random, one per client turn id.
    pub turn: String,
    /// The provenance items the client's data gave.
    pub labels: BTreeSet<Label>,
    /// Its screen counts.
    pub screen: ScreenCounts,
    /// A delivery for a turn the session's end or the idle timeout closed
    /// before it arrived: its profile data's `flags` hold `late`.
    pub late: bool,
}

/// A prompt not yet in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewPrompt {
    /// The record's fields.
    pub captured: Captured,
    /// Who wrote it.
    pub origin: Origin,
}

/// A prompt a batch names: new, so the batch writes it, or held, so the
/// batch names the record the vault holds for its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PromptRef {
    /// Written in this batch.
    New(NewPrompt),
    /// Already in the log.
    Held(RecordId),
}

/// A captured reply: a version of the turn's reply, or a display copy
/// kept as its own capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The record's fields.
    pub captured: Captured,
    /// The path it arrived by.
    pub path: CapturePath,
    /// Its declared parts, in body order, which its default place reads.
    pub parts: Vec<PartKind>,
    /// For the person's edit or paste, the person's id, `human:<32 hex>`:
    /// the record's actor. None for the service's.
    pub person: Option<String>,
}

/// A version a batch names: the batch's own version `i`, or a record
/// already in the log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Ref {
    /// The batch's own version, by its index in [`ClosedTurn::versions`].
    In(usize),
    /// A record in the log.
    Held(RecordId),
}

/// The fact log's last item before the batch: the seq an event of the batch
/// reads at, and its `received_at` (profile contract, section 11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Head {
    /// Its seq.
    pub seq: Seq,
    /// Its `received_at`.
    pub received_at: Timestamp,
}

/// Why a parent the client named is treated as not given (contract
/// section 10): the session record's `why-not`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum NotGiven {
    /// The chain of parents the client reported comes back to a session it
    /// passed.
    Loop,
    /// The app wrote no record of the parent session before.
    NeverCaptured,
}

impl NotGiven {
    /// The two, in the order of their names.
    pub const ALL: [NotGiven; 2] = [NotGiven::Loop, NotGiven::NeverCaptured];

    /// The record's `why-not` name.
    pub fn name(self) -> &'static str {
        match self {
            NotGiven::Loop => "loop",
            NotGiven::NeverCaptured => "never-captured",
        }
    }

    /// The reason of this name.
    pub fn from_name(name: &str) -> Option<NotGiven> {
        NotGiven::ALL.into_iter().find(|n| n.name() == name)
    }
}

/// A session's record, written with its first hook capture (contract
/// section 10): its parent as the client reported it, a reported fact.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lineage {
    /// How the client says the session was made from its parent; none when
    /// it named no parent, so the record says `not-given`.
    pub how: Option<How>,
    /// The parent session's key, when the app captured that session before
    /// and the chain the client reported does not loop; none otherwise.
    pub parent: Option<String>,
    /// Why a parent the client named is treated as not given.
    pub why_not: Option<NotGiven>,
    /// Whether the client gives the turn before each turn, so a turn the
    /// app missed can be seen (contract section 11): the record's `gaps`,
    /// `visible` or `hidden`.
    pub gaps: bool,
}

/// The likely cause of a gap (contract section 11): the `not-captured`
/// record's `cause`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum GapCause {
    /// The capturer was not running when the turns were made: it met the
    /// session first after them, and nothing was captured before it ran.
    AppNotRunning,
    /// The project's capture was turned off since the session's turn
    /// before the gap.
    CaptureOff,
    /// The capturer was running, with capture on, and met the session
    /// before: a hook's delivery was lost.
    HookLost,
    /// None of these can be told: the capturer met the session first after
    /// the turns, and an earlier run may have captured them.
    Unknown,
}

impl GapCause {
    /// The four, in the order of their names.
    pub const ALL: [GapCause; 4] = [
        GapCause::AppNotRunning,
        GapCause::CaptureOff,
        GapCause::HookLost,
        GapCause::Unknown,
    ];

    /// The record's `cause` name.
    pub fn name(self) -> &'static str {
        match self {
            GapCause::AppNotRunning => "app-not-running",
            GapCause::CaptureOff => "capture-off",
            GapCause::HookLost => "hook-lost",
            GapCause::Unknown => "unknown",
        }
    }

    /// The cause of this name.
    pub fn from_name(name: &str) -> Option<GapCause> {
        GapCause::ALL.into_iter().find(|c| c.name() == name)
    }
}

/// Turns a client's ids show the app did not capture (contract section
/// 11; design 6, "Gaps are recorded"): between the session's turn `after`,
/// if it met one, and the turn `before`, whose ids showed the gap.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gap {
    /// The likely cause.
    pub cause: GapCause,
    /// The turn key of the session's last turn the capturer met before the
    /// gap; none when the gap comes before every turn it met.
    pub after: Option<String>,
    /// The turn key of the turn whose ids showed the gap.
    pub before: String,
}

/// A closed turn, or a late delivery of one, with everything its batch is
/// built from (contract section 5.1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClosedTurn {
    /// The client.
    pub client: Client,
    /// The project's scope key.
    pub scope: String,
    /// The session's key: 32 lowercase hex, random, one per client session.
    pub session: String,
    /// The capturer's clock reading, as `YYYY-MM-DDTHH:MM:SS.mmmZ`: the
    /// `at` of every record of the batch whose kind takes the clock.
    pub at: String,
    /// The fact log's head before the batch.
    pub head: Head,
    /// The turn's prompt, if one arrived.
    pub prompt: Option<PromptRef>,
    /// The versions of the reply the batch writes, in arrival order:
    /// siblings, each naming the prompt.
    pub versions: Vec<Reply>,
    /// The display copies that differ from every version, each kept as its
    /// own capture.
    pub copies: Vec<Reply>,
    /// Witness events, each (subject, copy): a version matched by a display
    /// copy names itself; a version equal to an earlier one names that.
    pub witnesses: Vec<(Ref, Ref)>,
    /// The version carried forward: the subject of each copy's
    /// `display-differs` check and of the next-prompt event.
    pub carried: Option<Ref>,
    /// The session's turn before, carried forward.
    pub previous: Option<RecordId>,
    /// The prompt that closed the turn, if a prompt did: its next-prompt
    /// event names the carried version, which must be the batch's own.
    pub closing: Option<PromptRef>,
    /// The session's record, when this batch holds the session's first
    /// hook capture.
    pub lineage: Option<Lineage>,
    /// The gap the turn's ids showed before it, when the batch closes the
    /// turn for the first time (contract section 11).
    pub gap: Option<Gap>,
}

/// The batch's records in batch order (contract section 5.2): first the
/// `not-captured` record of the gap the turn showed, if any (section 11);
/// the prompt if new; each version, the witness events whose subject it is and its
/// stored default place; the witness events of versions already written;
/// each differing display copy, its default place and the carried
/// version's `display-differs` check; the closing prompt if new and the
/// carried version's next-prompt event; and last, the session's record when
/// the batch holds its first hook capture (section 10). With no version,
/// copy or witness, only the prompt if new. `record` when the profile refuses one, a ref
/// names a version not yet in the batch, a copy has no carried version, or
/// a closing prompt's carried version is not the batch's own.
pub fn build_batch(t: &ClosedTurn, shipped: &Shipped) -> Result<Vec<Record>, CaptureError> {
    let mut out = Vec::new();
    if let Some(gap) = &t.gap {
        push(&mut out, gap_record(t, gap))?;
    }
    let prompt = match &t.prompt {
        Some(p) => Some(prompt_id(t, p, &mut out)?),
        None => None,
    };
    let mut ids: Vec<RecordId> = Vec::new();
    for (i, version) in t.versions.iter().enumerate() {
        ids.push(push(&mut out, turn_record(t, version, prompt.as_ref()))?);
        for (subject, copy) in &t.witnesses {
            if *subject == Ref::In(i) {
                push(&mut out, witness(t, &ids, subject, copy)?)?;
            }
        }
        push(&mut out, place_claim(t, version, &ids[i], shipped))?;
    }
    for (subject, copy) in &t.witnesses {
        if matches!(subject, Ref::Held(_)) {
            push(&mut out, witness(t, &ids, subject, copy)?)?;
        }
    }
    for copy in &t.copies {
        let carried = resolve(&ids, t.carried.as_ref().ok_or(CaptureError::Record)?)?;
        let id = push(&mut out, turn_record(t, copy, prompt.as_ref()))?;
        push(&mut out, place_claim(t, copy, &id, shipped))?;
        push(
            &mut out,
            derived(
                t,
                Kind::Check,
                &carried,
                Data::map([
                    ("check", Data::text("display-differs")),
                    ("record", Data::List(vec![Data::text(id.as_str())])),
                ]),
            ),
        )?;
    }
    if let Some(closing) = &t.closing {
        let Some(carried @ Ref::In(_)) = &t.carried else {
            return Err(CaptureError::Record);
        };
        let carried = resolve(&ids, carried)?;
        let id = prompt_id(t, closing, &mut out)?;
        push(
            &mut out,
            clock_record(
                t,
                Kind::NextPrompt,
                record_subject(&carried),
                Content::Inline(Data::map([("prompt", Data::text(id.as_str()))])),
                Data::Map(Default::default()),
            ),
        )?;
    }
    if let Some(lineage) = &t.lineage {
        push(&mut out, session_record(t, lineage))?;
    }
    Ok(out)
}

/// A gap's `not-captured` record (contract section 11): subject the
/// session's own key, by the service at the capture clock, `{client,
/// cause, after, before}`.
fn gap_record(t: &ClosedTurn, gap: &Gap) -> Record {
    let inline = Data::map([
        ("client", Data::text(t.client.name())),
        ("cause", Data::text(gap.cause.name())),
        (
            "after",
            Data::List(gap.after.iter().map(Data::text).collect()),
        ),
        ("before", Data::text(&gap.before)),
    ]);
    clock_record(
        t,
        Kind::NotCaptured,
        Subject {
            kind: SubjectType::Session,
            key: t.session.clone(),
        },
        Content::Inline(inline),
        Data::Map(Default::default()),
    )
}

/// The session's record (contract sections 10 and 11): subject the
/// session's own key, by the service at the capture clock, `{client, how,
/// parent, why-not, gaps}`.
fn session_record(t: &ClosedTurn, lineage: &Lineage) -> Record {
    let how = lineage.how.map_or("not-given", How::name);
    let inline = Data::map([
        ("client", Data::text(t.client.name())),
        ("how", Data::text(how)),
        (
            "parent",
            Data::List(lineage.parent.iter().map(Data::text).collect()),
        ),
        (
            "why-not",
            Data::List(
                lineage
                    .why_not
                    .iter()
                    .map(|w| Data::text(w.name()))
                    .collect(),
            ),
        ),
        (
            "gaps",
            Data::text(if lineage.gaps { "visible" } else { "hidden" }),
        ),
    ]);
    clock_record(
        t,
        Kind::Session,
        Subject {
            kind: SubjectType::Session,
            key: t.session.clone(),
        },
        Content::Inline(inline),
        Data::Map(Default::default()),
    )
}

/// The record a ref names: a held one's id, or the id of a version already
/// pushed.
fn resolve(ids: &[RecordId], r: &Ref) -> Result<RecordId, CaptureError> {
    match r {
        Ref::Held(id) => Ok(id.clone()),
        Ref::In(i) => ids.get(*i).cloned().ok_or(CaptureError::Record),
    }
}

/// A witness event: `subject` witnessed by `copy` (state contract,
/// reading 7).
fn witness(
    t: &ClosedTurn,
    ids: &[RecordId],
    subject: &Ref,
    copy: &Ref,
) -> Result<Record, CaptureError> {
    let subject = resolve(ids, subject)?;
    let copy = resolve(ids, copy)?;
    Ok(derived(
        t,
        Kind::Witness,
        &subject,
        Data::map([("copy", Data::text(copy.as_str()))]),
    ))
}

/// Seal a record, push it, and give its id.
fn push(out: &mut Vec<Record>, record: Record) -> Result<RecordId, CaptureError> {
    let (id, _) = seal(&record).map_err(|_| CaptureError::Record)?;
    out.push(record);
    Ok(id)
}

/// A prompt's id: the held record's, or the new record's, pushed.
fn prompt_id(
    t: &ClosedTurn,
    p: &PromptRef,
    out: &mut Vec<Record>,
) -> Result<RecordId, CaptureError> {
    match p {
        PromptRef::Held(id) => Ok(id.clone()),
        PromptRef::New(new) => {
            let c = &new.captured;
            let data = Data::map([
                ("client", Data::text(t.client.name())),
                ("scope", Data::text(&t.scope)),
                ("session", Data::text(&t.session)),
                ("turn", Data::text(&c.turn)),
                ("origin", Data::text(new.origin.name())),
                ("labels", labels(&c.labels)),
                ("screen", c.screen.data()),
                ("flags", flags(c)),
            ]);
            push(
                out,
                clock_record(
                    t,
                    Kind::Prompt,
                    self_subject(c),
                    Content::Blob {
                        hash: c.hash.clone(),
                    },
                    data,
                ),
            )
        }
    }
}

fn turn_record(t: &ClosedTurn, reply: &Reply, prompt: Option<&RecordId>) -> Record {
    let c = &reply.captured;
    let ids = |id: Option<&RecordId>| {
        Data::List(id.map(|i| Data::text(i.as_str())).into_iter().collect())
    };
    let data = Data::map([
        ("client", Data::text(t.client.name())),
        ("scope", Data::text(&t.scope)),
        ("session", Data::text(&t.session)),
        ("turn", Data::text(&c.turn)),
        ("path", Data::text(reply.path.name())),
        ("prompt", ids(prompt)),
        ("previous", ids(t.previous.as_ref())),
        ("labels", labels(&c.labels)),
        ("screen", c.screen.data()),
        ("flags", flags(c)),
    ]);
    let mut record = clock_record(
        t,
        Kind::Turn,
        self_subject(c),
        Content::Blob {
            hash: c.hash.clone(),
        },
        data,
    );
    if let Some(id) = &reply.person {
        record.actor = Actor::Human { id: id.clone() };
    }
    record
}

/// An event about the reply found while its batch is built, read at the
/// head before the batch (profile contract, section 11; state contract,
/// reading 40): its `at` derived from that item's `received_at`, and no
/// rule run.
pub(crate) fn derived(t: &ClosedTurn, kind: Kind, turn: &RecordId, inline: Data) -> Record {
    let empty = || Data::List(Vec::new());
    Record {
        kind,
        subject: record_subject(turn),
        actor: Actor::Service,
        at: deterministic_at(t.head.received_at, &[]),
        prev: Vec::new(),
        content: Content::Inline(inline),
        data: Data::map([
            ("read", Data::decimal(t.head.seq.0)),
            (
                "period",
                Data::text(period_of(t.head.received_at).0.to_string()),
            ),
            ("rules", empty()),
            ("engine", empty()),
            ("conclusions", empty()),
            ("model", empty()),
        ]),
    }
}

/// The stored default of a reply's parts under the place set's type list,
/// with nothing open (decide contract, section 2.4).
fn place_claim(t: &ClosedTurn, reply: &Reply, turn: &RecordId, shipped: &Shipped) -> Record {
    let parts: Vec<Part> = reply
        .parts
        .iter()
        .map(|&kind| Part {
            kind,
            media_type: None,
        })
        .collect();
    let place = shipped.stored_default(&parts, &Open::none());
    let inline = Data::map([
        (
            "address",
            Data::List(vec![Data::text(place.place.to_string())]),
        ),
        (
            "also",
            Data::set(place.also.iter().map(|p| Data::text(p.to_string()))),
        ),
    ]);
    clock_record(
        t,
        Kind::PlaceClaim,
        record_subject(turn),
        Content::Inline(inline),
        Data::Map(Default::default()),
    )
}

fn clock_record(
    t: &ClosedTurn,
    kind: Kind,
    subject: Subject,
    content: Content,
    data: Data,
) -> Record {
    Record {
        kind,
        subject,
        actor: Actor::Service,
        at: t.at.clone(),
        prev: Vec::new(),
        content,
        data,
    }
}

fn self_subject(c: &Captured) -> Subject {
    Subject {
        kind: SubjectType::SelfKey,
        key: c.key.clone(),
    }
}

fn record_subject(id: &RecordId) -> Subject {
    Subject {
        kind: SubjectType::Record,
        key: id.as_str().to_string(),
    }
}

/// A captured record's `flags`: `late`, or none.
fn flags(c: &Captured) -> Data {
    Data::set(c.late.then(|| Data::text("late")))
}

fn labels(l: &BTreeSet<Label>) -> Data {
    Data::set(l.iter().map(|x| Data::text(x.name())))
}
