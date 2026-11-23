# Rip Apart

The frozen sorcery uses shared modal casting and staged payment. It
deals three damage to a creature or planeswalker, or destroys an
artifact or enchantment.

Six headless Session recordings verified creature damage and both
destruction target types across both seats. The tests also rejected
player targets and targets belonging only to the other mode. The first
compile caught a missing fixed-damage wrapper. The corrected build,
catalogue tests, coverage tests, and scoped strict Clippy passed. See
`artifacts/rip-apart-yPr1cz` for evidence.

A follow-up run verified eight recordings across both seats. The two new
planeswalker cases show Ashiok dropping from five loyalty to two, with
both life totals unchanged. See `artifacts/rip-apart-walker-Jyniin`.

The source audit reports 201 of 745 selected definitions and 361 of
1,595 definition-complete variants. Native comparisons, independent review, live desktop acceptance, and
production admission remain open.
