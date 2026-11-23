# Liliana's Defeat

The frozen sorcery costs one black mana. Its shared targeting rule requires
a currently black creature or planeswalker at announcement and resolution.
The destruction path honors regeneration and indestructible. The life-loss
instruction uses the target's battlefield planeswalker subtype and controller
at resolution, including when a destruction prevention or replacement changes
the outcome. The subtype check works for printed and layered characteristics.

The focused rules fixture covers either player controlling the target,
rejecting an off-color target without committing a cast, losing legality
after a color change, and distinguishing a Liliana subtype from a name
containing Liliana.

```sh
flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-core -p mtg-policy -p mtg-cards --lib
flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-cards --test family_registration
PYTHONPATH=tools python3 -m unittest test_coverage_index test_audit_a01_definition_gaps
python3 tools/audit_a01_definition_gaps.py
```

The source audit increases coverage from 169 to 170 of 745 selected
identities and from 355 to 357 of 1,595 definition-complete variants.
The two affected variants are
`39638f15e844a87fe243392b1a89b7233519c3a634a6ba0e4fdfa0149155cd3b` and
`8141c6e9b460ab75919d51b2249ead6462917196ddd04c4745d9efb69dab4d1f`.
Frozen admission still records zero accepted variants.

Paired-seat Session and replay artifacts, pinned native comparisons,
independent review, installed-client checks, production admission, and
campaign qualification remain open.
