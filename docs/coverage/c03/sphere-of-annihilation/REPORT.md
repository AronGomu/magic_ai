# Sphere of Annihilation validation

Base revision `c6d7291a`. Frozen Oracle identity
`b96399f9-c0ba-4507-be13-65cf716b7757`.

The artifact uses shared `{X}{B}` casting. Its entry replacement reads the
resolving spell's X and adds that many void counters. The controller's upkeep
trigger uses the original permanent's current or last known counter count
and exiles the source, qualifying creatures and planeswalkers, and qualifying
cards in both graveyards in a single zone-move batch.

Both seats verified X = 3 and mana value four on the stack. At upkeep, a
two-mana creature and three-mana planeswalker were exiled, along with eligible
cards from both graveyards. Hogaak and Ponder stayed in their original zones.
The Disenchant branch removed Sphere in response and the sweep still used
three void counters. All four recordings verified with both seat observations.

Run `cargo test --locked --offline -p mtg-runner --lib sphere_of_annihilation`
under the shared build lock. Set `SPHERE_EVIDENCE_DIR` to an existing directory
to export the recordings.

The source audit counts 166 of 745 selected definitions and 354 of 1,595
variants with complete definitions. Newly complete variant
`c99e2ef63e1ca12cb62cea6976c3b172867368969276d374daea9d3681079544`.

A literal name search of pinned Forge and XMage test trees found no direct
matches. Authored native comparisons, review of indirect originals,
independent whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification remain open.
