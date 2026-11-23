# Opposition Agent and combined-zone searches

Project base revision `4802b2dd`.

When Surgical Extraction's caster searches their own hand, graveyard, and
library under an opposing Agent, the hand and graveyard choice goes to
the caster. The library choice goes to Agent's controller. That controller
can see the caster's hand during the library search. The library's matching
cards go to exile with play permission when found. Hand and graveyard
selections receive ordinary exile, and one shuffle follows the library
decision.

The split follows the search and control boundaries in the frozen rules
701.23 and 724. The pinned XMage search implementation visits the graveyard,
hand and library in sequence. Forge's Agent rule grants permission on finds
moving out of the library. This is a source review. The combined Rust case
still needs fresh native execution to compare decision and resolution
checkpoints.

Both seat orientations verify separate private prompts, atomic rejection
of cross-zone and wrong-actor choices, scoped hand visibility, exact
shuffle tape consumption, and permission only for the library card.
Existing Surgical Extraction and subtype fetch cases run through their
ordinary entry points.

Run `cargo test --locked --offline -p mtg-runner --lib search_exile` under the
shared build lock. Set `SEARCH_EXILE_EVIDENCE_DIR` to an existing directory
for the replay recordings.

The older XMage original-case translations are covered in
[XMage originals](XMAGE_ORIGINALS.md). Authored Forge comparisons, independent
whole-card review, desktop acceptance, production admission, and A01
campaign qualification remain open.
