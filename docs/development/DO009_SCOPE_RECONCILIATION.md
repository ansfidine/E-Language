# DO009 Scope Reconciliation — DO010 §2

## Owner decision evidence

During DO009, the implementation engineer asked:

> "DO009 Phase B mentions approved M08 aggregate semantics, but the repository
> has no separate M08 aggregate specification. Do the DO008 M07 aggregates
> (fixed arrays, structures, nested aggregates, checked bounds,
> positional/default initialization) satisfy Phase B?"

The project owner answered:

> **"M07 aggregates satisfy Phase B (Recommended)"**

This is the exact recorded owner decision. It confirms that the M07 aggregate
features counted as the Phase B aggregate baseline.

## What the decision did **not** authorize

The answer did not cancel or supersede:

- the original DO009 mandatory compiler correctness requirements;
- aggregate functionality listed in the original DO009 sections 9–20;
- the rule that unrelated correctness defects must not be postponed.

The DO009 report's statement that M07 satisfied M08 was therefore correct only
as a Phase B milestone confirmation. DO009 should not have been treated as
complete while sections 3–8 corrections and sections 9–20 aggregate work were
outstanding.

## DO010 correction

DO010 implements the outstanding correctness requirements and the
owner-approved aggregate model in separate commits, preserves the DO009
case-sensitivity and simplified-loop work, and records the outstanding
memory-model/non-goal items explicitly.

No historical branch is rewritten. The DO009 report remains as evidence of the
conditionally accepted simplified-loop slice; this document and the DO010
report supersede its completeness claim.
