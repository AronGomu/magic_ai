# Bojuka Bog validation

Base revision `ba061377`. Frozen Oracle identity
`04b7362d-0490-4cb0-b5d7-2a7732f659ce`.

Bojuka Bog uses the shared land-play and entry journal. It enters tapped,
has a printed black mana ability, and uses the shared targeted entry and
graveyard exile rules. It has no basic land subtype.

Both player seats tested targeting either player's graveyard. The fixture
verifies tapped entry, rejects tapping for mana on entry, and destroys Bog
with Wasteland while the trigger is pending. The chosen player's graveyard
is then exiled, including whichever land has joined that graveyard. The
other player's original graveyard cards remain. All four strict replays
verified with both player observations.

Run `cargo test --locked --offline -p mtg-runner --lib bojuka_bog` under the
shared build lock. Set `BOJUKA_BOG_EVIDENCE_DIR` to an existing directory to
export recordings. The initial fixture counted only the two starting cards
in the chosen graveyard. The corrected fixture also verifies the land added
before resolution.

The source audit counts 167 of 745 selected definitions and 354 of 1,595
variants with complete definitions. Variant
`e143f2905c12bb016a9db5f98bed339311ed4b07980a96298b9a99a118765a03`
still needs Opposition Agent and Otawara, Soaring City.

Pinned reference test trees contain Bojuka Bog uses in Forge's graveyard
lands Monte Carlo fixture and five XMage test classes. Native comparison,
original-case execution and applicability review, independent whole-card
review, live desktop acceptance, production admission, and A01 campaign
qualification remain open.
