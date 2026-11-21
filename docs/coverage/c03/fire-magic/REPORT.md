# Fire Magic validation

The controlled turn registry includes the printed Fire Magic. Prepared
games cover its three tiers, ordinary funding, a spell copy, and the
creature damage event. Whole-card review, deck admission, and A01
campaign qualification remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-c87db803-3490-41bc-af7a-78f99bcd77c8.md)

## Printed rules and scope

The frozen pool, C03 matrix, and captured Oracle object agree on one red
Instant face with printed cost `{R}` and mana value 1. The four exact
paragraphs and their hashes were checked against the original compressed
Oracle file. The face has no alternate face, deck-limit exception, or
semantic object dependency. Fire, Fira, and Firaga are the mode labels.
The Tiered rules binding is CR 702.183a.
[Frozen pool](../../../../data/selected-pool/frozen/pool.json) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

| Mode | Additional cost | Ordinary total | Effect |
| --- | --- | --- | --- |
| Fire | `{0}` | `{R}` | 1 damage to each creature |
| Fira | `{2}` | `{2}{R}` | 2 damage to each creature |
| Firaga | `{5}` | `{5}{R}` | 3 damage to each creature |

The caster announces exactly one mode. The game's cost modifiers apply
to the printed or permitted base cost plus the selected tier's cost.
The reusable cast path handles untargeted modes with fixed generic
additional costs. The total locks before mana activation. Additional mana
leaves the spell's mana value at 1. The instant follows ordinary priority and
origin restrictions. A spell copy inherits the announced tier without
paying or selecting a tier again. A card copy offered as a cast can
select a tier anew and owes that tier even when its printed mana cost
is waived. CR 117.1a, 118.8d, 118.9d, 202.3, 304.1, 601.2b and
601.2f–h, 700.2g–h, 702.183a, 707.10, and 707.12.

Resolution sends one packet per current battlefield creature through the
shared damage journal. Both controllers' creatures participate. The spell
has no target decision, so an empty battlefield, hexproof, and ward
allow the cast. Protection can prevent the damage and indestructible can
keep a creature with lethal damage on the battlefield. The spell creates
no permanents, tokens, or other card objects. A copy exists only if
another card generates it. CR 115.1a, 120.4, 120.6, 400.7, 608.2h,
615.1, 616.1, 702.12b, 702.16e, and 704.5g.

## Pinned native comparisons

Each authored window ran in Rust, Forge, and XMage with both caster
seats. All 20 role-relative comparisons match on the selected mode,
target count, mana value, amount paid, public zones, life, and marked
damage at the included checkpoints. The copy window also compares the
copied spell and the results after its separate resolution.
[Windows](../../../../fixtures/fire-magic/windows.json) · [Comparison](comparison.json)

| Window | Observed result |
| --- | --- |
| Fire | Fire kills Savannah Lions and Invisible Stalker. Grizzly Bears and indestructible Darksteel Myr each keep 1 damage. Burrenton Forge-Tender prevents the red damage. |
| Fira with reduction | Goblin Electromancer reduces Fira to `{1}{R}`. Electromancer and opposing Grizzly Bears die. Centaur Courser keeps 2 damage. |
| Firaga with Twincast | The opponent's copy keeps Firaga. It kills the 2- and 3-toughness creatures and marks Rumbling Baloth for 3. The original keeps Firaga and finishes the Baloth. |
| Empty | Fire resolves with no creatures and no change to life. |
| Fira with Rest in Peace | The lethal creatures from both seats and Fire Magic go to exile. The surviving Centaur Courser keeps 2 damage. |

The adapters use unmodified Fire Magic definitions at the pinned reference
revisions. They supply choices through native mode and mana handling in
prepared games. The Rust companion definitions exercise the relevant
characteristics and clauses, including held-constant companion abilities
such as Goblin Electromancer's reduction in the Fire Magic cast. The
native inventories found zero Fire Magic or FireMagic hits in Forge's
`src/test` paths and XMage's `Mage.Tests` tree at those revisions.

## Ordinary play and replay

The human Session queries the tier before funding. In both seats, stale
revisions, wrong actors, missing or invalid mode announcements, targeted
casts, and insufficient staged allocations leave both observations and
the canonical state unchanged. An opponent hand identity and an absent
identity return the same error. Each of the 20 prepared recordings
re-executes with an empty random tape and matches both observations at
every checkpoint. The tests check opponent hand privacy and both
libraries, and reject a changed tier in the recorded decision.

The additional paired-seat Session windows cover the ordinary bot
funding Fira off-turn, a tax locked before its source is sacrificed
for mana, a staged free card copy paid with green mana, and creatures
created in response. The damage journal suspends both Fire packets
before marking damage, then asks the affected controller to choose
redirection and allocate one point of shared prevention across the
resulting packets. A rejected allocation leaves the batch pending.
The in-memory desktop form selects Firaga and reaches the ordinary
funding query in both seats.
[Session tests](../../../../crates/mtg-runner/src/session/fire_magic_tests.rs) · [Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Evidence and remaining gates

The [receipt](receipt.json) binds the source, inputs, rules, Oracle
object, toolchains, and compiled tests. The [raw archive](raw.tar.gz)
contains the paired recordings, build logs, native inventories, and
projections. C03 reproduced all 846 generated files and passed all 13
tests. The selected ticket, generated A01 block, and historical evidence
paths matched the base revision. The completed Rust test groups passed
492 cases, including all 17 in-memory desktop form tests. Formatting and
workspace Clippy with warnings denied passed.

The first focused Rust compile passed an object ID to a helper that
takes its numeric component. The first Clippy run found an unnecessary
clone in a stack comparison. After correction, the six focused tests
reproduced their recordings and projections byte for byte. The extended
Session suite completed eight of eleven cases before it was stopped to
free the build lock for replay and form regressions. The three
outstanding cases exercise earlier B01 seeds.

All builds used the shared Git-common serial BUILD lock. Rust and the
native adapters ran headlessly with display and session endpoints
unset. The desktop form used in-memory AccessKit events. No test used
the host workspace, focus, pointer, or keyboard.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

The card and mechanic owners still need independent review and the
broader selected-pool interaction sweep, including native parity for
the Rust-only journal, permission, and response windows. P03 still needs
both live worker-to-desktop seat orders. The frozen identity occurs in
17 selected variants. The historical A01 registry audit found one variant
with Fire Magic as its sole definition gap. Admission, representative
full matches, sideboarding, worker-count parity, and resumed campaign
equivalence remain with A01 and the deck owners.

## Reproduce

From a clean checkout, use the repository's pinned reference clones,
offline Maven cache, and Maven toolchain. Set `FIRE_MAGIC_REFERENCE_DEPS`
if these are stored outside the project root's `.tmp`.

```bash
run=$(mktemp -d /tmp/fire-magic-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/rust" "$run/recordings"
export FIRE_MAGIC_PROJECTIONS="$run/rust" FIRE_MAGIC_RECORDINGS="$run/recordings"
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR

flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib fire_magic
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/fire-magic/run-native.sh forge "$run/forge"
tools/fire-magic/run-native.sh xmage "$run/xmage"
python3 tools/fire-magic/compare.py fixtures/fire-magic/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
