//! The idempotency key of a capture (contract section 9): an HMAC-SHA256
//! under the vault's id key over length-prefixed fields. The key is kept
//! inside the record's sealed blob, never in the log; `pneuma-vault` owns
//! the lookup.

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use crate::error::ProfileError;

/// The label that opens the message.
pub const IDEM_LABEL: &str = "pneuma-idem/1";

/// The shortest id key, in bytes.
pub const MIN_ID_KEY: usize = 32;

/// The length of a keyed witness hash, in bytes.
pub const WITNESS_HASH_LEN: usize = 32;

/// How a turn was delivered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery<'a> {
    /// The client's own event or message id, when the hook gives one.
    Event(&'a [u8]),
    /// Otherwise, the 32-byte keyed witness hash of the delivered bytes.
    Witness(&'a [u8]),
}

/// What a capture's key is made of. Every id is the client's, as bytes;
/// `client` and `path` are the names the profile writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdemParts<'a> {
    /// A turn delivered by one path.
    Turn {
        /// The client's name, such as `claude-code`.
        client: &'a str,
        /// The client's session id.
        session: &'a [u8],
        /// The client's turn id.
        turn: &'a [u8],
        /// The capture path, such as `hook-stop`.
        path: &'a str,
        /// How the turn was delivered.
        delivery: Delivery<'a>,
    },
    /// A prompt.
    Prompt {
        /// The client's name.
        client: &'a str,
        /// The client's session id.
        session: &'a [u8],
        /// The client's prompt id.
        prompt: &'a [u8],
    },
}

/// The message the key is taken over: the label, a zero byte, then each
/// field as its length in four bytes, big-endian, and its bytes. A turn's
/// fields are `turn`, the client, the session, the turn, the path, the
/// delivery tag (`event` or `witness`) and the delivery value; a prompt's
/// are `prompt`, the client, the session and the prompt.
pub fn idem_message(parts: &IdemParts<'_>) -> Result<Vec<u8>, ProfileError> {
    let fields: Vec<&[u8]> = match *parts {
        IdemParts::Turn {
            client,
            session,
            turn,
            path,
            delivery,
        } => {
            let (tag, value): (&[u8], &[u8]) = match delivery {
                Delivery::Event(id) => (b"event", id),
                Delivery::Witness(hash) if hash.len() == WITNESS_HASH_LEN => (b"witness", hash),
                Delivery::Witness(_) => return Err(ProfileError::BadWitnessHash),
            };
            vec![
                b"turn",
                client.as_bytes(),
                session,
                turn,
                path.as_bytes(),
                tag,
                value,
            ]
        }
        IdemParts::Prompt {
            client,
            session,
            prompt,
        } => vec![b"prompt", client.as_bytes(), session, prompt],
    };
    let mut out = IDEM_LABEL.as_bytes().to_vec();
    out.push(0);
    for field in fields {
        let len = u32::try_from(field.len()).map_err(|_| ProfileError::FieldTooLong)?;
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(field);
    }
    Ok(out)
}

/// The key, 64 lowercase hex: HMAC-SHA256 under the id key of
/// [`idem_message`]. An id key shorter than 32 bytes is refused.
pub fn idem_key(id_key: &[u8], parts: &IdemParts<'_>) -> Result<String, ProfileError> {
    let message = idem_message(parts)?;
    if id_key.len() < MIN_ID_KEY {
        return Err(ProfileError::ShortKey);
    }
    // HMAC takes a key of any length, so this never refuses one.
    let mut mac = Hmac::<Sha256>::new_from_slice(id_key).map_err(|_| ProfileError::ShortKey)?;
    mac.update(&message);
    Ok(mac
        .finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
