# Pneuma build phases

[Design section 10](../docs/design.md#10-build-phases) sets the product order. The [roadmap](roadmap.md) maps audit findings to work. The [epic index](epics/README.md) lists the entry and exit checks for each epic. Earlier handoffs and the previous phase breakdown are in the [archive](archive/README.md).

| Sequence | Work | Evidence to move on |
|---|---|---|
| Foundation | E09, E13–16, E44 and E17 | Gate C reruns, reviewed conformance, Gate D, canaries, mutation checks and MVP tests |
| Mac and client work in parallel | E19–22 and E45 | Reproducible calibration, chosen capture paths, platform limits and a reviewed app base |
| First slice | E23–29 | A signed, offline Mac app tested against design section 10 on a fresh machine |
| Phase 2 | E46 after E45, then E30–33 after E29 | E30 also needs E46. Categories, additional clients, platforms and later calibration each have separate evidence |
| Phase 3 | E34 after E30, then E40, E41 and E42 as their inputs allow | Reproducible subject revision and admission of versioned profiles with explicit unknowns |
| Optional services | E35–36 before hosted use, E37 for relay, E38 for sync and E39 for external signing | Apply the account plan where hosted. Checkpoint signing can follow E29 independently |

The [foundation gates](../docs/foundation.md) keep their existing limits. E44, E45 and E46 are review and experiment handoffs. They add no new evidence format, rule version, product phase or hosted dependency.
