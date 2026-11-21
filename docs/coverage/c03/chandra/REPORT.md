# Chandra, Chill of Compliance validation

Chandra adds one controlled playable definition. The frozen roster now has
112 of 745 selected definitions and 124 of 1,595 definition-complete
variants. The newly complete Izzet Delver variant has two copies of Chandra
in its main deck. The frozen admission record still has `play_accepted: false`.
[Identity and roster audit](identity-a01.json) · [C03 ticket](../../../../tickets/parallel-implementation/selected/card-c3dfa1e2-6785-49a0-a194-fb842a8eb63c.md)

## Frozen Oracle coverage

| Printed ability | Observed behavior |
| --- | --- |
| `+1` surveil | Only the resolving player sees the top card before choosing. Keeping the card leaves it on top. A creature or land put into the graveyard stays there. A qualifying card goes through the graveyard to hand under a fresh identity. Dauthi Voidwalker can replace the graveyard move, which prevents the return. |
| `+1` restricted blue mana | The loyalty counter is paid when announced. The ability uses the stack and the blue mana appears on resolution. It pays for a noncreature artifact and for an Adventure cast as an instant. A creature cast and a Daze resolution payment reject it. Unspent mana expires at the step boundary. |
| `−X` tap and stun | The announcement records one legal artifact or creature target and an X from zero through the current loyalty count. X survives source departure and stack copying. Targets are checked again at resolution. The ability can add stun counters to an already tapped target. Each attempted untap removes one stun counter until a later attempt can untap the permanent. |
| `−6` draw emblem | Spending the last six loyalty puts Chandra in the graveyard while the ability is on the stack. Its resolution creates an emblem for the activating player. Each of that player's casts queues one draw above the spell. Opponent casts and spell copies put directly on the stack add no draw triggers. |

The ordinary cast pays `{1}{U}{U}` and enters as a legendary blue Chandra
planeswalker with three loyalty. Loyalty activations require the controller's
main phase and an empty stack, and an activation uses that permanent's
loyalty activation for the turn. The related Oracle emblem printing is
represented by a command-zone object with its own public identity.
[Frozen face, four Oracle paragraph IDs, and rules hashes](identity-a01.json) · [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Gameplay and replay

The shared input supplies nine windows in both seat orders. Rust also tests
staged casting and Adventure funding, a separate counter payment and mana
expiry, ability copying followed by target departure, the bot's choice of
a nonzero X, and emblem triggers during a sequence of casts and copies.
The Session checks compare both public observations, enforce private surveil
choices, reject illegal actions atomically, and verify the deterministic
recordings by replay. A second Rust run reproduced all 28 recordings and
18 projections byte for byte.
[Shared windows](../../../../fixtures/chandra/windows.json) · [Session tests](../../../../crates/mtg-runner/src/session/chandra_tests.rs)

Pinned Forge and XMage each matched Rust in all 18 authored seat windows.
XMage also passed nine unchanged tests from `SurveilTest`, `UginTest`, and
`SuppressionRayTest`. Neither pin contained a Chandra-specific original
test. The native results use each engine's printed card and rules paths
with scripted player decisions.
[Native comparison](comparison.json) · [Raw evidence](raw.tar.gz)

The workspace library suite passed 582 tests. The focused runner
integration suite passed 36, including historical catalogue hash checks.
All 38 application-local desktop forms passed, including choosing a
target and X and submitting the private surveil choice in each seat.
Formatting and all-target workspace Clippy with warnings denied passed.
The broader integration sweep was interrupted after the headless B01
worker comparison passed so the pinned native run could acquire the
serial lock. The archive retains that partial sweep and earlier adapter
and replay failures.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

The C03 generator reproduced all 846 files and the S02 freeze verified.
Both historical A01 gap audits match their archived digests. The C03
generator ran in the primary checkout, where historical artifact links
resolve. The tracked inputs match the base revision in this worktree.
[Validation receipt](receipt.json)

## Qualification gates

- The comparisons cover the authored windows. Additional native comparisons
  for copied abilities, compound replacement interactions, and casts with
  alternate or additional costs remain open.
- The payment protocol records mana by color. For eligible costs the engine
  consumes restricted mana of that color first.
- Independent whole-card review, live graphical acceptance, production
  admission, and A01 full-roster match and campaign qualification remain open.

## Reproduce

Run Cargo and the pinned Maven builds with the Git-common serial build lock.
The validation uses RAM-backed build scratch, no Cargo debug info or
incremental cache, offline dependencies, and cleared host display and session
variables. Desktop form tests use an application-local egui context.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Native runner](../../../../tools/chandra/run-native.sh) · [Reference pins](../../../../data/reference-engines.json)

```bash
run=$(mktemp -d /dev/shm/chandra.XXXXXX)
mkdir "$run/tmp" "$run/rust" "$run/recordings"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/tmp"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
CHANDRA_PROJECTIONS="$run/rust" CHANDRA_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib chandra_
tools/chandra/run-native.sh forge "$run/forge"
tools/chandra/run-native.sh xmage "$run/xmage"
python3 tools/chandra/compare.py fixtures/chandra/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```
