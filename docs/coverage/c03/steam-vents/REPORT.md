# Steam Vents validation

Steam Vents is registered as a colorless nonbasic Island Mountain with
mana value 0. Its two basic land types supply the intrinsic blue and red
mana abilities. The card uses the same as-enters life payment handler as
Soporific Springs, with a cost of 2 life. Both Oracle paragraphs and their
source hashes are bound to frozen identity
`17039058-822d-409f-938c-b727a366ba63`.
[Frozen identity and roster audit](identity-a01.json) ·
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-17039058-822d-409f-938c-b727a366ba63.md)

The selected registry rises from 113 to 114 of 745 identities. Steam
Vents is in the main decks of seven frozen variants. Two Izzet Delver
lists now each have one missing definition.

| Frozen variant | Remaining definition |
| --- | --- |
| `2babeb3f829c…` | Ethereal Forager |
| `e99b622644ee…` | Engineered Explosives |

The audit still counts 125 of 1,595 definition-complete variants.
The frozen admission records for the seven affected lists have
`play_accepted: false`. [Frozen roster audit](identity-a01.json)

## Gameplay and replay

| Entry | Verified result in both seats |
| --- | --- |
| Play and pay | The player spends 2 life, uses one land play, and can immediately tap Steam Vents for one blue or red mana. |
| Fetch and pay | Flooded Strand finds it as an Island and Bloodstained Mire finds it as a Mountain. The fetch costs 1 life at activation and entry costs 2 more. The fetched land can tap immediately and the player retains their land play. |
| Decline or have insufficient life | On either entry route the land enters tapped, with no 2-life payment or immediate mana. The existing bot policy chose decline in the payable windows. |
| Blood Moon | An existing Blood Moon removes the as-enters replacement from the prospective entrant. Steam Vents enters untapped with only the Mountain subtype and produces red. |
| Exact payment and payment prohibition | Paying down to 0 is legal on both entry routes, and the player loses at the next state-based action check after entry. A prepared Angel of Jubilation suppresses payment even at 20 life. |

The land's battlefield identity is fresh. The activating player pays
1 life and sacrifices the fetch land before opponents can respond. The
private search choice routes through the same entry replacement as a
hand play, then the library shuffles once. The Session tests reject wrong-seat, stale,
ineligible and unrelated decisions atomically. Both observations agree on
the public state and keep the other seat's hidden cards private.
[Session tests](../../../../crates/mtg-runner/src/session/steam_vents_tests.rs) ·
[Shared windows](../../../../fixtures/steam-vents/windows.json)

Two Rust runs reproduced all 24 recordings and 18 projections byte for
byte. Blood Moon and Angel of Jubilation use scoped test definitions in
four recordings. The runner verified all 20 standard-catalogue recordings.
The headless desktop diagnostic checked 56 perspectives and showed each
private choice only to its actor. Both binaries rejected an edited payment
decision.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Pinned references

Forge matched Rust in all 18 authored windows. XMage matched 16. The
two differences were the paired Blood Moon windows. XMage offered the
two-life choice and Steam Vents entered tapped on decline. Forge and
Rust applied the existing effect to the prospective entrant under CR
614.12, which removes the printed replacement and the Island ability
under CR 305.7. The comparison retains both XMage traces.
[Comparison](comparison.json) ·
[Frozen Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Reference pins](../../../../data/reference-engines.json)

Each reference engine passed five unchanged original tests. Forge ran
the three `UntapStepCastTest` cases that pay with Steam Vents, the
Blood Moon intrinsic-mana and restoration case, and AI scenario 4087
with Stomping Ground. XMage ran the two Steam Vents and Spreading Seas
timestamp cases, the Grasslands entry case that asserts its older
Blood Moon behavior, the mana auto-payment case that includes Steam Vents,
and the Valakut shockland case. The archive holds the original-test
inventory, results and source hashes.
[Raw evidence](raw.tar.gz)

## Preservation and qualification

The reviewed S02 freeze and all 846 generated C03 files verified. Both
historical A01 gap audits and 94 historical source bindings verified.
The P02B tests reproduced the accepted catalogue digests. The primary
checkout supplied the historical artifacts used by the C03 verifier.
[Validation receipt](receipt.json)

The workspace library run passed 590 tests. The card and replay suites
passed 258 tests, the focused runner suite passed 38, and the headless
desktop integration suite passed 21. Formatting and default-feature
workspace Clippy with warnings denied passed. The archive retains the
earlier harness failures and the corrected runs.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

- R01 disposition of the XMage discrepancy and independent whole-card
  review remain open. The Rust comparisons exercise the two Oracle
  clauses across the authored entry routes. The Forge Wurm chain and
  other compound replacement interactions remain outside the Rust
  comparison coverage.
- Live graphical acceptance, production deck admission, and A01
  full-roster match, sideboarding, worker parity and campaign-resume
  qualification remain open.

## Reproduce

The native runner uses the pinned source archives and offline Maven
dependencies under the primary checkout's `.tmp` directory.
`VENTS_REFERENCE_DEPS` selects a separate dependency copy. Cargo and
Maven serialize through the Git-common build lock. Rust Session runs,
the desktop replay diagnostic and the native JVMs ran headless with
host display and session variables cleared. The desktop process tests
used a short isolated scratch path for Unix sockets.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Native runner](../../../../tools/steam-vents/run-native.sh)

```bash
run=$(mktemp -d /tmp/steam-vents.XXXXXX)
mkdir "$run"/{rust,recordings,tmp,runtime,config,cache,data}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
VENTS_PROJECTIONS="$run/rust" VENTS_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib steam_vents
tools/steam-vents/run-native.sh forge "$run/forge"
tools/steam-vents/run-native.sh xmage "$run/xmage"
python3 tools/steam-vents/compare.py fixtures/steam-vents/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/steam-vents/audit.py "$run/identity-a01.json"
```
