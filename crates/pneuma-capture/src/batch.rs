//! One closed turn as its write batch (contract section 5): a pure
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
use crate::event::{Client, Label, Origin};
use crate::streams::ScreenCounts;

/// The capture path a reply arrived by: the profile's `path`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CapturePath {
    /// The client's stop hook.
    HookStop,
    /// The client's display hook.
    DisplayHook,
}

impl CapturePath {
    /// The profile's name.
    pub fn name(self) -> &'static str {
        match self {
            CapturePath::HookStop => "hook-stop",
            CapturePath::DisplayHook => "display-hook",
        }
    }

    /// The path of this name.
    pub fn from_name(name: &str) -> Option<CapturePath> {
        [CapturePath::HookStop, CapturePath::DisplayHook]
            .into_iter()
            .find(|p| p.name() == name)
    }
}

/// What every blob record of a batch carries: its own key, its blob's
/// content hash, the turn key, its provenance labels and its screen counts.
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

/// A captured reply: a stopped reply, or a display copy kept as its own
/// capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// The record's fields.
    pub captured: Captured,
    /// The path it arrived by.
    pub path: CapturePath,
    /// Its declared parts, in body order, which its default place reads.
    pub parts: Vec<PartKind>,
}

/// What the display hook's copy of the reply gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Display {
    /// No copy arrived.
    None,
    /// A copy equal to the reply after the witness normalisation: a
    /// witness event naming the reply as its own copy.
    Witness,
    /// A copy that differs, kept as its own capture.
    Differs(Reply),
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

/// A turn closed by the next prompt or the session's end, with everything
/// its batch is built from.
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
    /// The reply, if one arrived.
    pub reply: Option<Reply>,
    /// The display hook's copy.
    pub display: Display,
    /// The session's turn before, carried forward.
    pub previous: Option<RecordId>,
    /// The prompt that closed the turn, if a prompt did.
    pub closing: Option<PromptRef>,
}

/// The batch's records in batch order (contract section 5.2): the prompt if
/// new; the reply, its witness if the display copy matched, its stored
/// default place; a differing display copy, its default place and the
/// reply's `display-differs` check; the closing prompt if new and the reply's next-prompt event. With no reply,
/// only the prompt if new, and no closing prompt. `record` when the profile
/// refuses one.
pub fn build_batch(t: &ClosedTurn, shipped: &Shipped) -> Result<Vec<Record>, CaptureError> {
    let mut out = Vec::new();
    let prompt = match &t.prompt {
        Some(p) => Some(prompt_id(t, p, &mut out)?),
        None => None,
    };
    let Some(reply) = &t.reply else {
        return Ok(out);
    };
    let turn = push(&mut out, turn_record(t, reply, prompt.as_ref()))?;
    if t.display == Display::Witness {
        push(&mut out, witness(t, &turn))?;
    }
    push(&mut out, place_claim(t, reply, &turn, shipped))?;
    if let Display::Differs(copy) = &t.display {
        let id = push(&mut out, turn_record(t, copy, prompt.as_ref()))?;
        push(&mut out, place_claim(t, copy, &id, shipped))?;
        push(
            &mut out,
            derived(
                t,
                Kind::Check,
                &turn,
                Data::map([
                    ("check", Data::text("display-differs")),
                    ("record", Data::List(vec![Data::text(id.as_str())])),
                ]),
            ),
        )?;
    }
    if let Some(closing) = &t.closing {
        let id = prompt_id(t, closing, &mut out)?;
        push(
            &mut out,
            clock_record(
                t,
                Kind::NextPrompt,
                record_subject(&turn),
                Content::Inline(Data::map([("prompt", Data::text(id.as_str()))])),
                Data::Map(Default::default()),
            ),
        )?;
    }
    Ok(out)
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
                ("flags", Data::List(Vec::new())),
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
        ("flags", Data::List(Vec::new())),
    ]);
    clock_record(
        t,
        Kind::Turn,
        self_subject(c),
        Content::Blob {
            hash: c.hash.clone(),
        },
        data,
    )
}

/// The display witness: the reply as its own copy (state contract,
/// reading 7).
fn witness(t: &ClosedTurn, turn: &RecordId) -> Record {
    derived(
        t,
        Kind::Witness,
        turn,
        Data::map([("copy", Data::text(turn.as_str()))]),
    )
}

/// An event about the reply found while its batch is built, read at the
/// head before the batch (profile contract, section 11; state contract,
/// reading 40): its `at` derived from that item's `received_at`, and no
/// rule run.
fn derived(t: &ClosedTurn, kind: Kind, turn: &RecordId, inline: Data) -> Record {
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

fn labels(l: &BTreeSet<Label>) -> Data {
    Data::set(l.iter().map(|x| Data::text(x.name())))
}
