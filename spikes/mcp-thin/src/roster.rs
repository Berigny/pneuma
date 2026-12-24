//! Who may write a memory shared through git, and who wrote each entry
//! (E24-T09, `docs/spikes/mcp-thin.md`, "One shared memory").
//!
//! - **A device** has a signing key and a sealing key, made on it and never
//!   sent. Its name is a hash of the two public keys, so no other device can
//!   take it. A person reads the name as a code of twelve characters.
//! - **The person** has one random id, `human:<32 hex>`, drawn on the first
//!   device. **Each client on each device** has an id of its own,
//!   `agent:<32 hex>`. Both are the forms the record format gives an actor.
//!   The setup makes them; no model is asked for one.
//! - **The roster** says which devices are in. The first device alone writes
//!   it, signed, and hands each device the memory's key sealed to that
//!   device. A removal names the entries that stay and draws a new key.

use std::collections::BTreeMap;

use ed25519_dalek::{Signature, Signer as _, SigningKey, VerifyingKey};
use pneuma_capture::Client;
use pneuma_evidence::canon::sha256_hex;
use pneuma_vault::aead::{self, NONCE_LEN};
use pneuma_vault::{open_recovery, seal_recovery, Entropy, Key, OsEntropy, RecoverySecret};
use serde_json::{json, Value};

use crate::spool::Entry;

/// The shared format's name, bound into every seal, signature and name.
pub const FORMAT: &str = "pneuma-share/1";

/// The alphabet of a code: digits and letters with none easily misread.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// 32 hex digits of a text's hash.
fn id_of(named: &str) -> String {
    let hash = sha256_hex(named.as_bytes());
    let digits = hash.strip_prefix("sha256:").unwrap_or(&hash);
    digits.chars().take(32).collect()
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if !is_hex(s, s.len()) || !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn bytes32(v: &Value) -> Option<[u8; 32]> {
    unhex(v.as_str()?)?.try_into().ok()
}

fn drawn<const N: usize>() -> Result<[u8; N], String> {
    let mut out = [0; N];
    OsEntropy.fill(&mut out).map_err(|e| e.code().to_string())?;
    Ok(out)
}

/// The code a person reads and types for a device: the first 60 bits of its
/// name, as three groups of four.
pub fn code_of(device: &str) -> String {
    let bits = device
        .get(..15)
        .and_then(|h| u64::from_str_radix(h, 16).ok())
        .unwrap_or_default();
    let mut out = String::new();
    for i in 0..12 {
        if i > 0 && i % 4 == 0 {
            out.push('-');
        }
        out.push(char::from(LETTERS[(bits >> (55 - 5 * i)) as usize & 31]));
    }
    out
}

/// Whether a typed code is a device's, whatever its case, spaces and
/// hyphens, with O read as 0 and I and L as 1.
pub fn is_code_of(typed: &str, device: &str) -> bool {
    let plain = |s: &str| -> String {
        s.chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                c => c,
            })
            .collect()
    };
    plain(typed) == plain(&code_of(device))
}

/// The id of a client on a device.
pub fn agent_of(device: &str, client: Client) -> String {
    let named = format!("{FORMAT}\nagent\n{device}\n{}", client.name());
    format!("agent:{}", id_of(&named))
}

/// Who an entry says wrote it: a prompt is the person's, passed on by the
/// client's hook, and anything else is the client's, for the person.
pub fn written_by(entry: &Entry, device: &str, client: Client, person: &str) -> Value {
    let agent = agent_of(device, client);
    match entry {
        Entry::Prompt { .. } => json!({"author": person, "recorded_by": agent}),
        _ => json!({"author": agent, "on_behalf_of": person}),
    }
}

