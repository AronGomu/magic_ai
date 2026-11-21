# Brazen Borrower // Petty Theft implementation and validation

Brazen Borrower adds the 96th of 745 selected Oracle identities. Its definition
closes the last registry gap for 11 frozen variants at base `c31a67e6`, raising
the number with all main-deck and sideboard definitions from 70 to 81 of 1,595.
Ten of the 11 variants have a main-deck copy and one has a sideboard copy. The
frozen admission records still disallow production play for all 11.
[Frozen identity and variant audit](identity-a01.json)

## Card behavior

Brazen Borrower is a blue 3/1 Faerie Rogue with flash and flying for
`{1}{U}{U}`. Its blocking restriction uses the attacker's current flying
ability in the engine's shared declaration and validation path. The restriction
applies when Borrower's printed abilities are active.
[Definition](../../../../crates/mtg-cards/src/brazen_borrower_family.rs) · [Block legality](../../../../crates/mtg-core/src/game/combat.rs)

Petty Theft is a blue `{1}{U}` Instant — Adventure. The ordinary targeted
cast prompt evaluates the Adventure's stack characteristics for targeting
restrictions and spell costs. It offers any nonland permanent controlled by
the opposing player. The same predicate checks the target on resolution.
A successful resolution moves the targeted permanent to its owner's hand
and the physical Borrower card to exile under fresh zone identities.
The resolving controller may cast that exact card normally from exile,
using the creature's printed cost and flash. A failed or countered Adventure
grants no permission. A resolved spell copy also grants no permission.
[Target and resolution logic](../../../../crates/mtg-core/src/game.rs) · [Casting and funding](../../../../crates/mtg-core/src/game/casting.rs)

The exact clauses use the frozen Oracle identity
`c7b044c3-3cfa-407e-bf20-2875e8e04b7b` and Comprehensive Rules 400.3,
400.7, 509.1b, 601.2, 608.2b, 702.8, 702.9 and 716.3–4.
[Frozen C03 card](../../../../tickets/parallel-implementation/selected/card-c7b044c3-3cfa-407e-bf20-2875e8e04b7b.md) · [Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Paired Session, desktop, and replay

Eight Session windows run in both seat orders. Four isolate cast availability
by mana and target. The remaining windows cover the bounce and normal exile
cast, the target leaving before resolution, Counterspell, and an off-turn flash
cast that can block Ornithopter and cannot block Grizzly Bears. The successful
window also leaves a separately exiled copy in place and verifies that it
has no cast permission.
[Window inputs](../../../../fixtures/brazen-borrower/windows.json) · [Paired Session tests](../../../../crates/mtg-runner/src/session/brazen_borrower_tests.rs)

Additional paired Rust tests exercise a controller change and a current land
type added in response to Petty Theft, protection from instants and creatures,
and a retargeted Adventure copy. In another case Gilded Drake gives the
opponent a permanent the casting player owns. The controlled bot stages
ordinary mana, returns that permanent to its owner's hand, then flashes
Borrower from exile during the opponent's turn.
[Session decisions](../../../../crates/mtg-runner/src/session/brazen_borrower_tests.rs)

The in-memory desktop form test takes the Petty Theft option, selects the
target, stages each mana ability and confirms payment. It checks the
Adventure name at each step. Replay shows the cast prompt only to its actor,
the spell and its target on the public stack, and the permission on the new
exile identity. The returned card is present in its owner's hand view.
Two executions produced byte-identical results across 16 projections and
24 verified recordings.
[Desktop decision forms](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Replay fixture](../../../../fixtures/brazen-borrower/replay.json)

## Pinned native engines

The Forge and XMage adapters use their printed definitions. All 32 native
comparisons agree with Rust on the announced face, eligible targets,
affordability, stack characteristics, mana spent, destination, follow-up
permission and available combat blocks where applicable. The adapters
independently check the engine's zone-identity marker on the physical card
and bounce target. XMage also executes the scripted block through combat.
[Comparison](comparison.json) · [Reference revisions](../../../../data/reference-engines.json)

The Forge test inventory contains no original references by either card name.
XMage's four matching original cases in `AdventureCardsTest` pass. They check
one Island, no legal target, Adventure-only affordability, and both forms
payable. The exact test selectors, original inventory, source hashes, build
logs, projections and replay recordings are retained in the evidence archive.
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Regression checks

The engine, card, replay and policy suites passed 621 tests. The runner
library passed 117 tests and the selected runner integrations passed 20.
The desktop form and replay suites passed 36 tests. Formatting and Clippy
with warnings denied passed. The 29 Python tests, selected-pool freeze,
all 846 generated C03 files, and historical A01 and catalogue hashes
verified. The optional workspace run passed the B01 headless worker
fixture before it was stopped during the broader desktop worker tests.
[Regression logs](raw.tar.gz)

## Qualification gates

The control and type changes, stolen-owner bounce, protection and Adventure
copy cases have paired Rust evidence. Native comparisons cover the eight
authored windows above. Further interaction review, live desktop acceptance,
production admission, and A01 full-roster match, sideboarding, worker-count
and resume checks remain open.
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the implementation revision recorded in the receipt. The AccessKit tests
use a blank in-memory egui surface and application-local
clicks. The native tests use headless JVMs and isolated Java and Maven scratch
directories. The commands serialize Cargo and native Maven builds through the
Git common directory's `magic-ai-serial-build.lock`. The native runner
defaults to pinned sources and offline dependencies under the main checkout's
`.tmp` directory. Set `BORROWER_REFERENCE_DEPS` to use a different location.
[Validation receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/brazen-borrower.XXXXXX")
mkdir "$run/rust" "$run/replays"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
BORROWER_PROJECTIONS="$run/rust" BORROWER_RECORDINGS="$run/replays" \
  flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib borrower
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests \
  --test decision_forms --test replay
tools/brazen-borrower/run-native.sh forge "$run/forge"
tools/brazen-borrower/run-native.sh xmage "$run/xmage"
python tools/delver/compare.py fixtures/brazen-borrower/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python tools/brazen-borrower/audit.py "$run/identity-a01.json"
```
