# Ashes to Ashes

The registered sorcery requires two distinct nonartifact creatures. On
resolution, it exiles the still-legal targets together and deals 5 damage
to its caster through the shared damage rules. The engine uses its
existing multi-target announcement form.

Four headless Session recordings verify both seats with both targets
present and with Lightning Bolt removing one before resolution. The
tests also reject one-target and duplicate-target announcements. The
workspace check, nine catalogue tests, four coverage audit tests, and
scoped strict Clippy passed. Logs and recordings are in
`artifacts/ashes-to-ashes-yRzNZ2`.

A follow-up run verified six recordings across both seats. It adds rejected
artifact-creature targeting and removes both targets before resolution.
With both targets gone, the caster takes no damage. The logs and recordings
are in `artifacts/ashes-targets-q5S4bj`.

The source audit reports 181 of 745 selected definitions and 361 of
1,595 variants with complete definitions. Native comparisons, live
desktop acceptance, independent review, and production admission remain
open.
