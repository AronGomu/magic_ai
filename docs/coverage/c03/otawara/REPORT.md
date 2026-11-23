# Otawara, Soaring City validation

Base revision `ab15052c`. Frozen Oracle identity
`e9b6a394-691c-425a-9307-76d8edc7375e`.

Otawara plays as an untapped legendary land and taps for blue mana. Channel
uses the existing discard cost and legendary-creature reduction. Its target
must currently be an artifact, creature, enchantment, or planeswalker on the
battlefield. Resolution reuses the same type check and the shared return to
owner's hand.

Both seats verified the discount from Hogaak, that Karakas grants no
discount, and that a plain Island cannot be targeted. The paired fixture
shows all four eligible types in the offer and returns Dryad Arbor to its
owner under a fresh hand identity. A separate fixture covers the untapped
land play and the printed blue mana ability.

Run `cargo test --locked --offline -p mtg-runner --lib otawara` under the
shared build lock. Set `OTAWARA_EVIDENCE_DIR` to an existing output directory
to export the strict replay recordings.

The source audit counts 168 of 745 selected definitions and 354 of 1,595
variants with complete definitions. The variant shared with Bojuka Bog,
`e143f2905c12bb016a9db5f98bed339311ed4b07980a96298b9a99a118765a03`,
now needs only Opposition Agent.

The pinned test-tree search found two Forge Monte Carlo deck references.
Authored native comparisons, review of indirect original tests, independent
whole-card review, live desktop acceptance, production admission, and A01
campaign qualification remain open.
