//! A snapshot sealed in pieces, `pneuma-snapshot/1` (contract section
//! 11.4): the body is cut into pieces of one fixed size and each is sealed
//! by itself, so a reader opens it a piece at a time and never holds the
//! sealed and the opened snapshot whole.
//!
//! The pieces are chained as STREAM chains them (Hoang, Reyhanitabar,
//! Rogaway and Vizár, "Online Authenticated-Encryption and its Nonce-Reuse
//! Misuse-Resistance", CRYPTO 2015): every piece is sealed
//! under one key with a nonce made of a prefix drawn once for the
//! snapshot, the piece's number and a mark on the last piece. The nonce's
//! layout is the one of the RustCrypto `aead` crate's `StreamBE32`, a
//! 32-bit big-endian number and then one byte for the mark. Nothing here
//! is this crate's own invention but the header, which is `/0`'s.

use std::io::Read;

use zeroize::Zeroizing;

use crate::aead::{self, NONCE_LEN, TAG_LEN};
use crate::blob::take;
use crate::entropy::Entropy;
use crate::error::VaultError;
use crate::key::Key;

/// Opened bytes, cleared when dropped.
pub type Opened = Zeroizing<Vec<u8>>;

/// The format id of a snapshot sealed in pieces.
pub const PIECES_FORMAT: &str = "pneuma-snapshot/1";

/// The bytes of the body each piece but the last holds: 64 KiB.
pub const PIECE_LEN: usize = 65_536;

/// The bytes of the nonce drawn once for a snapshot: the nonce less the
/// piece's number, four bytes, and the last-piece mark, one byte.
pub const PIECE_PREFIX_LEN: usize = NONCE_LEN - 5;

/// A whole sealed piece: its bytes and its tag.
const SEALED_LEN: usize = PIECE_LEN + TAG_LEN;

/// The header: the format id, a zero byte, the role, a zero byte and the
/// seq, eight bytes big-endian, as `pneuma-snapshot/0` has it.
fn header(role: &str, seq: u64) -> Vec<u8> {
    let mut out = lead(role);
    out.extend_from_slice(&seq.to_be_bytes());
    out
}

/// The header's bytes before the seq.
fn lead(role: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(PIECES_FORMAT.len() + role.len() + 10);
    out.extend_from_slice(PIECES_FORMAT.as_bytes());
    out.push(0);
    out.extend_from_slice(role.as_bytes());
    out.push(0);
    out
}

/// A piece's nonce: the snapshot's prefix, the piece's number from 0 as
/// four bytes big-endian, then 1 for the last piece and 0 for any other.
fn nonce(prefix: &[u8; PIECE_PREFIX_LEN], number: u32, last: bool) -> [u8; NONCE_LEN] {
    let mut out = [0; NONCE_LEN];
    out[..PIECE_PREFIX_LEN].copy_from_slice(prefix);
    out[PIECE_PREFIX_LEN..NONCE_LEN - 1].copy_from_slice(&number.to_be_bytes());
    out[NONCE_LEN - 1] = u8::from(last);
    out
}

/// Seal a body in pieces: the header, a fresh prefix, then each piece
/// sealed under the snapshot key with the header and `context` as its AAD.
/// A body is cut into whole pieces and a last one of 1 to [`PIECE_LEN`]
/// bytes; an empty body is one empty piece. `bad-layout` past 2^32 pieces.
pub fn seal_pieces(
    role: &str,
    seq: u64,
    context: &[u8],
    body: &[u8],
    key: &Key,
    e: &mut dyn Entropy,
) -> Result<Vec<u8>, VaultError> {
    let mut file = header(role, seq);
    let mut aad = file.clone();
    aad.extend_from_slice(context);
    let mut prefix = [0; PIECE_PREFIX_LEN];
    e.fill(&mut prefix)?;
    file.extend_from_slice(&prefix);
    let pieces = body.len().div_ceil(PIECE_LEN).max(1);
    file.reserve_exact(body.len() + pieces * TAG_LEN);
    let mut rest = body;
    for at in 0..pieces {
        let number = u32::try_from(at).map_err(|_| VaultError::BadLayout)?;
        let (piece, after) = rest.split_at(rest.len().min(PIECE_LEN));
        let sealed = aead::seal(key, &nonce(&prefix, number, after.is_empty()), &aad, piece)?;
        file.extend_from_slice(&sealed);
        rest = after;
    }
    Ok(file)
}

