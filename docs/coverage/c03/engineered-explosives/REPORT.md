# Engineered Explosives validation

Engineered Explosives is registered as the colorless `{X}` artifact from
frozen Oracle identity `95fd897e-9086-42c4-8e0d-61bb02333c5f`. The shared
cast prompt announces X and locks the total cost before staged mana
abilities run. The spell's mana value is X on the stack and zero in the
other tested zones. Sunburst reads the distinct colored mana in the
validated allocation and applies charge counters as the artifact enters.
[Frozen Oracle object, clause IDs, and rules](identity-a01.json) ·
[Definition](../../../../crates/mtg-cards/src/engineered_explosives_family.rs)

The activated ability costs `{2}` and the artifact itself. It puts an
untargeted ability on the stack. The source's last known charge count is
captured immediately before its sacrifice. On resolution the engine
identifies every current nonland permanent with that exact mana value
and destroys them in a single event.
[Shared sacrifice](../../../../crates/mtg-core/src/game/sacrifice.rs) ·
[Shared destruction](../../../../crates/mtg-core/src/game/destruction.rs) ·
[Frozen Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Pinned native comparisons

Forge and XMage each matched Rust at cast, entry, sacrifice, and
resolution in all 12 windows. Every window ran with the caster in
both seats.
[Comparison and trace hashes](comparison.json) ·
[Native revisions, raw traces, and original-test results](raw.tar.gz)

| Window | Verified result |
| --- | --- |
| Zero | Casting with X = 0 costs no mana and gives zero counters. The ability destroys zero-value nonlands on both sides. |
| Colorless | Ancient Tomb pays for X = 2 and deals 2 damage. The artifact receives zero counters and sweeps zero-value nonlands. |
| Repeated color | Two blue mana pay for X = 2. The artifact receives one counter and sweeps mana value one. |
| Mixed colors | Blue, red, and two colorless mana pay for X = 4. Two counters sweep both players' mana value two permanents. A departing Dauthi Voidwalker still exiles the opponent's matching creature and enchantment in the same event. |
| Taxed X = 0 | Damping Sphere makes the second spell cost one mana. Blue payment gives one counter while the stack still reports mana value zero. |
| Sacrifice replacement | The opposing Dauthi Voidwalker exiles the artifact as its cost is paid. The ability still sweeps mana value one using the departed object's charge count. |

XMage's unchanged `NightSideCMCTest` Explosives case passed. Its Delver
transforms during upkeep and dies to a one-charge sweep. Rust reproduced
that interaction in both seats, with a prepared main phase as its
starting point. The pinned Forge search found the card in two Affinity
deck lists used for AI deck classification. Those references do not
exercise its rules.
[Original test inventory and results](raw.tar.gz) ·
[Rust Session cases](../../../../crates/mtg-runner/src/session/engineered_explosives_tests.rs)

## Session, replay, and desktop forms

An unspent red mana stays in the pool while one blue mana gives one
counter. Stifle stops the sweep after the sacrifice is paid. Counterbalance
can counter the artifact using its stack mana value, and Null Rod
prevents activation. The core tests verify direct entry without charge
counters, a later change to the source's charge count, a tapped source,
the same physical card returning with a fresh identity, and the survival
of current lands and indestructible permanents. The development bot
uses its default X = 0 and pays for the activation when it can sweep
more opposing permanents than friendly ones. It clears an opposing token
and passes when the sweep would be empty.
[Session cases](../../../../crates/mtg-runner/src/session/engineered_explosives_tests.rs) ·
[Core edge case](../../../../crates/mtg-core/src/game/sacrifice/tests.rs)

Invalid payment, duplicate mana use, another sacrifice choice, and stale
or wrong-seat requests leave the game unchanged. Two runs reproduced all
22 recordings and 12 Rust projections byte for byte. Both replay CLIs
verified the recordings and rejected edits to the paid X and sacrifice
choice. Across 172 checked perspectives, the ordinary desktop view
exposed choices and decision actions only to their actor and excluded
the other seat's hidden objects.
[Replay verification and logs](raw.tar.gz)

All 41 desktop forms passed. The new paired test stages colored mana for
X, confirms payment, and stages the two-mana self-sacrifice through
the ordinary controls. It uses an in-memory egui harness and
application-local AccessKit events. Host display and session variables
were cleared. The native runs used isolated source and dependency
copies and headless JVMs. Cargo and Maven used the same exclusive lock in
the Git common directory.
[Desktop form](../../../../crates/mtg-desktop/tests/decision_forms.rs) ·
[Focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Validation receipt](receipt.json)

## A01 coverage

Compared with `cb4bf8ec`, the selected registry rises from 115 to 116 of
745 identities and the number of definition-complete variants rises from
126 to 127 of 1,595. Eighty-two frozen variants use the card in their
sideboards. One copy closes the final definition gap for Izzet Delver
variant `e99b622644ee…`. The headless development worker validated
that exact card pool in both deck slots and reached its first human
decision. The fixture uses the registered front-face name for Tamiyo.
The frozen play-admission field remains false.
[Frozen roster audit](identity-a01.json) ·
[Development fixture and worker output](raw.tar.gz)

The S02 freeze, all 846 generated C03 files, the accepted P02B catalogue
digests, and 94 historical source bindings verified. Both historical A01
gap-audit hashes are unchanged. The local C03 and A01 acceptance records
remain open for independent whole-card adjudication, live desktop
acceptance, production admission, and full-roster sideboarding,
worker-count parity, and campaign resume.
[Validation receipt](receipt.json) ·
[C03 card ticket](../../../../tickets/parallel-implementation/selected/card-95fd897e-9086-42c4-8e0d-61bb02333c5f.md)

The authored matrix leaves casts under free-play permissions and
permanent-spell copying outside the comparison coverage. The bot's
default X choice also leaves color planning for positive-charge sweeps
outside this validation.

## Reproduction

Use implementation commit `2da5357f`. The reference runner reads the
pinned repositories, Maven, and offline dependencies from the primary
checkout's `.tmp` by default. The historical C03 and coverage verifiers
also read the primary checkout's archived artifacts and reference trees
via worktree-local links. The raw archive contains the CLI verification
script and logs for both the initial harness attempts and corrected
runs.
[Reference pins](../../../../data/reference-engines.json) ·
[Native runner](../../../../tools/engineered-explosives/run-native.sh) ·
[Raw evidence](raw.tar.gz)

```bash
run=$(mktemp -d /tmp/ee.XXXXXX)
mkdir "$run"/{recordings,projection,runtime,config,cache,data,tmp}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/tmp"
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
EXPLOSIVES_RECORDINGS="$run/recordings" EXPLOSIVES_PROJECTIONS="$run/projection" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib engineered_explosives
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
EXPLOSIVES_NATIVE_SCRATCH="$run" tools/engineered-explosives/run-native.sh forge "$run/forge"
EXPLOSIVES_NATIVE_SCRATCH="$run" tools/engineered-explosives/run-native.sh xmage "$run/xmage"
python3 tools/engineered-explosives/compare.py fixtures/engineered-explosives/windows.json \
  "$run/projection" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/engineered-explosives/audit.py "$run/identity-a01.json"
```
