# Cursed Totem validation

Cursed Totem adds the 118th registered definition among 745 selected Oracle
identities at `cd185eb2`. It appears in 24 frozen sideboards. The number of
definition-complete variants stays at 127 of 1,595. One affected variant now
needs only Karn, Argent Defender. The frozen admission records still disallow
production play for all 24.
[Identity and exact variant gaps](identity-a01.json)

## Rules coverage

The colorless artifact costs `{2}` and has one printed clause, “Activated
abilities of creatures can't be activated.” The shared Null Rod check now
matches an activation source's current battlefield creature or artifact type
against each active prohibition. Cursed Totem affects both players and applies
to mana abilities. An activation printed on a creature card in another zone
falls outside this battlefield restriction. The prohibition applies while
Totem is tapped. Multiple copies apply independently, and a Totem that loses
its printed ability no longer contributes a restriction.
[Frozen card](../../../../tickets/parallel-implementation/selected/card-6225a704-430a-4f56-ad87-0e8d87f285f5.md) ·
[Shared check](../../../../crates/mtg-core/src/game/prohibitions.rs) ·
[Pinned rules, including 109.2, 113.7a, 602.5 and 611.3b](../../../../data/rules/MagicCompRules-20261106.txt)

Priority and payment queries, staged payments, direct submissions and replay
use the same validation. A card spell and its triggered ability remain legal,
as does an activated ability already on the stack when a Totem regains its
restriction. The one printed clause introduces no target, choice, optional
cost, generated object or replacement event.
[Core tests](../../../../crates/mtg-core/src/game/prohibitions/tests.rs) ·
[Registered definition](../../../../crates/mtg-cards/src/interaction_family.rs)

## Paired Session and native windows

| Window | Checked behavior |
| --- | --- |
| Cast and departure | Both activation kinds are available with Totem in hand and on the stack. On the battlefield it stops Dryad Arbor's mana ability and Pashalik Mons's activated ability for each player. Island and Lotus Petal still produce mana. Petal funds Stitcher's Supplier and its entry trigger mills three cards. Disenchant removes Totem and Dryad Arbor again produces green mana. Rust also pays for the restored Pashalik activation and resolves its death trigger and two Goblin tokens. |
| Current creature type | Unlicensed Hearse's exile and crew abilities are available before crew and while crew is on the stack. After resolution it is an untapped 2/2 artifact creature and Totem blocks both abilities even with an untapped crew candidate. Cleanup restores both activations. The Rust bot passes in the prohibited window and exiles the last linked target after cleanup. |

The Session test rejects blocked direct and staged choices, wrong-seat and
stale submissions, and illegality inserted at replay checkpoints. An invalid
staged Supplier payment runs a valid Lotus Petal activation before the
prohibited Arbor activation. The failed preview and submission preserve the
original objects, costs, mana, stack, revision and both observations. Each
seat sees the same public objects and only its permitted hand information.
[Prepared inputs](../../../../fixtures/cursed-totem/windows.json) ·
[Session test](../../../../crates/mtg-runner/src/session/cursed_totem_tests.rs)

Rust uses a fixture-only Dryad Arbor definition for the established battlefield
land-creature characteristics and intrinsic mana. The paired cast and departure
recordings therefore verify with the prepared catalogue in the Session test.
The Hearse recordings use the standard catalogue.

## Native comparison

All eight comparisons match Rust at the recorded checkpoints. Forge also
attempts the prohibited Pashalik transaction for each player and checks that
it spends no mana, pays no sacrifice, and creates no stack item. XMage checks
its playable activations and executes the restored Arbor mana activation.
Neither pinned test tree has an original that names Cursed Totem. The two
original XMage Hearse exile tests and its basic crew test passed.
[Exact projections](comparison.json) ·
[Forge adapter](../../../../tools/cursed-totem/forge/MagicAiCursedTotemTest.java) ·
[XMage adapter](../../../../tools/cursed-totem/xmage/MagicAiCursedTotemTest.java)

The archive retains the initial harness failures. Forge's adapter now saves
the stack timestamp before resolution can change the card wrapper. XMage
requires the array overload for two targets and an explicit end to the crew
choice when an extra creature is still available. Those corrections changed
the adapters only. The matching windows required no reference engine patches.
[Raw evidence](raw.tar.gz)

## Verification

Two runs of the committed Session test reproduced all four recordings and
their projections byte for byte across 156 checkpoints. The tests rejected
12 inserted illegal replay decisions. Both command-line readers verified the
standard-catalogue Hearse recordings and rejected a blocked activation
inserted in each. The headless desktop reader checked 24 player perspectives
and two explicit inspector frames.

The workspace library suite passed 607 tests with eight ignored. The
headless desktop suite passed 11 replay tests and 41 in-memory form tests.
Formatting and workspace Clippy with warnings denied passed. The frozen
S02 data, all 846 generated C03 files, the generated A01 block, and the
earlier coverage and roster audit hashes verified.
[Validation receipt](receipt.json) · [Recordings and verification logs](raw.tar.gz)

## Qualification status

Independent whole-card review and live desktop acceptance remain open.
Production admission and A01 full-roster paired matches, sideboarding,
worker-count parity, and resumed-trace equivalence remain release gates.
[C03 card acceptance criteria](../../../../tickets/parallel-implementation/selected/card-6225a704-430a-4f56-ad87-0e8d87f285f5.md) ·
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the implementation commit in the receipt and a fresh scratch directory.
Cargo and Maven take the exclusive Git-common
`magic-ai-serial-build.lock`. The native runner uses pinned source archives and
an offline Maven cache copy from the primary checkout's `.tmp` directory.
Set `TOTEM_REFERENCE_DEPS` to use another copy.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Reference pins](../../../../data/reference-engines.json)

```bash
run=$(mktemp -d /tmp/cursed-totem.XXXXXX)
mkdir "$run"/{recordings,rust,config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
TOTEM_RECORDINGS="$run/recordings" TOTEM_PROJECTIONS="$run/rust" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib cursed_totem
tools/cursed-totem/run-native.sh forge "$run/forge"
tools/cursed-totem/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/cursed-totem/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/cursed-totem/audit.py "$run/identity-a01.json"
```