pub(crate) fn seal(key: &Key, bound: &str, plain: &[u8]) -> Result<Vec<u8>, String> {
    let nonce: [u8; NONCE_LEN] = drawn()?;
    let aad = format!("{FORMAT}\n{bound}");
    let sealed =
        aead::seal(key, &nonce, aad.as_bytes(), plain).map_err(|e| e.code().to_string())?;
    Ok([nonce.as_slice(), &sealed].concat())
}

pub(crate) fn open(key: &Key, bound: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let (nonce, sealed) = bytes.split_at_checked(NONCE_LEN)?;
    let aad = format!("{FORMAT}\n{bound}");
    aead::open(key, nonce.try_into().ok()?, aad.as_bytes(), sealed)
        .ok()
        .map(|p| p.to_vec())
}

/// A device's public keys, which give its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    sign: [u8; 32],
    sealed_to: [u8; 32],
}

impl Device {
    /// Its name: 32 hex digits of a hash of its keys.
    pub fn name(&self) -> String {
        let named = format!(
            "{FORMAT}\ndevice\n{}\n{}",
            hex(&self.sign),
            hex(&self.sealed_to)
        );
        id_of(&named)
    }

    fn to_json(&self) -> Value {
        json!({"sign": hex(&self.sign), "seal": hex(&self.sealed_to)})
    }

    fn from_json(v: &Value) -> Option<Device> {
        Some(Device {
            sign: bytes32(&v["sign"])?,
            sealed_to: bytes32(&v["seal"])?,
        })
    }

    /// The device a request to join names, when its keys give `name`.
    pub fn from_request(bytes: &[u8], name: &str) -> Option<Device> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        Device::from_json(&v).filter(|d| d.name() == name)
    }

    /// The body that this device signed under `bound`.
    pub fn signed(&self, bound: &str, bytes: &[u8]) -> Option<Value> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        let body = v["body"].as_str()?;
        let sig: [u8; 64] = unhex(v["sig"].as_str()?)?.try_into().ok()?;
        VerifyingKey::from_bytes(&self.sign)
            .ok()?
            .verify_strict(&message(bound, body), &Signature::from_bytes(&sig))
            .ok()?;
        serde_json::from_str(body).ok()
    }
}

fn message(bound: &str, body: &str) -> Vec<u8> {
    format!("{FORMAT}\n{bound}\n{body}").into_bytes()
}

/// This device: its secret keys.
pub struct Me {
    seed: [u8; 32],
    secret: [u8; 32],
    /// Its public keys.
    pub device: Device,
    /// Its name.
    pub name: String,
}

impl Me {
    /// A new device, its keys drawn here.
    pub fn draw() -> Result<Me, String> {
        Me::of(drawn()?, drawn()?)
    }

    fn of(seed: [u8; 32], secret: [u8; 32]) -> Result<Me, String> {
        let sealed_to = RecoverySecret::new(&secret)
            .map_err(|e| e.code().to_string())?
            .public();
        let sign = SigningKey::from_bytes(&seed).verifying_key().to_bytes();
        let device = Device { sign, sealed_to };
        let name = device.name();
        Ok(Me {
            seed,
            secret,
            device,
            name,
        })
    }

    /// The bytes this device keeps of itself.
    pub fn to_bytes(&self) -> Vec<u8> {
        json!({"sign": hex(&self.seed), "seal": hex(&self.secret)})
            .to_string()
            .into_bytes()
    }

    /// The device whose secret keys these bytes are.
    pub fn from_bytes(bytes: &[u8]) -> Option<Me> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        Me::of(bytes32(&v["sign"])?, bytes32(&v["seal"])?).ok()
    }

    /// The request to join: this device's public keys.
    pub fn request(&self) -> Vec<u8> {
        self.device.to_json().to_string().into_bytes()
    }

    /// A body signed by this device under `bound`.
    pub fn sign(&self, bound: &str, body: &Value) -> Vec<u8> {
        let body = body.to_string();
        let sig = SigningKey::from_bytes(&self.seed).sign(&message(bound, &body));
        json!({"body": body, "sig": hex(&sig.to_bytes())})
            .to_string()
            .into_bytes()
    }
}

