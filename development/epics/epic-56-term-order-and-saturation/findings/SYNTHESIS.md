# Evidence for Epic 56

Design section 8 builds a record tree under each open category and says that the order in which the tree reads a record's terms decides where it splits. On 2026-12-23 the owner required that the order be named and versioned with the rules, that one order hold throughout a measuring window, and that working it out have a stated limit ([decisions](../../../../docs/decisions.md)). [E46-T03](../../epic-46-category-experiments/tickets/E46-T03-branch-study.md) compares keyed lexical order, filtered frequency and co-occurrence scoring and counts the branches that move inside a window; [E30-T06](../../epic-30-categories/tickets/E30-T06-record-tree.md) builds the order it recommends. Neither has started: Epic 46 follows the independent review.

The third audit (2026-12-23, sections 4.3 and 4.4) adds three things to that work:

- **Bounds for the co-occurrence order:** at most 128 terms and 16 terms of each record, so at most 120 pairs a record whatever its length.
- **A window rule:** terms first seen inside a window go after every ranked term. A record's branch is set by its first-ranked terms, so such a change can split a branch further and never moves a record across.
- **Counts at each level:** gained and adding-nothing counts kept at a place and each place above it.

Its figures come from its own corpus of 120 records in four topics, which did not arrive with its text: purity 1 for the bounded order, and 0, 21 and 61 records moved with the order extended, recounted by frequency and recounted by score. The score's formula did not arrive either. E56-T01 defines one and builds a corpus here. A kind is a category with a mark of its own, so E56-T03 also says whether level counts show anything those marks do not.

[Roadmap disposition](../../../roadmap.md#0b-work-from-the-third-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A candidate order maps a term to a prime, uses a float or a seed, passes its stated limit, depends on the order records or terms arrive in, or an extension inside a window moves a record between existing branches. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check each order under shuffles of records and terms, its stated limit, the every-case test of the window rule, and that no reference maps a term to a prime or uses a float. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
