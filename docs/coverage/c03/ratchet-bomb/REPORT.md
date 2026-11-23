# Ratchet Bomb validation

Base revision `fb6d77fa`. Frozen Oracle identity
`255d752a-8251-4e4c-99d6-4a1648de1474`.

The registered two-mana artifact uses the shared tap ability to put a charge
counter on its own battlefield identity. The separate tap-and-sacrifice
ability retains the departing source's charge count and uses the shared batch
destruction rule for nonland permanents of that mana value.

The Session fixture ran the zero- and one-charge branches in both seats. It
verified that the first ability uses the stack, paying its tap cost prevents
the sacrifice activation until untap, and the sweep destroys matching
permanents on both sides while leaving Dryad Arbor on the battlefield. All
four recordings strictly re-executed, including both player observations.

Run `cargo test --locked --offline -p mtg-runner --lib powder_keg` under the
shared build lock. Set `RATCHET_BOMB_EVIDENCE_DIR` to an existing output
directory to export the recordings. The initial test build attempted to read
private state. The passing fixture reads the public Session observation.

The roster audit found **159 of 745 selected card definitions** and
**347 of 1,595 variants with complete definitions**. Variant
`f0b4c8fa3100ccdb6bcfc9b8a5cc41ee30d974a48ba488bf081d4bb48f9023f0`
is newly definition-complete.

Pinned native comparisons, exact original-case dispositions, independent
whole-card review, live desktop acceptance, production admission, and A01
campaign qualification remain open.
