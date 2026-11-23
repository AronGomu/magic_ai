# Unearth

Unearth returns a creature card with mana value three or less from its
caster's graveyard through the shared battlefield-entry rules. Its
cycling uses the shared discard-from-hand activation and draw.

Six headless Session recordings verified both seats. Unearth returned
Baleful Strix and queued its draw trigger. Grafdigger's Cage left the
same legal target in the graveyard without a draw. Cycling drew a card
without moving the creature. The casting prompt excluded expensive
creatures and opposing graveyards.

Workspace check, catalogue tests, coverage tests, and scoped strict
Clippy passed. Evidence is in `artifacts/unearth-bkV2kh`.

The source audit reports 204 of 745 selected definitions and 361 of
1,595 definition-complete variants. Cycling-specific triggers, native
comparisons, independent review, live desktop acceptance, and production
admission remain open.
