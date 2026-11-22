# Blood Moon validation

Blood Moon is registered as the red `{2}{R}` enchantment from frozen Oracle
identity `94fac5fe-97d5-4c12-a80c-8efff9d853ae`. Its clause uses the shared
M06 nonbasic-land selection and basic-land subtype setter. The ordinary
untargeted cast pays three mana, including one red, and starts the effect
on resolution. In layer 4, nonbasic lands become Mountains, lose their old
land subtypes and applicable printed abilities, and gain intrinsic red mana.
Their names and supertypes remain intact.
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Shared M06 layer](../../../m06-integration/LAND_SUBTYPE_SETTING.md) ·
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-94fac5fe-97d5-4c12-a80c-8efff9d853ae.md) ·
[Frozen Oracle and roster audit](identity-a01.json)

## Entry and restoration

Each window starts with Blood Moon in hand and runs with its caster in both
seats. Tropical Island and the opponent's Wasteland remain in their original
states while the spell is on the stack. After it resolves, both become
Mountains and Wasteland loses its destruction ability. The basic Forest stays
a Forest. The caster then plays the land under Blood Moon and uses red from
the converted Tropical Island to help pay for Disenchant. The layer effect
lasts until Disenchant resolves. The first land retains its battlefield
identity and tapped status while its original subtypes return. Wasteland
regains its destruction ability and colorless mana. The second land play on
the opponent's turn checks the original entry rules after removal.
[Shared windows](../../../../fixtures/blood-moon/windows.json) ·
[Session tests](../../../../crates/mtg-runner/src/session/blood_moon_tests.rs)

| Window | Under Blood Moon in Rust and Forge | Entry after removal in all three engines |
| --- | --- | --- |
| Steam Vents | Untapped Mountain with red mana and no life choice. | Paying 2 life gives an untapped Island Mountain with blue or red mana. |
| Soporific Springs | The land face of Sink into Stupor enters as an untapped Mountain with red mana and no life choice. | Paying 3 life gives an untapped land with blue mana and no land subtype. |
| Mystic Sanctuary below three other Islands | Untapped Mountain with red mana and no trigger. | Tapped Island with no trigger. |
| Mystic Sanctuary with three other Islands | Untapped Mountain with red mana and no trigger. | Untapped Island with blue mana. Its trigger can target only the controller's eligible Ponder and puts that card on top of their library. |

Removal does not replay the first entry. The comparisons check its restored
subtypes and, where untapped, its live mana choices. The next land play
exercises the original payment or trigger independently. In Forge the
adapter starts the opponent's second-turn main phase directly. Rust and
XMage advance through the turn boundary.
[Native adapters and runner](../../../../tools/blood-moon) ·
[Raw evidence](raw.tar.gz)

## Retained R01 differences

Pinned Forge matches all eight windows. Pinned XMage matches the two
three-Island Mystic Sanctuary windows. The other six differences occur
during first entry, before Blood Moon leaves.

| First land under Blood Moon | Pinned XMage result in both seats |
| --- | --- |
| Steam Vents | Offers a 2-life choice. Declining leaves life at 20 and enters the land tapped, with no legal immediate mana activation. |
| Soporific Springs | Offers a 3-life choice. Declining leaves life at 20 and enters the land tapped, with no legal immediate mana activation. |
| Mystic Sanctuary below three other Islands | Enters tapped with no life choice or legal immediate mana activation. |

All three engines give these entrants the Mountain subtype and suppress
Sanctuary's triggered ability under Moon. All restoration and second-entry
checkpoints match. CR 614.12 evaluates applicable as-enters replacements
with the continuous effects already in play. CR 305.7 removes the
entrant's printed replacement when Blood Moon sets its subtype. The
Steam Vents and Springs rows reproduce the earlier R01 findings with the
registered Blood Moon cast from hand. The below-threshold Sanctuary row
isolates the same issue without an optional payment.
[Exact field differences and projection hashes](comparison.json) ·
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[R01 tracking](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md)

Two original Forge tests covering restoration and Urborg ordering passed.
Nine original XMage tests passed, including the replacement cases that
expect the retained XMage behavior.
`testBloodMoonMadblindMountain` carries its original `@Ignore`; the authored
windows exercise the disputed entry boundary independently. The existing
Mystic Sanctuary and Root Maze R01 prompt difference has its own receipt.
[Native results and source hashes](raw.tar.gz) ·
[Mystic Sanctuary and Root Maze](../mystic-sanctuary/REPORT.md)

## Replay and frozen roster

Two Rust executions reproduced eight Session recordings and eight projections
byte for byte. The Session test checks fresh zone identities, private opponent
hands and atomic rejection of wrong-seat, stale and illegal-payment actions.
The runner verified the eight recordings. The headless desktop diagnostic
checked 132 seat perspectives and eight inspector frames. Both readers
rejected a modified cast payment and a modified second-seat observation.
[Validation receipt](receipt.json) · [Recordings and CLI evidence](raw.tar.gz)

The frozen roster has 117 of 745 selected identities with a registered
definition, up from 116. Blood Moon appears in 21 frozen variants. Two
variants have it in the main deck and 20 have it in the sideboard, with
one variant counted in both. The 127 definition-complete variants remain
the same. All 846 generated C03 files, the S02 freeze, the accepted P02B
catalogue digests, and the archived coverage bindings and A01 audits
verified.
[Frozen identity and per-variant gaps](identity-a01.json) ·
[Verification receipt](receipt.json)

The workspace library run passed 604 tests with eight ignored. The card
and replay suites passed 258 tests, including the six M06 subtype cases.
The seven historical runner targets passed all 27 tests. Formatting and
workspace Clippy with warnings denied passed.
[Validation receipt](receipt.json)

Independent whole-card adjudication, the pinned XMage R01 disposition,
production play admission, and the full A01 roster gates are open.
Live graphical acceptance is outside this headless validation.

## Reproduce

Use a fresh scratch directory. The native runner copies the pinned commits
and offline Maven cache into disposable directories and runs headless.
Cargo and Maven take the exclusive Git-common
`magic-ai-serial-build.lock`. The Session and CLI checks run with host
display and session variables cleared. The archive includes the earlier
harness failures and the corrected runs.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Reference pins](../../../../data/reference-engines.json)

```bash
run=$(mktemp -d /tmp/blood-moon.XXXXXX)
mkdir "$run"/{recordings,rust,runtime,config,cache,data,tmp}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
MOON_RECORDINGS="$run/recordings" MOON_PROJECTIONS="$run/rust" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib blood_moon
tools/blood-moon/run-native.sh forge "$run/forge"
tools/blood-moon/run-native.sh xmage "$run/xmage"
python3 tools/blood-moon/compare.py fixtures/blood-moon/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/blood-moon/audit.py "$run/identity-a01.json"
```
