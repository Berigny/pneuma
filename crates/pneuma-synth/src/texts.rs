//! Recall's text source over the vault (contract section 4.3, reading 4):
//! a record's redacted parts, read from its blob in capture's stored parts
//! layout (`docs/contracts/capture.md`, section 2). Recall cannot depend on
//! capture, nor capture on recall (foundation 3.2), so the one
//! implementation over that layout is here, where both meet.

use pneuma_capture::decode_body;
use pneuma_match::Form;
use pneuma_profile::RecordId;
use pneuma_recall::{RecallError, TextSource};
use pneuma_vault::{BlobState, Ledger, Vault};

/// A vault's blobs as recall's text source.
pub struct VaultTexts<'v, L: Ledger>(pub &'v Vault<L>);

impl<L: Ledger> TextSource for VaultTexts<'_, L> {
    /// The parts of a record's blob, each its form and its text, in order.
    /// A blob that is not live gives none, so the record is held with no
    /// rows; a body out of the layout, or a part that is not UTF-8, is
    /// `texts`, as is a vault that cannot read the blob.
    fn parts(&self, record: &RecordId) -> Result<Option<Vec<(Form, String)>>, RecallError> {
        let (state, bytes) = self.0.open_blob(record).map_err(|_| RecallError::Texts)?;
        let (BlobState::Live, Some(bytes)) = (state, bytes) else {
            return Ok(None);
        };
        let parts = decode_body(&bytes).map_err(|_| RecallError::Texts)?;
        parts
            .into_iter()
            .map(|p| {
                String::from_utf8(p.bytes)
                    .map(|t| (p.form, t))
                    .map_err(|_| RecallError::Texts)
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Some)
    }
}
