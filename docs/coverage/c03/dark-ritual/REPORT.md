# Dark Ritual

The registered instant costs one black mana and gives its controller
three unrestricted black mana on resolution. It uses the normal stack
and countering paths. The fixed-mana instruction shares checked pool
addition with the existing mana-color choice.

The paired-seat Session test casts with staged Swamp funding, counters
the spell through ordinary play, spends resolved mana on Nethergoyf,
and verifies the remaining pool empties when the step advances.

The frozen roster contains Dark Ritual in 217 variants. The source audit
now finds 173 of 745 selected identities defined and 360 of 1,595 variants
with complete definitions. The frozen admission inventory records zero
accepted variants.

Validation logs and strict recordings are under `artifacts/dark-ritual-5UmRUu`.
A dedicated bot sequencing check, live desktop acceptance, independent review,
and production qualification remain open.

## Native reproduction

```sh
tools/run-pinned-native-probe.sh dark-ritual forge artifacts/dark-ritual-forge
tools/run-pinned-native-probe.sh dark-ritual xmage artifacts/dark-ritual-xmage
python3 tools/dark-ritual/compare.py \
  artifacts/dark-ritual-5UmRUu artifacts/dark-ritual-forge artifacts/dark-ritual-xmage
```

Pinned Forge and XMage matched all four Rust cast outcomes. Each engine
produced three black mana on resolution and zero when Counterspell
countered the Ritual. Both native suites also verified the resulting
Nethergoyf cast, two black mana remaining afterward, and the pool empty
at combat. The compiled native suites ran headlessly under the shared
build lock and verified the pinned card sources afterward.

The comparison and raw reports are under
`artifacts/dark-ritual-native-b0SdHd`. The first XMage adapter had queued
Nethergoyf before Ritual resolved. The first Forge adapter passed the
spell's backing card to Counterspell instead of its stack ability.
Both failing runs remain in the same directory next to the passing retries.

## Desktop staged payment

The in-memory desktop harness casts Dark Ritual from both seats through
the priority form, spell announcement, staged Swamp activation, and
payment confirmation. The preview leaves the game state untouched. After
confirmation the spell is on the stack with the mana pool empty. After
both players pass, the caster has three black mana.

All 72 decision-form tests passed with display and compositor variables
unset and app-local AccessKit input. The passing log is under
`artifacts/dark-ritual-form-dDkQYo`. The first test used the wrong button
label for a fixed-cost spell. Its output is preserved under
`artifacts/dark-ritual-form-l1qYMt`.

```sh
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
  -u DBUS_SESSION_BUS_ADDRESS -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE \
  flock "$(git rev-parse --git-common-dir)/magic-ai-serial-build.lock" \
  cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
```
