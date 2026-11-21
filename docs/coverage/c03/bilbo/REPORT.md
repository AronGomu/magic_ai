# Bilbo, Thief in the Night validation

Bilbo closes the last single-definition gap in the frozen A01 roster. The
registry covers 113 of 745 selected identities, and 125 of 1,595 variants
have every main-deck and sideboard definition. The newly complete Izzet
Delver variant has two main-deck copies of Bilbo. Its admission record
still has `play_accepted: false`. [Identity and roster audit](identity-a01.json) · [C03 ticket](../../../../tickets/parallel-implementation/selected/card-72a9a85d-7cfc-4b3c-82db-9d35be6c0982.md)

## Oracle coverage

The frozen identity is `72a9a85d-7cfc-4b3c-82db-9d35be6c0982`. Bilbo casts
for `{1}{U}` and enters as a legendary blue 2/2 Halfling Rogue. No separate
game object is part of this Oracle entry. [Frozen Oracle face and both ability hashes](identity-a01.json)

| Printed ability | Validated behavior |
| --- | --- |
| Reduce the cost of controller's spells cast from outside their hand | Apply one generic reduction to the total after increases, with the colored costs and mana value intact. The ordinary cast and Petty Theft from hand pay their full costs. Brazen Borrower from Adventure exile costs `{U}{U}`. Damping Sphere and Fire Magic exercise an increase and a selected additional cost in the same transaction. |
| May cast an artifact, instant or sorcery spell from your graveyard when Bilbo attacks | The controller chooses during resolution, with normal costs and target checks. The ability can cast a sorcery or artifact during combat and survives Bilbo's removal. Grafdigger's Cage prevents the cast. Decline leaves the card in the graveyard and closes the permission. |
| Exile an instant or sorcery cast this way if it would go to your graveyard | The replacement follows the new stack identity after Bilbo leaves. Resolving, countering or losing all legal targets can send the spell to exile. A countered artifact goes to the graveyard. Returning the spell to hand ends the replacement, and a new cast uses a fresh identity. Dauthi Voidwalker competes for the graveyard move, with a void counter only when its effect is chosen. |

A resolving Adventure cast through Bilbo offers two replacement effects.
Choosing the Adventure's rule grants permission to cast the permanent face from exile.
Choosing Bilbo's replacement, or having the Adventure countered or lose
all legal targets, exiles it without granting that permission.
[Wizards release notes](https://magic.wizards.com/en/news/feature/the-hobbit-release-notes) · [Frozen Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Gameplay and replay

Six Session tests cover both seats. They check legal offers, hidden
information in both observations, atomic rejection of invalid decisions,
ordinary casting and staging, bot selection with and without funding, and
replacement choices. The rules CLI and headless desktop replay verified
all 34 recordings and rejected an edited cast decision. The replay
displayed the cast choice only to its actor. A separate run reproduced
all 34 recordings and the 22 shared native projections byte for byte.
[Session tests](../../../../crates/mtg-runner/src/session/bilbo_tests.rs) · [Raw evidence](raw.tar.gz)

All 39 application-local egui forms passed. The Bilbo exercise selects
Petty Theft and its target, stages an Island, submits the cast and applies
the Adventure replacement in both seats. The harness used an in-process
egui context and AccessKit test events. Display and session variables
were cleared and the runtime directory was isolated. [Form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Pinned references

Forge matched all 22 authored windows. XMage matched 16. In the other
six, XMage filtered Brazen Borrower out by its graveyard card types before
it could consider Petty Theft. All six traces are retained. Forge and Rust
cast the Adventure in those windows, consistent with Wizards' ruling.
[Comparison](comparison.json) · [Pinned XMage card code](https://github.com/magefree/mage/blob/688ee53a9a2dc4646bf0588cd900f2ab91ca45e8/Mage.Sets/src/mage/cards/b/BilboThiefInTheNight.java) · [Wizards release notes](https://magic.wizards.com/en/news/feature/the-hobbit-release-notes)

The XMage pin also passed 36 unchanged tests from `AdventureCardsTest`
and `CostReduceTest`. The original-test inventory found six Forge
decklist references across two Monte Carlo suites. They exercise deck
classification and match simulation and contain no Bilbo-specific
mechanics assertions. No original Bilbo test was found in XMage.
[Reference pins](../../../../data/reference-engines.json) · [Original-test lookup, reports and source hashes](raw.tar.gz)

## Preservation and remaining qualification

The S02 freeze verified. The C03 generator reproduced all 846 files
in the primary checkout, where the historical artifact links resolve.
Both archived A01 gap audits match their prior hashes. The Rust
catalogue tests still compare the original P02B hashes after removing
Bilbo from the historical projection. [Validation receipt](receipt.json)

The workspace library suite passed 588 tests. Nine catalogue tests and
26 targeted runner integration tests passed. Formatting and strict
all-feature workspace Clippy passed. The broader default sweep reached
and passed the headless B01 worker test, followed by the desktop live and
M01 tests on continuation. The timed-out sweeps and the scope of the
completed tests are recorded in the archive. [Validation receipt](receipt.json)

- Independent whole-card review and adjudication of the six pinned XMage
  Adventure discrepancies remain open.
- The cross-engine comparisons cover the 22 authored combat windows.
  Wider combinations of alternate casting costs, copied abilities and
  competing effects still need qualification.
- Live graphical acceptance, production admission and A01 full-roster
  matches and resumable campaigns remain open.

## Reproduction

Run Cargo and both pinned Maven builds with the Git-common
`magic-ai-serial-build.lock`. The archive contains the executed Rust
scripts and the logs from both successful and failed attempts. The
native runner copies pinned sources and Maven dependencies to isolated
scratch before attaching the test adapter. [Native runner](../../../../tools/bilbo/run-native.sh) · [Receipt](receipt.json)

```bash
run=$(mktemp -d /dev/shm/bilbo.XXXXXX)
mkdir -p "$run"/{tmp,rust,recordings,config,cache,data,runtime}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/tmp"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export XDG_CONFIG_HOME="$run/config" XDG_CACHE_HOME="$run/cache"
export XDG_DATA_HOME="$run/data" XDG_RUNTIME_DIR="$run/runtime"
BILBO_PROJECTIONS="$run/rust" BILBO_RECORDINGS="$run/recordings" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib bilbo_
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
tools/bilbo/run-native.sh forge "$run/forge"
tools/bilbo/run-native.sh xmage "$run/xmage"
python3 tools/bilbo/compare.py fixtures/bilbo/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/bilbo/audit.py "$run/identity-a01.json"
```