/// A removed device, and the entries of it that stay, each name with the
/// hash of its sealed bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Removed {
    /// Its public keys.
    pub device: Device,
    /// What it had sent when it was removed.
    pub kept: BTreeMap<String, String>,
}

/// The roster as a device that is in reads it.
#[derive(Clone)]
pub struct Roster {
    /// Its number: each change is the next.
    pub n: u64,
    /// The devices that are in, the first device first.
    pub members: Vec<Device>,
    /// The devices that were removed.
    pub removed: Vec<Removed>,
    /// The person's id.
    pub person: String,
    /// The memory's keys, the current one last.
    keys: Vec<Key>,
}

/// What a roster file says to one device.
pub enum Reading {
    /// It is in.
    In(Box<Roster>),
    /// It is not in the list of number `n`.
    Out(u64),
}

impl Roster {
    /// A new memory's roster: its first device alone.
    pub fn first(me: &Me) -> Result<Roster, String> {
        Ok(Roster {
            n: 0,
            members: vec![me.device.clone()],
            removed: Vec::new(),
            person: format!("human:{}", hex(&drawn::<16>()?)),
            keys: vec![Key::draw(&mut OsEntropy).map_err(|e| e.code().to_string())?],
        })
    }

    /// The next roster, with one more device.
    pub fn with(&self, device: Device) -> Roster {
        let mut next = self.clone();
        next.n += 1;
        next.members.push(device);
        next
    }

    /// The next roster, with one device fewer and a new key, which that
    /// device is not given.
    pub fn without(&self, gone: Removed) -> Result<Roster, String> {
        let mut next = self.clone();
        next.n += 1;
        next.members.retain(|d| *d != gone.device);
        next.removed.push(gone);
        next.keys
            .push(Key::draw(&mut OsEntropy).map_err(|e| e.code().to_string())?);
        Ok(next)
    }

    fn bound(n: u64) -> String {
        format!("roster/{n:010}")
    }

    /// The roster's file, signed by the first device.
    pub fn to_bytes(&self, first: &Me) -> Result<Vec<u8>, String> {
        let key = self.keys.last().ok_or("no key")?;
        let current = self.keys.len() as u64 - 1;
        let mut members = Vec::new();
        for d in &self.members {
            let given = seal_recovery(current, key, &d.sealed_to, &mut OsEntropy)
                .map_err(|e| e.code().to_string())?;
            let mut m = d.to_json();
            m["key"] = json!(hex(&given));
            members.push(m);
        }
        let removed: Vec<Value> = self
            .removed
            .iter()
            .map(|r| {
                let mut v = r.device.to_json();
                v["kept"] = json!(r.kept);
                v
            })
            .collect();
        let keys: Vec<String> = self.keys.iter().map(|k| hex(k.as_bytes())).collect();
        let inner = json!({"person": self.person, "keys": keys, "removed": removed});
        let bound = Roster::bound(self.n);
        let sealed = seal(key, &bound, inner.to_string().as_bytes())?;
        let body = json!({"n": self.n.to_string(), "members": members, "sealed": hex(&sealed)});
        Ok(first.sign(&bound, &body))
    }

    /// The first device that a roster file of number `n` names and whose
    /// signature it carries.
    pub fn first_of(bytes: &[u8], n: u64) -> Option<Device> {
        let v: Value = serde_json::from_slice(bytes).ok()?;
        let body: Value = serde_json::from_str(v["body"].as_str()?).ok()?;
        let first = Device::from_json(&body["members"][0])?;
        first.signed(&Roster::bound(n), bytes).map(|_| first)
    }

