# E18-T02 · Install Hence and validate every plan

## Summary

**Role** engineer. **Target** Hence installed on the Mac at a recorded version, and `hence plan validate --strict` run on every plan under `development/epics/`. **Depends on** [E18-T01](E18-T01-mac-checkout.md).

## Tasks

1. Install Hence with `curl -fsSL https://hence.run/install | bash`, which puts the binary in `~/.local/bin`. Record `hence --version`.
2. Run the structural lint over every plan, and check that it reports 0 errors.
3. Run `hence plan validate <plan> --strict` on every plan, and record its exit status, errors and warnings with its plan.
4. Expect exit 0 and no errors. The only warnings expected are "Rule '…' has no source annotation (defaults to anonymous)", one per rule, which Hence 0.7.0 also gives its own example plan ([finding 02](../findings/02-hence-linux-run.md)). Record any other warning or error as a defect.
5. Fix a plan Hence refuses as a recorded scope change in its epic, then run the lint and Hence on it again.

## Acceptance criteria

- [x] RULE-18-03. Every plan passes `hence plan validate --strict` (exit 0), with the Hence version recorded.
- [x] RULE-18-03. The structural lint still reports 0 errors after every fix.
- [x] RULE-18-03. Each refusal is fixed as a recorded scope change, or recorded as open with its plan and message.

## Verification

On the owner's Mac, from the repository root:

```sh
hence --version
python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl
for p in development/epics/*/*.spl; do echo "== $p"; hence plan validate "$p" --strict; echo "exit $?"; done
```

Keep the whole output in the Result, one block per plan with its warnings. Then `HENCE_AGENT=engineer hence task complete hence-validation development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent engineer`.

## Notes

[INITIATION.md, Work the plan with Hence](../../../INITIATION.md#work-the-plan-with-hence) gives the install and the commands. The [CLI reference](https://docs.hence.run/cli-reference.html) gives each command's syntax.

Hence is in beta, so the owner picks the version every plan keeps (the epic contract's open item). A later version means a new validation run, recorded here or in a new ticket.

[Finding 02](../findings/02-hence-linux-run.md): Hence 0.7.0 for Linux validated every plan with `--strict` on 2026-12-08, after each fact a reviewer records later was given its pending default. This ticket repeats the run on the Mac. The structural lint never replaces Hence.

Hence's CLI reference says `hence task complete` reads its agent from `HENCE_AGENT`; in Hence 0.7.0, `--agent` sets it too and overrides the variable ([finding 02](../findings/02-hence-linux-run.md)). As [INITIATION.md](../../../INITIATION.md#work-the-plan-with-hence) notes, every `task complete` command here sets both. Check that each `(claims ...)` block it appends names `agent:<role>` for the intended role, and never edit one by hand.

## Result

Run on the owner's Mac on 2026-12-11.

- `hence --version`: `hence 0.7.0`
- Structural lint: `36 plan(s), 0 error(s), 0 warning(s)`
- `hence plan validate <plan> --strict` run on all 36 plans under `development/epics/`. Every plan returned `Valid SPL plan.` and exit 0.
- The only warnings were Hence 0.7.0's expected "Rule '…' has no source annotation (defaults to anonymous)" warnings, one per rule. No other warnings or errors were reported.
- No plan refused validation, so no scope changes were required.
- Ticket marked complete with `HENCE_AGENT=engineer hence task complete hence-validation development/epics/epic-18-mac-workspace/epic-18-mac-workspace.spl --agent engineer`.
