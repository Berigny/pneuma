//! The `pneuma/0` profile of design sections 3, 5, 6, 9 and 12: how every
//! record is written as one CER evidence/0 object. The contract is
//! `docs/contracts/profile.md`; the Python reference `tools/ref/profile.py`
//! is the first implementation and this crate the second, and where they
//! disagree the contract decides.
//!
//! - [`Kind::ALL`] lists the 25 kinds. Each kind's subjects, actors,
//!   content form, `at` and `prev`, and its field tables, are read from
//!   `schemas/pneuma/<kind>@1.json`, compiled in, whose bytes
//!   [`Kind::schema_hash`] hashes (sections 2 and 3).
//! - A [`Record`] holds a kind, a [`Subject`], an [`Actor`], `at`, `prev`,
//!   its [`Content`] and its profile data as [`Data`]: strings, lists and
//!   objects only, so a count is a decimal string by type.
//! - [`to_object`] writes a record as its object, and [`seal`] gives its
//!   id and canonical bytes once CER's check and the profile check accept
//!   it (sections 1 and 4).
//! - [`check_profile`] gives an object's record, or every [`Problem`] it
//!   has under the 25 rules of [`ProfileRule::ALL`];
//!   [`check_profile_without`] leaves one rule out (section 5).
//! - [`deterministic_at`] is the `at` of an event, with no salt; a
//!   capture's salt is never derived, and lives in its blob, outside this
//!   crate (section 6). [`period_of`] and [`day_of`] divide a time's
//!   seconds (section 7).
//! - [`idem_key`] is a capture's idempotency key, under the vault's id key
//!   (section 9).
//! - [`RunStamp`] is the profile data of every event a run writes
//!   (section 3.4).
//! - [`FactLog`] is the log as a pure crate reads it, as of a seq;
//!   [`MemFactLog`] holds one in memory (section 11).

// A pure crate (foundation 1.2): integers only, and none of the file
// system, network, process, thread, clock, environment, standard-stream or
// hash-ordered items that this crate's clippy.toml lists; nothing written to
// standard error.
#![deny(
    clippy::float_arithmetic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    clippy::print_stderr
)]

mod check;
mod clock;
mod data;
mod error;
mod forms;
mod idem;
mod kind;
mod log;
mod names;
mod record;
mod schema;
mod stamp;

pub use check::{check_profile, check_profile_without, Problem, ProfileRule};
pub use clock::{day_of, deterministic_at, period_of, Period, Seq, DAY_SECS, PERIOD_SECS};
pub use data::Data;
pub use error::ProfileError;
pub use forms::{parse_decimal, MAX_DECIMAL};
pub use idem::{
    idem_key, idem_message, Delivery, IdemParts, IDEM_LABEL, MIN_ID_KEY, WITNESS_HASH_LEN,
};
pub use kind::{ActorKind, AtForm, ContentForm, Kind, PrevForm, SubjectType};
pub use log::{FactLog, LogItem, MemFactLog, ReadItem};
pub use pneuma_evidence::time::Timestamp;
pub use record::{seal, to_object, Actor, Content, Record, RecordId, Subject};
pub use stamp::{Conclusion, RuleSetRef, RunStamp};

/// The profile id: the key of every record's profile data in `ext`.
pub const PROFILE: &str = "pneuma/0";

/// `subject.system` of every record.
pub const SYSTEM: &str = "pneuma";

/// The service actor's id, for captures and runs.
pub const SERVICE: &str = "service:pneuma-ingester";

/// The rule engine's id.
pub const ENGINE: &str = "pneuma-reason/0";

/// CER's object version.
pub const VERSION: &str = "evidence/0";

/// A blob kind's media type.
pub const BLOB_MEDIA: &str = "application/octet-stream";

/// A data kind's media type, and the rule-set kind's.
pub const JSON_MEDIA: &str = "application/json";

/// The file format ids, written inside files and never profile ids
/// (contract section 10).
pub const FORMATS: [&str; 5] = [
    "pneuma-blob/0",
    "pneuma-keys/0",
    "pneuma-anchor/0",
    "pneuma-snapshot/0",
    "pneuma-scenario/0",
];

/// The labels that open a keyed hash's message: the idempotency key's, and
/// term ids' (F4.5).
pub const LABELS: [&str; 2] = [IDEM_LABEL, "pneuma-term/1"];
