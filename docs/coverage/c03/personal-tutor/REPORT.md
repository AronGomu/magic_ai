# Personal Tutor

The registered `{U}` sorcery uses the shared typed search instruction.
The controller sees the private search window and can select only a
sorcery or decline. A selection is revealed to both players before the
shuffle and placed on top. Declining still shuffles.

Both seats exercised selection and decline through staged casting. The
Session rejects an instant, a land, and wrong-seat responses without
mutation. The two outcomes consume one and two shuffle results,
respectively, and the next ordinary draw verifies the library top.
Four strict recordings verified.

```sh
mkdir -p artifacts/personal-tutor-replays
PERSONAL_TUTOR_EVIDENCE_DIR="$PWD/artifacts/personal-tutor-replays" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib personal_tutor
```

Personal Tutor appears in 98 frozen variants. The source audit finds
175 of 745 selected identities and 360 of 1,595 variants with complete
definitions. Frozen admission records zero accepted variants.
The passing Rust evidence is under `artifacts/personal-tutor-UqQw0c`.
The original fixture attempted to pass during a turn-based decision
and is preserved with the audit in `artifacts/personal-tutor-pg3Ak6`.

Pinned native comparisons, independent card review, live desktop
acceptance, and production qualification remain open.
