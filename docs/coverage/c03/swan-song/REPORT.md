# Swan Song

Swan Song targets a current enchantment, instant, or sorcery spell. It
uses the shared counter and token rules. A legal target's controller
gets a blue 2/2 Bird with flying even when the spell is uncounterable.

Four headless Session recordings cover Lightning Bolt with and without
Veil of Summer in both seats. All four verified through replay. Nine
catalogue tests, four coverage audit tests, and scoped strict Clippy
passed. Logs and recordings are in `artifacts/swan-song-BpIFih`.

A follow-up run verified six recordings, including a Counterspell response
that removes Bolt before Swan Song resolves. In both seats Swan Song
went to the graveyard without creating a Bird. The follow-up logs and
recordings are in `artifacts/swan-song-target-3genkI`.

The source audit reports 180 of 745 selected definitions and 360 of
1,595 definition-complete variants. Frozen production admission is zero.
Native comparisons, live desktop acceptance, and independent card
qualification remain open.
