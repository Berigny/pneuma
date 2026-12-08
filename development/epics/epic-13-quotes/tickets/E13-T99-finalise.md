# E13-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E13-T02](E13-T02-labelling-harness.md).

## Tasks

1. Check each RULE-13 condition against the match crate contract's part 2, the scale job's `timings.json`, the harness and the ticket Results.
2. Re-run the quote vectors and the harness fixtures on a fresh checkout at the checked revision.
3. Check gate C's quote-check re-check and question 9's entry in `docs/decisions.md`.
4. Review CLAIM-13-01 and CLAIM-13-02 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-13-01 to RULE-13-04. The quote check passes its vectors in Rust and Python and is timed within gate C's limit, and the labelling harness reports its bound.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-13-03. Gate C's quote-check re-check is recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-13-quotes/epic-13-quotes.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-13-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-13-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-c-recorded` is asserted at [E13-T01](E13-T01-quote-check.md). If `epic-13-closure-ready` does not hold, `hence query why-not epic-13-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-13.contract.yaml) lists the rules and the open item.

Handoffs are whole-epic: Epics 14 and 21 each assert `epic-13-handoff-accepted` once this ticket is accepted.

If the re-check needed an amendment, CLAIM-13-01 clears only after it is recorded and the reviewer rechecks it. The original finding stays.

## Result

Pending. Ticket verification not run.
