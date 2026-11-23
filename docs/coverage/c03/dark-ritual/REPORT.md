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
A dedicated bot sequencing check, desktop acceptance, independent review,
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
