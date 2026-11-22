# Shoot the Sheriff validation

Shoot the Sheriff is registered as a black `{1}{B}` instant that destroys one
target non-outlaw creature. Target selection and resolution use the same
current battlefield characteristics. Any Assassin, Mercenary, Pirate, Rogue
or Warlock subtype makes the creature an outlaw under CR 700.12. The spell
uses the shared staged mana, targeting and destruction paths.
[Frozen card owner](../../../../tickets/parallel-implementation/selected/card-2038138e-2e52-41e4-90fc-443fa054c5c0.md) ·
[Definition](../../../../crates/mtg-cards/src/interaction_family.rs) ·
[Pinned Oracle and rules audit](identity-a01.json)

The frozen source has one face and one spell instruction with a single
required target. The parenthetical explains the subtype predicate. Printed
keywords, alternative costs, modes, library instructions and generated objects
are inapplicable to the card. The shared rules handle targeting restrictions,
indestructible, regeneration and graveyard replacement. The cases below
directly exercise indestructible and Voidwalker replacement.
[Comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Targeting and resolution](../../../../crates/mtg-core/src/game.rs) ·
[Destruction](../../../../crates/mtg-core/src/game/destruction.rs)

## Paired rules and native comparisons

Both seats in seven authored windows matched the pinned Forge and XMage
engines at all compared checkpoints. The projection records both candidate
sets, the paid spell and target controller, the state after any response,
and final battlefield presence, outlaw subtypes, zones and life.

| Window | Outcome |
| --- | --- |
| Ordinary cast | A creature on either side is eligible. The caster spends one black and one blue mana and destroys their own Grizzly Bears. |
| Ability loss | Unable to Scream suppresses Dauthi Voidwalker's abilities. Its Rogue subtype still excludes it. Child of Night is legal and is destroyed. |
| Subtype loss | Nameless Inversion removes Witch of the Moors' creature subtypes while leaving it a creature. Sheriff can then target and destroy it. |
| Subtype gain | Wings of Velis Vel gives the targeted Bears all creature types in response. The recheck disallows the target, and the Bears remain in play. |
| Lost target | Swords to Plowshares exiles the target while Sheriff is on the stack. Sheriff leaves the stack while the other eligible creature survives. |
| Graveyard replacement | Dauthi Voidwalker exiles both the destroyed Bears and Sheriff with one void counter each. |
| Outlaw and indestructible | Each of the five outlaw subtypes and a changeling makes its bearer ineligible. Darksteel Gargoyle remains eligible and survives destruction. |

Three windows use Rust test definitions for the characteristics and
effects consumed by these interactions. The native adapters use the complete
cards. The packaged Session cases also show an uncrewed Unlicensed Hearse
excluded from the prompt and the same permanent eligible once Crew resolves.
[Scenario inputs](../../../../fixtures/shoot-the-sheriff/windows.json) ·
[Session cases](../../../../crates/mtg-runner/src/session/shoot_the_sheriff_tests.rs) ·
[Native comparison](comparison.json)

The pinned Forge test census found no direct test references to the card and
found 146 deck-list occurrences. The two applicable XMage originals passed
unchanged, `ShiftingWoodlandTest#test_Copy_StopOnLTB` and
`test_Copy_StopOnLTB_DeathTrigger`. They cast Sheriff against the copied
Grizzly Bears or Anodet Lurker and check the departing land's identity and
the copied creature's death trigger. Shifting Woodland and Anodet Lurker
still require registry support for those exact cases in the Rust Session.
[Reference pins](../../../../data/reference-engines.json) ·
[Native source census, original tests and logs](raw.tar.gz)

The archive includes intermediate adapter failures. Forge preserves its
timestamp for a card moving from hand to stack, and Novice Occultist is a Wizard
at both native pins. The XMage projection reads effective subtype membership
through `hasSubtype`, including its all-creature-types representation.
Forge's preliminary subtype-loss fixture left the target's Champion leave
ability on the stack after Sheriff had resolved. The final fixture uses
Witch of the Moors to isolate the subtype rule. Both pinned engines were
compiled from unmodified source archives.
[Preliminary and final logs](raw.tar.gz)