/// Open a whole snapshot sealed in pieces: its seq and body. For vectors
/// and tests, and for a caller that wants the body whole; a load reads
/// through [`PieceReader`].
pub fn open_pieces(
    file: &[u8],
    role: &str,
    context: &[u8],
    key: &Key,
) -> Result<(u64, Zeroizing<Vec<u8>>), VaultError> {
    let mut reader = PieceReader::open(file, role, context, key)?;
    let mut body = Zeroizing::new(Vec::new());
    while let Some(piece) = reader.next_piece()? {
        body.extend_from_slice(&piece);
    }
    Ok((reader.seq(), body))
}

/// Where a reader stands.
enum At {
    /// Before the piece of this number, with its sealed bytes if they
    /// were read ahead.
    Piece(u32, Option<Vec<u8>>),
    /// After the last piece.
    End,
    /// After a piece that was refused: nothing more is given.
    Refused,
}

/// A reader of a snapshot sealed in pieces. It holds two sealed pieces at
/// most, the one it opens and the one after it, which says whether the
/// first is the last.
pub struct PieceReader<'k, R> {
    source: R,
    key: &'k Key,
    aad: Vec<u8>,
    prefix: [u8; PIECE_PREFIX_LEN],
    seq: u64,
    at: At,
}

impl<'k, R: Read> PieceReader<'k, R> {
    /// Read the header and the prefix. `bad-format` for another format id
    /// or role, `bad-layout` when the file ends before its first piece.
    /// Nothing is authenticated until a piece is opened.
    pub fn open(
        mut source: R,
        role: &str,
        context: &[u8],
        key: &'k Key,
    ) -> Result<Self, VaultError> {
        let lead = lead(role);
        if read_up_to(&mut source, lead.len())? != lead {
            return Err(VaultError::BadFormat);
        }
        let fixed = read_up_to(&mut source, 8 + PIECE_PREFIX_LEN)?;
        let (seq, rest) = take::<8>(&fixed)?;
        let (prefix, _) = take::<PIECE_PREFIX_LEN>(rest)?;
        let seq = u64::from_be_bytes(seq);
        let mut aad = header(role, seq);
        aad.extend_from_slice(context);
        Ok(PieceReader {
            source,
            key,
            aad,
            prefix,
            seq,
            at: At::Piece(0, None),
        })
    }

    /// The seq the header names. It is authenticated once a piece opens.
    pub fn seq(&self) -> u64 {
        self.seq
    }

    /// The next piece, opened, or `None` after the last. A piece that is
    /// missing, moved, repeated, another snapshot's, altered or cut off
    /// is `open-failed`; bytes that are no whole piece are `bad-layout`.
    /// After a refusal every call is refused.
    pub fn next_piece(&mut self) -> Result<Option<Zeroizing<Vec<u8>>>, VaultError> {
        let (number, ahead) = match std::mem::replace(&mut self.at, At::Refused) {
            At::Piece(number, ahead) => (number, ahead),
            At::End => {
                self.at = At::End;
                return Ok(None);
            }
            At::Refused => return Err(VaultError::OpenFailed),
        };
        let sealed = match ahead {
            Some(sealed) => sealed,
            None => self.read_sealed()?,
        };
        let after = self.read_sealed()?;
        let last = after.is_empty();
        // A last piece holds at least one byte unless it is the only one.
        if sealed.len() < TAG_LEN || (sealed.len() == TAG_LEN && number != 0) {
            return Err(VaultError::BadLayout);
        }
        let nonce = nonce(&self.prefix, number, last);
        let piece = aead::open(self.key, &nonce, &self.aad, &sealed)?;
        self.at = if last {
            At::End
        } else {
            let next = number.checked_add(1).ok_or(VaultError::BadLayout)?;
            At::Piece(next, Some(after))
        };
        Ok(Some(piece))
    }

