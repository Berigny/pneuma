//! The vault a `write` run built, opened again by a measure that reads or
//! writes it (contract section 10.2).

use std::path::Path;

use pneuma_decide::Shipped;
use pneuma_profile::{Seq, Timestamp};
use pneuma_recall::ExactIndex;
use pneuma_state::State;
use pneuma_store::{LogRead, ScriptClock, SqliteLog};
use pneuma_vault::{Ledger, Vault};

use crate::generate::Plan;
use crate::runner::{advance, seams, VAULT};
use crate::scenario::hex_bytes;
use crate::texts::VaultTexts;
use crate::RunError;

/// The vault under a run's folder, its clock, and the plan it was built
/// from.
pub struct Bench {
    /// The plan of `--seed` and `--records`.
    pub plan: Plan,
    /// The vault, opened with its syncs.
    pub vault: Vault<SqliteLog>,
    /// The vault's clock: [`Bench::tick`] gives it each batch's reading.
    pub clock: ScriptClock,
    /// The shipped sets.
    pub shipped: &'static Shipped,
}

/// A store error as the runner's.
pub(crate) fn store(e: &pneuma_store::StoreError) -> RunError {
    RunError {
        part: "store",
        code: e.code_str().to_string(),
    }
}

impl Bench {
    /// Open the vault under `root` that a `write` run of `plan` built.
    pub fn open(root: &Path, plan: Plan) -> Result<Bench, RunError> {
        let setup = plan.setup();
        let seed = hex_bytes(&setup["vault_seed"], "vault_seed")?;
        let shipped = pneuma_decide::shipped()?;
        let rules = |read: Seq, received: Timestamp| shipped.records(read, received);
        let clock = ScriptClock::from_timestamps([]);
        let vault = Vault::<SqliteLog>::open(
            &root.join(VAULT),
            seams(root, &seed, &crate::runner::Syncs::On)?,
            Box::new(clock.clone()),
            &rules,
        )?;
        Ok(Bench {
            plan,
            vault,
            clock,
            shipped,
        })
    }

    /// The log's head seq.
    pub fn head(&self) -> Result<Seq, RunError> {
        LogRead::head(self.vault.log())
            .map(|h| Seq(h.seq))
            .map_err(|e| store(&e))
    }

    /// Give the vault's clock one reading a millisecond past the last
    /// batch's, for the next batch, and return it.
    pub fn tick(&self) -> Timestamp {
        let t = advance(self.vault.last_received(), 1);
        self.clock.push(t);
        t
    }

    /// The fold of the whole log, one item at a time.
    pub fn fold(&self) -> Result<State, RunError> {
        Ok(State::as_of(
            self.vault.facts(),
            self.head()?,
            self.shipped,
        )?)
    }

    /// The exact index of the whole log, rebuilt from it.
    pub fn index(&self) -> Result<ExactIndex, RunError> {
        self.vault.check_index_log()?;
        Ok(ExactIndex::rebuild(
            self.vault.facts(),
            self.head()?,
            &VaultTexts(&self.vault),
            self.vault.term_key(),
        )?)
    }
}

/// The records of a log: every item the vault's fact log holds.
pub(crate) fn items<L: Ledger>(v: &Vault<L>) -> usize {
    pneuma_profile::FactLog::upto(v.facts(), Seq(u64::MAX)).len()
}