## Session replay and preservation

Two runs produced 20 byte-identical recordings with 124 checkpoints and
14 byte-identical native projections. The tests verify both players' views,
hidden hand and library identities, unchanged state after illegal submissions,
and the funded bot cast. When the only opponent creature is an outlaw, the
bot completes its ordinary mana actions and passes. The stock-catalogue
recordings also passed both headless CLI readers at 172 player perspectives and
14 inspector frames. Both readers reject corrupt payment, an outlaw target, and
tampering with the second player's observation.
[Validation receipt](receipt.json) ·
[Recordings and CLI results](raw.tar.gz)

The workspace library run passed 629 tests with eight ignored. The card and
replay suites passed 258 tests, the historical catalogue suite passed 27,
and the headless replay and in-memory desktop form suites passed 11 and 43.
Formatting and workspace Clippy with warnings denied passed. The archive
retains the preliminary command with the retired desktop test target name
alongside the passing run of the current target.

The S02 freeze and all 846 generated C03 files verified against their pinned
inputs. The historical catalogue suite retained its prior hashes. The earlier
A01 gap audits and 94 historical source bindings verified independently.
[Build and preservation logs](raw.tar.gz)

## Frozen roster and remaining acceptance

The compiled catalogue adds one of the 745 selected identities at `ce7ebc5c`,
from 123 to 124. Both copies of Sheriff are in frozen sideboards. The 60+15
Dimir Tempo variant `6413a026…` (source list 8028807) has a single Sheriff and
three Barrowgoyfs in its sideboard. Its only missing definition after this
change is Barrowgoyf. Projecting both registrations raises the number of
definition-complete variants from 129 to 130 of 1,595. The second affected
variant would still lack five definitions.
[Per-variant compiled catalogue audit](identity-a01.json) ·
[Frozen source inventory](../../../../data/corpus/goldfish/inventory.json)

The standalone live guards count 170 compiled turn definitions and 167
source-scanned names. Adding the companion registration projects 171 and
168 respectively. The integrated head requires a fresh check of both guards.
[Compiled catalogue guard](../../../../crates/mtg-cards/tests/family_registration.rs) ·
[Source catalogue guard](../../../../tools/test_coverage_index.py)

Independent whole-card review, acceptance through a user-driven desktop
session, and the exact Rust Shifting Woodland interaction remain open.
Production deck admission and complete A01 campaigns still need the
integrated catalogue, paired full matches, sideboard choices, worker-count
parity and resumed-trace equivalence.
[C03 card acceptance](../../../../tickets/parallel-implementation/selected/card-2038138e-2e52-41e4-90fc-443fa054c5c0.md) ·
[A01 campaign acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the validation source commit in the receipt. Every build used the
Git-common serial lock. The native runner stages disposable Git archives
and offline Maven caches. Session and CLI checks used private XDG paths and
cleared host display, compositor and session bus variables. The desktop form
checks used in-memory egui and application-local input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Toolchain, source and build receipt](receipt.json)

```bash
run=$(mktemp -d /var/tmp/shoot-the-sheriff.XXXXXX)
mkdir "$run"/{recordings,fixture-recordings,rust,config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config"
export XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data"
export TMPDIR="$run/tmp" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
SHERIFF_RECORDINGS="$run/recordings" SHERIFF_FIXTURE_RECORDINGS="$run/fixture-recordings" \
  SHERIFF_PROJECTIONS="$run/rust" SHERIFF_CATALOGUE="$run/catalogue.json" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib shoot_the_sheriff
flock -x "$lock" cargo build --locked --offline -p mtg-runner -p mtg-desktop --bin mtg-runner --bin mtg-desktop
python3 tools/shoot-the-sheriff/verify-replays.py "$run"
tools/shoot-the-sheriff/run-native.sh forge "$run/forge"
tools/shoot-the-sheriff/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/shoot-the-sheriff/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/shoot-the-sheriff/audit.py "$run/catalogue.json" "$run/identity-a01.json"
```
