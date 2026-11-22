# Reverent Silence validation

Reverent Silence is a green sorcery with mana cost `{3}{G}`, mana value 4,
and frozen Oracle ID `e670d1c9-5e28-4df8-aad9-d08d19dc74e9`. The compiled
catalogue gains one definition from base `9ffe615f`, raising selected
identity coverage from 144 to 145 of 745. Eleven Hogaak Tempo variants gain
their last main-deck or sideboard definition, taking A01 from 307 to 318 of
1,595 definition-complete variants. The card occurs in 15 frozen variants
as 29 sideboard copies.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-e670d1c9-5e28-4df8-aad9-d08d19dc74e9.md) · [Identity and A01 audit](identity-a01.json)

| Frozen paragraph | Implementation and focused evidence |
| --- | --- |
| If you control a Forest, you may have each other player gain 6 life instead of paying the mana cost | The shared casting path checks current land subtypes and control before staged funding. Basic Forest, tapped Bayou and Dryad Arbor qualify. An opponent's Forest and a Bayou changed by Blood Moon leave the alternative unavailable. The caster can pay the printed cost while controlling a Forest. Witch Hunt prevents payment of the alternative and leaves the printed cast available. The opponent gains six life during payment, before either player can respond. The life gain stays in place when the spell is countered. |
| Destroy all enchantments | Resolution selects all permanents with the current Enchantment type and sends them through one destruction event. This includes either player's permanents and permanents with multiple types. The same-event Leyline of the Void replacement exiles the caster's Beanstalk while Leyline goes to the opponent's graveyard. The spell then goes to the caster's graveyard. The Rust copy fixture covers a type granted by a continuous effect, hexproof, and indestructible. The printed spell can resolve on a battlefield with zero enchantments. |

The spell has a single normal face, no keywords, and the ordinary deck
limit. The clauses have no targets or token definitions. The
base rules for sorcery timing and alternative cost exclusivity apply.
In Rust, a free card-copy permission hides and rejects the life-gain
alternative even with a Forest present. A Damping Sphere fixture locks
a mana increase, then pays it by sacrificing the qualifying Forest as a
mana ability. Incomplete mana payment and life-total overflow both roll
back the staged sacrifice. The registered spell uses the shared
regeneration and zone-replacement handling for destruction.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Rust cases](../../../../crates/mtg-runner/src/session/reverent_silence_tests.rs)

## Pinned engines and replay

Forge and XMage matched all 24 Rust projections across 12 authored
windows and both seats. The projections compare the initial casting
option, spell characteristics, mana paid, target count, life and public
zones while the spell is on the stack, and the resolved or blocked state.
The pinned test trees have no direct Reverent Silence original. XMage
also passed six unchanged
originals that exercise the opponent life-gain cost on Invigorate and
the destruction, replacement, and life-prohibition interactions on
Fracturing Gust. The raw archive preserves the earlier adapter failures
and the first base-catalogue build, which omitted the pinned land-name input.
[Authored windows](../../../../fixtures/reverent-silence/windows.json) · [Engine pins](../../../../data/reference-engines.json) · [Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

Two Rust runs produced 24 byte-identical stock recordings and projections.
The runner verified all 80 checkpoints. The headless desktop replay reader
verified 160 seat perspectives and 24 privileged inspection frames. Both
readers rejected an action that omitted the life-gain cost and a modified
opponent life total.
The desktop form tests verified the alternative and the printed payment
path using application-local AccessKit events in fresh offscreen egui
contexts. All builds used the shared Git-common
`magic-ai-serial-build.lock`. Tests ran with host display and session
endpoints cleared, using short private runtime directories. The verified
inputs include the frozen pool, generated C03 files, and historical
coverage evidence.
[Focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

The regression run passed 736 workspace library tests, 273 card, policy,
and replay tests, 70 offscreen desktop tests, and 27 historical replay
tests. Formatting, all-target and all-feature Clippy with warnings
denied, and 35 coverage tests passed. The C03 and historical audits
verified 846 generated files and 94 archived inputs. The frozen data,
generated admission records, and selected owner tickets match the base.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
- The staged tax and copy interactions have Rust evidence. The pinned
  comparison covers the authored stock windows. Broader life-gain
  interactions and other destruction-replacement combinations remain
  outside this card's comparison.
- The eleven variants still require production play admission. A01
  still requires full paired matches, sideboarding, worker-count parity,
  and resume equivalence.

## Reproduce

Use the implementation revision in the receipt. From a linked worktree,
make the primary checkout's read-only historical inputs available at
`artifacts/` and its pinned XMage source at `.tmp/references/xmage` for the
historical coverage check. The native runner reads the primary checkout's
reference clones, Maven toolchain, and offline cache. Set
`SILENCE_REFERENCE_DEPS` to select another dependency directory.

```bash
run=$(mktemp -d /var/tmp/silence-validation.XXXXXX)
tools/reverent-silence/run-rust.sh "$run/rust" target
tools/reverent-silence/run-native.sh forge "$run/forge"
tools/reverent-silence/run-native.sh xmage "$run/xmage"
python3 tools/reverent-silence/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
