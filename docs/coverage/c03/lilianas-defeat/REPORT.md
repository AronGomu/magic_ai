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

The Session test uses the registered sorcery and a fixture-local Liliana
planeswalker. It casts from both seats with staged Swamp mana, rejects an
off-color creature, blue funding, and the wrong seat without mutation,
and checks the resulting graveyard and life totals for both viewers.
Four strict recordings verified and reproduced byte for byte on rerun.

```sh
mkdir -p artifacts/lilianas-defeat-replays
LILIANAS_DEFEAT_EVIDENCE_DIR="$PWD/artifacts/lilianas-defeat-replays" \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-runner --lib lilianas_defeat
```

The recordings, checksums, and passing log are under
`artifacts/lilianas-defeat-session-grXrDM`. The initial compile failure
from reading the card name directly from a stack entry is preserved under
`artifacts/lilianas-defeat-session-mVHSqt`.

Independent review, installed-client checks, production admission, and
campaign qualification remain open.

## Pinned engine probes

The headless probes cast the printed sorcery in both seats, using a Swamp
for one black mana. Both probes test the black creature and black
planeswalker target branches and assert the legal target set. Forge and
XMage use Liliana Vess. The Rust Session uses a local planeswalker with
the same color and subtype. The comparison maps these names only for
the tested destruction and life-loss branches.

```sh
tools/run-pinned-native-probe.sh lilianas-defeat forge artifacts/defeat-forge
tools/run-pinned-native-probe.sh lilianas-defeat xmage artifacts/defeat-xmage
python3 tools/lilianas-defeat/compare.py \
  artifacts/lilianas-defeat-replays artifacts/defeat-forge artifacts/defeat-xmage
```

Both pinned suites passed all four cases. The Rust recordings and native
runs agreed on the one-black-mana cast, target and spell reaching the
graveyard, and the final life totals. The opponent lost 3 life when the
target was Liliana and lost no life when the target was Orcish Bowmasters.
The native candidate sets matched the explicit Rust Session assertion.

The retained evidence is under `artifacts/lilianas-defeat-native-BvqepW`.
The initial XMage adapter failed to compile under its Java 8 test target.
The corrected adapter passed at the same revision. All tests ran headlessly
under the shared Git build lock. The native probes cover the ordinary
resolution branches. The Rust response-time color-change case still has
only local rules evidence.

## Desktop decision form

The in-memory egui harness uses AccessKit events to select the registered
black Kaito planeswalker in either caster seat. It verifies the legal black
creature is visible and the blue Delver is absent from the target menu. The
form opens a mana-payment query for exactly the chosen target. The harness
checks that query against the engine and applies the cast from a pool funded
by Swamp. The separate Session test covers staging the Swamp activation.

The harness used no display, compositor workspace, pointer movement, or
global input. The first run used a staged wrapper where the shared test
helper expects an unwrapped cast. That failure is retained under
`artifacts/lilianas-defeat-form-I8sdtZ`.

```sh
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
  -u DBUS_SESSION_BUS_ADDRESS -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
```