    /// What a roster file of number `n` says to `me`: none when `first` did
    /// not sign it or it does not read.
    pub fn read(bytes: &[u8], n: u64, first: &str, me: &Me) -> Option<Reading> {
        let signer = Roster::first_of(bytes, n).filter(|d| d.name() == first)?;
        let bound = Roster::bound(n);
        let body = signer.signed(&bound, bytes)?;
        if body["n"].as_str() != Some(n.to_string().as_str()) {
            return None;
        }
        let listed = body["members"].as_array()?;
        let members = listed
            .iter()
            .map(Device::from_json)
            .collect::<Option<Vec<Device>>>()?;
        let Some(at) = members.iter().position(|d| *d == me.device) else {
            return Some(Reading::Out(n));
        };
        let secret = RecoverySecret::new(&me.secret).ok()?;
        let given = unhex(listed[at]["key"].as_str()?)?;
        let (current, key) = open_recovery(&given, &secret).ok()?;
        let inner = open(&key, &bound, &unhex(body["sealed"].as_str()?)?)?;
        let inner: Value = serde_json::from_slice(&inner).ok()?;
        let keys = inner["keys"]
            .as_array()?
            .iter()
            .map(|k| Key::new(&bytes32(k)?).ok())
            .collect::<Option<Vec<Key>>>()?;
        if keys.len() as u64 != current + 1 {
            return None;
        }
        let removed = inner["removed"]
            .as_array()?
            .iter()
            .map(|r| {
                Some(Removed {
                    device: Device::from_json(r)?,
                    kept: serde_json::from_value(r["kept"].clone()).ok()?,
                })
            })
            .collect::<Option<Vec<Removed>>>()?;
        Some(Reading::In(Box::new(Roster {
            n,
            members,
            removed,
            person: inner["person"].as_str()?.to_string(),
            keys,
        })))
    }

    /// One entry, signed by its device under its name and then sealed.
    pub fn seal_entry(
        &self,
        me: &Me,
        client: Client,
        name: &str,
        entry: &Entry,
    ) -> Result<Vec<u8>, String> {
        let bound = format!("entry/{}/{name}", me.name);
        let body = json!({
            "client": client.name(),
            "by": written_by(entry, &me.name, client, &self.person),
            "entry": entry.to_json(),
        });
        let key = self.keys.last().ok_or("no key")?;
        seal(key, &bound, &me.sign(&bound, &body))
    }