    /// The next sealed piece: a whole one, or what is left of the source,
    /// which is empty at its end.
    fn read_sealed(&mut self) -> Result<Vec<u8>, VaultError> {
        read_up_to(&mut self.source, SEALED_LEN)
    }
}

/// The next `len` bytes of the source, or all that is left of it.
fn read_up_to(source: &mut impl Read, len: usize) -> Result<Vec<u8>, VaultError> {
    let most = u64::try_from(len).map_err(|_| VaultError::BadLayout)?;
    let mut out = Vec::with_capacity(len);
    source.by_ref().take(most).read_to_end(&mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{header, nonce, open_pieces, seal_pieces, PieceReader, PIECE_LEN, SEALED_LEN};
    use crate::aead::TAG_LEN;
    use crate::entropy::SeededEntropy;
    use crate::error::VaultError;
    use crate::key::Key;

    const ROLE: &str = "exact-index";

    fn key() -> Key {
        Key::new(&[7; 32]).expect("a synthetic key")
    }

    fn body(len: usize) -> Vec<u8> {
        (0..len)
            .map(|i| u8::try_from(i % 251).expect("under 251"))
            .collect()
    }

    fn sealed(len: usize, seed: &[u8]) -> Vec<u8> {
        seal_pieces(
            ROLE,
            9,
            b"context",
            &body(len),
            &key(),
            &mut SeededEntropy::new(seed),
        )
        .expect("a sealed snapshot")
    }

    fn opened(file: &[u8]) -> Result<Vec<u8>, VaultError> {
        open_pieces(file, ROLE, b"context", &key()).map(|(_, body)| body.to_vec())
    }

    /// Where the pieces begin.
    fn start() -> usize {
        header(ROLE, 9).len() + super::PIECE_PREFIX_LEN
    }

    #[test]
    fn a_nonce_is_the_prefix_the_number_and_the_last_mark() {
        let prefix = [0xab; super::PIECE_PREFIX_LEN];
        let n = nonce(&prefix, 0x0102_0304, true);
        assert_eq!(n[..19], prefix);
        assert_eq!(n[19..], [1, 2, 3, 4, 1]);
        assert_eq!(nonce(&prefix, 0, false)[19..], [0, 0, 0, 0, 0]);
    }

    #[test]
    fn a_body_of_any_length_opens_to_itself_with_one_form() {
        for len in [
            0,
            1,
            PIECE_LEN - 1,
            PIECE_LEN,
            PIECE_LEN + 1,
            2 * PIECE_LEN,
            2 * PIECE_LEN + 5,
        ] {
            let file = sealed(len, b"s");
            let pieces = len.div_ceil(PIECE_LEN).max(1);
            assert_eq!(file.len(), start() + len + pieces * TAG_LEN, "{len}");
            assert_eq!(opened(&file).expect("it opens"), body(len), "{len}");
        }
    }

    #[test]
    fn a_sealed_file_is_made_at_its_own_size() {
        // The room for it is taken once, so sealing never holds a second,
        // half-grown copy of a large snapshot.
        for len in [0, 5, PIECE_LEN, 2 * PIECE_LEN + 5] {
            let file = sealed(len, b"s");
            assert!(
                file.capacity() < file.len() + 64,
                "{len}: {}",
                file.capacity()
            );
        }
    }

    /// A source that gives a few bytes a read, and is interrupted first.
    struct Dribble<'a>(&'a [u8], bool);

    impl std::io::Read for Dribble<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if !std::mem::replace(&mut self.1, true) {
                return Err(std::io::ErrorKind::Interrupted.into());
            }
            let n = self.0.len().min(buf.len()).min(1000);
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            Ok(n)
        }
    }

    /// A source that fails.
    struct Broken;

    impl std::io::Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::ErrorKind::PermissionDenied.into())
        }
    }

    #[test]
    fn a_source_that_gives_a_few_bytes_a_read_opens_the_same() {
        let file = sealed(2 * PIECE_LEN + 5, b"s");
        let key = key();
        let source = Dribble(&file, false);
        let mut reader = PieceReader::open(source, ROLE, b"context", &key).expect("a header");
        let mut read = Vec::new();
        while let Some(piece) = reader.next_piece().expect("a piece") {
            read.extend_from_slice(&piece);
        }
        assert_eq!(read, body(2 * PIECE_LEN + 5));
        assert!(matches!(
            PieceReader::open(Broken, ROLE, b"context", &key).err(),
            Some(VaultError::Io(_))
        ));
    }

    #[test]
    fn a_reader_gives_whole_pieces_then_the_last_then_nothing() {
        let file = sealed(2 * PIECE_LEN + 5, b"s");
        let key = key();
        let mut reader =
            PieceReader::open(file.as_slice(), ROLE, b"context", &key).expect("a header");
        assert_eq!(reader.seq(), 9);
        let lens: Vec<usize> = std::iter::from_fn(|| reader.next_piece().expect("a piece"))
            .map(|p| p.len())
            .collect();
        assert_eq!(lens, [PIECE_LEN, PIECE_LEN, 5]);
        assert!(reader.next_piece().expect("the end again").is_none());
    }

    #[test]
    fn a_piece_missing_moved_repeated_or_cut_off_is_refused() {
        let file = sealed(3 * PIECE_LEN + 5, b"s");
        let at = |i: usize| start() + i * SEALED_LEN;
        let piece = |i: usize| file[at(i)..(at(i + 1)).min(file.len())].to_vec();
        let build = |order: &[usize]| {
            let mut out = file[..start()].to_vec();
            for i in order {
                out.extend(piece(*i));
            }
            out
        };
        assert_eq!(
            opened(&build(&[0, 1, 2, 3])).expect("whole"),
            body(3 * PIECE_LEN + 5)
        );
        for (what, order) in [
            ("the first missing", &[1, 2, 3][..]),
            ("a middle one missing", &[0, 2, 3]),
            ("two swapped", &[0, 2, 1, 3]),
            ("one repeated", &[0, 1, 1, 2, 3]),
            ("cut off after a whole piece", &[0, 1, 2]),
            ("cut off after the first", &[0]),
            ("the last one first", &[3, 0, 1, 2]),
        ] {
            assert_eq!(
                opened(&build(order)).err(),
                Some(VaultError::OpenFailed),
                "{what}"
            );
        }
        // Cut inside a piece: what is left of it is read as a last piece.
        assert_eq!(
            opened(&file[..at(2) + 100]).err(),
            Some(VaultError::OpenFailed)
        );
        assert_eq!(
            opened(&file[..file.len() - 1]).err(),
            Some(VaultError::OpenFailed)
        );
        // Cut to less than a tag, or to nothing after whole pieces.
        assert_eq!(
            opened(&file[..at(3) + 3]).err(),
            Some(VaultError::BadLayout)
        );
        assert_eq!(opened(&file[..start()]).err(), Some(VaultError::BadLayout));
        assert_eq!(
            opened(&file[..start() - 1]).err(),
            Some(VaultError::BadLayout)
        );
    }

    #[test]
    fn another_snapshot_s_piece_is_refused() {
        let file = sealed(2 * PIECE_LEN + 5, b"s");
        let other = sealed(2 * PIECE_LEN + 5, b"another prefix");
        let (from, to) = (start() + SEALED_LEN, start() + 2 * SEALED_LEN);
        let mut mixed = file.clone();
        mixed[from..to].copy_from_slice(&other[from..to]);
        assert_ne!(mixed, file);
        assert_eq!(opened(&mixed).err(), Some(VaultError::OpenFailed));
    }

    #[test]
    fn a_whole_last_piece_followed_by_an_empty_one_is_refused() {
        // Two forms of one body would otherwise open: the reader takes an
        // empty last piece only as the only piece.
        let file = sealed(PIECE_LEN, b"s");
        let mut longer = file.clone();
        longer.extend_from_slice(&[0; TAG_LEN]);
        assert_eq!(opened(&longer).err(), Some(VaultError::OpenFailed));
    }

    #[test]
    fn an_empty_last_piece_after_another_is_no_form_of_a_body() {
        // Sealed by hand as the format would seal it, were it allowed: a
        // whole piece that is not the last, then an empty last one.
        let key = key();
        let mut file = header(ROLE, 9);
        let mut aad = file.clone();
        aad.extend_from_slice(b"context");
        let prefix = [5; super::PIECE_PREFIX_LEN];
        file.extend_from_slice(&prefix);
        let whole = body(PIECE_LEN);
        for (number, last, piece) in [(0, false, whole.as_slice()), (1, true, &[][..])] {
            let sealed = crate::aead::seal(&key, &nonce(&prefix, number, last), &aad, piece);
            file.extend_from_slice(&sealed.expect("a sealed piece"));
        }
        assert_eq!(opened(&file).err(), Some(VaultError::BadLayout));
        // The same body in its one form opens.
        let end = file.len() - TAG_LEN;
        let last = crate::aead::seal(&key, &nonce(&prefix, 0, true), &aad, &whole);
        file.truncate(start());
        file.extend_from_slice(&last.expect("a sealed piece"));
        assert_eq!(file.len(), end);
        assert_eq!(opened(&file).expect("one whole piece"), whole);
    }

    #[test]
    fn another_role_seq_context_key_or_format_is_refused() {
        let file = sealed(100, b"s");
        let key = key();
        let open = |file: &[u8], role: &str, context: &[u8], key: &Key| {
            open_pieces(file, role, context, key)
                .map(|(seq, _)| seq)
                .err()
        };
        assert_eq!(open(&file, ROLE, b"context", &key), None);
        assert_eq!(
            open(&file, "idem", b"context", &key),
            Some(VaultError::BadFormat)
        );
        assert_eq!(
            open(&file, ROLE, b"other", &key),
            Some(VaultError::OpenFailed)
        );
        let other = Key::new(&[8; 32]).expect("another key");
        assert_eq!(
            open(&file, ROLE, b"context", &other),
            Some(VaultError::OpenFailed)
        );
        let mut seq = file.clone();
        seq[header(ROLE, 9).len() - 1] ^= 1;
        assert_eq!(
            open(&seq, ROLE, b"context", &key),
            Some(VaultError::OpenFailed)
        );
        let mut old = file.clone();
        old[16] = b'0';
        assert_eq!(
            open(&old, ROLE, b"context", &key),
            Some(VaultError::BadFormat)
        );
    }

    #[test]
    fn after_a_refusal_a_reader_gives_nothing_more() {
        let mut file = sealed(2 * PIECE_LEN + 5, b"s");
        let flip = start() + SEALED_LEN + 3;
        file[flip] ^= 1;
        let key = key();
        let mut reader =
            PieceReader::open(file.as_slice(), ROLE, b"context", &key).expect("a header");
        assert_eq!(
            reader.next_piece().expect("the first").map(|p| p.len()),
            Some(PIECE_LEN)
        );
        assert_eq!(reader.next_piece().err(), Some(VaultError::OpenFailed));
        assert_eq!(reader.next_piece().err(), Some(VaultError::OpenFailed));
    }
}
