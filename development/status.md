# Where the build stands

2026-12-18. See the [desktop handoff](desktop-handoff.md) for the Windows trial, how to repeat its checks and where to continue. Each ticket's own record says what holds and on which CI run; this note is a summary and is not evidence.

## Done lately

- **Epic 43, the evidence store is this app's own.** The four crates copied from CER at `015d60cd` are now pneuma's, with CER's licence and notice kept. No build, test or CI job reads CER, and no token is needed. All 324 vector files match byte for byte. The copied crates pass mutation testing, with each equivalent mutant excluded with a reason. The store crate allows unsafe code only in the 5 blocks that need it. The review's fixes are in, and the three unused secrets are deleted from the repository.
- **Epic 08, erasure and recovery.** Closed with the review's five fixes (L01 to L05). E08-T08 added withdraw and restore: a record's access is withdrawn rather than its bytes erased, and shredding is kept for secrets.
- **E09-T05, the vault's syncs batched.** The vault flushes once per batch rather than once per record. A capture batch on the Mac went from about 280 ms to 122–138 ms at p95, under gate C's 250 ms. A receipt still goes out only after its bytes are on disk.
- **E20-T01, the cost of a flush on the Mac.** Measured, and the reason for E09-T05.
- **E22-T01, E22-T03, E22-T04, E22-T05.** The Rust MCP library check, keychain restore, inert rendering of hostile record text, and the keychain probe's failed-run test.
- **E14-T06, E14-T07.** Session lineage and reported facts; capture settings and recorded gaps.
- **On main but not yet closed:**
  - E09-T03, timings and gate C: the timing tools and the nightly scale job are built. Gate C does not hold at scale (see below).
  - E19-T01 and E19-T04, the Claude Code hook probe and the capture-card probe: built and passing CI, but their live runs have not happened.
  - E22-T02, the signing check: the keychain checkpoint signer works; signing the binary waits on the owner's one run.

## To resolve now (owner)

1. **Gate C.** CI's scale run reached 16,000 records, not 50,000, in its 5 hours. At 8,000 records, verify took 818 s and a full recount 1,150 s against 60 s limits, and the capture wait was 35 s at p95 against 250 ms. Recall, index rebuild, erase and memory are within their limits. The cause is that the state fold and verification rebuild from scratch. Choose one:
   - **Fold and verify (recommended):** build the incremental state fold and incremental verification.
   - **Smaller scope:** lower gate C's target size and keep the code.

   Until then the nightly scale job fails every night.
2. **The `rustix` dependency.** E09-T05 added `rustix` 1.1.6 to the vault, for Apple targets only, to get a plain `fsync`. Accept it, or ask for another way.
3. **The signing run (E22-T02).** On this Mac, from the repository root:

   ```bash
   cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture
   ```

   It asks the Mac, through a system dialog, to trust the throwaway certificate once; it signs and verifies the binary, then removes the trust and the throwaway keychain.
4. **Sign in for Epic 19.** Run `claude auth login`; headless runs are refused at sign-in until then.
5. **Revoke the old CER tokens** behind the deleted secrets `PAT11`, `PAT1` and `CER_PAT`, in GitHub's settings.

## Next steps

- **After the gate C choice:** with "fold and verify", new Epic 09 tickets for the incremental fold and incremental verification, then a fresh scale run, then E09-T03 and E09-T99 close. The choice and the `rustix` answer go into [docs/decisions.md](../docs/decisions.md) in the owner's words.
- **After the signing run:** record its outcome in E22-T02, close it, then the Epic 22 review (E22-T99).
- **After sign-in:** run E19-T01's and E19-T04's live probes and close them.
- **With the owner at the Mac:** E19-T02 (desktop sessions and files) and E19-T03 (copy and export in the web apps, and the hotkey), then E19-T05 and E19-T99.
- **Other open tickets:** E14-T04, E14-T05 and E14-T99 (verified use, model-written records); E20-T02 to E20-T04 and E20-T99 (Mac timings, idle pass); E41-T05 and E41-T99; E42-T05, E42-T11 and E42-T99.
- **After those:** Epics 13, 15, 16 and 17 complete phase 0's foundation; Epic 21 (model and quote limits) waits on Epic 18, which is done.