    /// The client and entry of a sealed file of `device`: none unless that
    /// device is in, or was when it sent this, and signed exactly this under
    /// this name, and the entry names the authors it must.
    pub fn open_entry(&self, device: &str, name: &str, bytes: &[u8]) -> Option<(Client, Entry)> {
        let signer = match self.members.iter().find(|d| d.name() == device) {
            Some(d) => d,
            None => {
                let gone = self.removed.iter().find(|r| r.device.name() == device)?;
                if gone.kept.get(name) != Some(&sha256_hex(bytes)) {
                    return None;
                }
                &gone.device
            }
        };
        let bound = format!("entry/{device}/{name}");
        // A device that has not yet read a new roster seals with the key
        // before it.
        let plain = self
            .keys
            .iter()
            .rev()
            .find_map(|k| open(k, &bound, bytes))?;
        let body = signer.signed(&bound, &plain)?;
        let client = Client::from_name(body["client"].as_str()?)?;
        let entry = Entry::from_bytes(body["entry"].to_string().as_bytes()).ok()?;
        let by = written_by(&entry, device, client, &self.person);
        (body["by"] == by).then_some((client, entry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAME: &str = "01798016735729913000-0000088162";

    fn prompt() -> Entry {
        Entry::Prompt {
            session: "s".into(),
            prompt_id: None,
            by_turn: false,
            text: "synthetic".into(),
        }
    }

    fn inside(r: Option<Reading>) -> Roster {
        match r {
            Some(Reading::In(r)) => *r,
            _ => panic!("not in"),
        }
    }

    #[test]
    fn a_seal_opens_only_with_its_key_under_its_own_name() {
        let key = Key::draw(&mut OsEntropy).expect("a key");
        let other = Key::draw(&mut OsEntropy).expect("a key");
        let sealed = seal(&key, "device/name", b"synthetic").expect("sealed");
        assert_eq!(
            open(&key, "device/name", &sealed),
            Some(b"synthetic".to_vec())
        );
        assert_eq!(open(&other, "device/name", &sealed), None);
        assert_eq!(open(&key, "device/other", &sealed), None);
        assert_eq!(open(&key, "device/name", &sealed[..10]), None);
        let mut changed = sealed;
        changed[NONCE_LEN] ^= 1;
        assert_eq!(open(&key, "device/name", &changed), None);
    }

    #[test]
    fn a_code_is_read_as_a_person_types_it() {
        let device = "0123456789abcdef0123456789abcdef";
        let code = code_of(device);
        assert_eq!(code, "04HM-ASW9-NF6Y");
        for typed in ["04hm-asw9-nf6y", "o4hmasw9nf6y", " 04HM ASW9 NF6Y "] {
            assert!(is_code_of(typed, device), "{typed}");
        }
        for typed in ["", "04HM", "04HM-ASW9-NF6Z"] {
            assert!(!is_code_of(typed, device), "{typed}");
        }
        assert!(!is_code_of(&code, "1123456789abcdef0123456789abcdef"));
    }

    #[test]
    fn a_request_names_only_the_device_whose_keys_it_holds() {
        let (a, b) = (Me::draw().expect("a"), Me::draw().expect("b"));
        assert_eq!(
            Device::from_request(&a.request(), &a.name),
            Some(a.device.clone())
        );
        assert_eq!(Device::from_request(&a.request(), &b.name), None);
        let again = Me::from_bytes(&a.to_bytes()).expect("kept");
        assert_eq!(again.name, a.name);
    }

    #[test]
    fn a_roster_is_read_only_from_its_first_device_and_under_its_number() {
        let (first, second, other) = (
            Me::draw().expect("first"),
            Me::draw().expect("second"),
            Me::draw().expect("other"),
        );
        let roster = Roster::first(&first).expect("a roster");
        let bytes = roster.to_bytes(&first).expect("signed");
        assert!(matches!(
            Roster::read(&bytes, 0, &first.name, &second),
            Some(Reading::Out(0))
        ));
        let next = roster.with(second.device.clone());
        let bytes = next.to_bytes(&first).expect("signed");
        let read = inside(Roster::read(&bytes, 1, &first.name, &second));
        assert_eq!((read.n, &read.person), (1, &roster.person));
        assert!(Roster::read(&bytes, 2, &first.name, &second).is_none());
        assert!(Roster::read(&bytes, 1, &other.name, &second).is_none());
        // A list that a device in it signs, naming the first as its own.
        let forged = next.with(other.device.clone());
        let bytes = forged.to_bytes(&second).expect("signed");
        assert!(Roster::read(&bytes, 2, &first.name, &second).is_none());
    }

    #[test]
    fn signed_entries_keep_the_turn_delivery_key() {
        let writer = Me::draw().expect("writer");
        let roster = Roster::first(&writer).expect("a roster");
        let stop = Entry::Stop {
            session: "synthetic".into(),
            prompt_id: Some("t1".into()),
            by_turn: true,
            message: Some("synthetic answer".into()),
            transcript: Err("transcript-behind".into()),
        };
        let client = Client::CodexCli;
        let sealed = roster
            .seal_entry(&writer, client, NAME, &stop)
            .expect("sealed");
        assert_eq!(
            roster.open_entry(&writer.name, NAME, &sealed),
            Some((client, stop))
        );
    }

    #[test]
    fn an_entry_opens_only_as_its_own_device_signed_it() {
        let (first, second) = (Me::draw().expect("first"), Me::draw().expect("second"));
        let roster = Roster::first(&first)
            .expect("a roster")
            .with(second.device.clone());
        let client = Client::CodexCli;
        let sealed = roster
            .seal_entry(&second, client, NAME, &prompt())
            .expect("sealed");
        assert_eq!(
            roster.open_entry(&second.name, NAME, &sealed),
            Some((client, prompt()))
        );
        assert_eq!(roster.open_entry(&first.name, NAME, &sealed), None);
        let late = NAME.replace("8162", "8163");
        assert_eq!(roster.open_entry(&second.name, &late, &sealed), None);
        // A device that is in, and so holds the key, writing as another:
        // under that one's name, and in its own with that one's id.
        let bound = format!("entry/{}/{NAME}", first.name);
        let key = roster.keys.last().expect("a key");
        let body =
            |by: Value| json!({"client": "codex-cli", "by": by, "entry": prompt().to_json()});
        let by = written_by(&prompt(), &first.name, client, &roster.person);
        let forged = seal(key, &bound, &second.sign(&bound, &body(by.clone()))).expect("sealed");
        assert_eq!(roster.open_entry(&first.name, NAME, &forged), None);
        let bound = format!("entry/{}/{NAME}", second.name);
        let forged = seal(key, &bound, &second.sign(&bound, &body(by))).expect("sealed");
        assert_eq!(roster.open_entry(&second.name, NAME, &forged), None);
    }

    #[test]
    fn a_removed_device_keeps_what_it_sent_and_neither_reads_nor_writes_more() {
        let (first, second, third) = (
            Me::draw().expect("first"),
            Me::draw().expect("second"),
            Me::draw().expect("third"),
        );
        let old = Roster::first(&first)
            .expect("a roster")
            .with(second.device.clone())
            .with(third.device.clone());
        let client = Client::ClaudeCode;
        let sent = old
            .seal_entry(&second, client, NAME, &prompt())
            .expect("sealed");
        let kept = BTreeMap::from([(NAME.to_string(), sha256_hex(&sent))]);
        let gone = Removed {
            device: second.device.clone(),
            kept,
        };
        let new = old.without(gone).expect("removed");
        let bytes = new.to_bytes(&first).expect("signed");
        assert!(matches!(
            Roster::read(&bytes, 3, &first.name, &second),
            Some(Reading::Out(3))
        ));
        let read = inside(Roster::read(&bytes, 3, &first.name, &third));
        assert!(read.open_entry(&second.name, NAME, &sent).is_some());
        let later = old
            .seal_entry(&second, client, NAME, &prompt())
            .expect("sealed");
        assert_eq!(read.open_entry(&second.name, NAME, &later), None);
        // What the others write from now on, it cannot open; what one of
        // them sealed before it read the new list still opens.
        let next = read
            .seal_entry(&third, client, NAME, &prompt())
            .expect("sealed");
        assert_eq!(old.open_entry(&third.name, NAME, &next), None);
        let before = old
            .seal_entry(&third, client, NAME, &prompt())
            .expect("sealed");
        assert!(read.open_entry(&third.name, NAME, &before).is_some());
    }

    #[test]
    fn ids_have_the_record_formats_own_forms() {
        let me = Me::draw().expect("a device");
        let roster = Roster::first(&me).expect("a roster");
        let claude = agent_of(&me.name, Client::ClaudeCode);
        assert_ne!(claude, agent_of(&me.name, Client::CodexCli));
        for (id, kind) in [(&roster.person, "human:"), (&claude, "agent:")] {
            assert!(id.strip_prefix(kind).is_some_and(|h| is_hex(h, 32)), "{id}");
        }
        let by = written_by(&prompt(), &me.name, Client::ClaudeCode, &roster.person);
        assert_eq!(by, json!({"author": roster.person, "recorded_by": claude}));
        let end = Entry::End {
            session: "s".into(),
            reason: None,
        };
        let by = written_by(&end, &me.name, Client::ClaudeCode, &roster.person);
        assert_eq!(by, json!({"author": claude, "on_behalf_of": roster.person}));
    }
}
