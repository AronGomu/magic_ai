# Ethereal Forager validation

Ethereal Forager is registered as a blue 3/3 Elemental Whale for `{4}{U}{U}`.
The frozen Oracle identity is `a3f3a5b5-b931-4961-828c-501a33e5a0a0`.
[Oracle object hash, three clause IDs, and pinned rules](identity-a01.json) · [C03 card ticket](../../../../tickets/parallel-implementation/selected/card-a3f3a5b5-b931-4961-828c-501a33e5a0a0.md)

| Oracle clause | Behavior exercised |
| --- | --- |
| Delve | Ordinary casting pays the locked generic portion with zero, some, or all four graveyard cards. The two blue symbols require mana. The Session rejects duplicate, over-cap, wrong-zone, wrong-owner, and unknown IDs and insufficient blue payment without changing state. A countered Forager keeps the delve costs paid in exile. |
| Flying | The 3/3 entrant has flying. In the ordinary blockers decision, Grizzly Bears cannot block it and Gilded Drake can. The cast-turn attack is illegal. |
| Optional return when this creature attacks | Declaration stacks an untargeted ability, including when exile contains zero eligible cards. During resolution the controller may choose one linked instant or sorcery still in exile. The chosen card goes to its owner's hand with a fresh ID. An unrelated exiled Ponder, linked lands, and the creature face of an Adventure are excluded. Torpor Orb leaves the attack trigger in place. |

The resolving spell's paid exile IDs become associated with the new permanent.
Returning or re-exiling one of those cards gives it a new identity and clears
that association. A bounced Forager's pending trigger still resolves. Recasting
Forager gets fresh links. A control change preserves the links and gives the
new controller the choice. A copied attack trigger retains the original link
and observes changes in exile when it resolves. A permanent copy effect starts with
its own link. The ordinary zone-move
procedure also applies exile-to-hand replacements. The Oracle face lists no
separate tokens, meld objects, or deck-limit exceptions.
[Core edge cases](../../../../crates/mtg-core/src/game/delve/tests.rs) · [Session cases](../../../../crates/mtg-runner/src/session/ethereal_forager_tests.rs) · [Comprehensive Rules 113.7a, 400.7d/400.8, 508.1m, 607.2q/607.5, and 608.2d](../../../../data/rules/MagicCompRules-20261106.txt)

## Session, replay, and headless desktop

Four Session tests cover 18 recordings, including ordinary staged payment,
both return options, control changes, removal in response, and recasting.
The bot returns a card it owns and declines when only another player's
cards are offered. The rules CLI and the headless desktop inspector verified
every recording. The desktop replay exposed the offer only to its decision
actor. Both CLIs rejected edited decisions that selected the unrelated
exiled Ponder. A second run reproduced all 18 recordings and all 12 Rust
projections byte for byte.
[Case source](../../../../crates/mtg-runner/src/session/ethereal_forager_tests.rs) · [Recordings and CLI checks](raw.tar.gz)

All 40 desktop forms passed. The Forager form exercised choosing and
declining in both seats and omitted unrelated exile, linked lands, and
the opponent's hidden hand. The harness used an in-memory egui context
and application-local AccessKit input with host display and session
variables unset. The native JVMs ran headless. The workspace library
rerun used a short isolated socket path after the first attempt exceeded
the Unix socket path limit.
[Desktop form test](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

The workspace library suite passed 595 tests with eight ignored child
fixtures. The nine Rust catalogue tests, 17 Python coverage guards, formatting and
strict workspace Clippy passed. The S02 freeze verified and the C03
generator reproduced all 846 files. The historical A01 audit hashes
match their earlier values. Full-roster play admission, independent
whole-card adjudication, and live desktop acceptance remain open.
[Validation receipt](receipt.json)

## Pinned native comparisons

Forge matched Rust in all 12 windows. XMage matched 10. In both seats,
Forager’s ability triggered in XMage. After Lightning Bolt killed it,
XMage offered zero cards. Forge and Rust offered both linked spells
and returned the chosen Lightning Bolt to its owner. The pinned XMage
source looks up the delve payment using the card's current zone-change
counter minus one. The observed result is consistent with that lookup losing
the original stack identity when Forager leaves the battlefield. The frozen
rules preserve the triggered ability and its linked payment under 113.7a
and 607.2q. Both mismatches are retained for R01 adjudication.
[Paired traces](comparison.json) · [Reference source pins and native logs](raw.tar.gz) · [Frozen rules](../../../../data/rules/MagicCompRules-20261106.txt)

The pinned Forge test tree has zero card-specific Forager references in the
original-test search. XMage's unchanged `DelveTest` passed all four tests.
Three use Forager for manual, automatic, or AI payment. The fourth checks
canceling a Treasure Cruise delve payment. The unchanged Commander test
passed its Forager payment with a commander card. Its command-zone behavior
is bounded reference evidence for that format.
[Original test search, selectors, source hashes, and reports](raw.tar.gz)

## A01 definition coverage

Against base `a4b49809`, Forager raises the registry from 113 to 114 of 745
frozen selected identities. The number of variants with complete main-deck
and sideboard definitions stays at 125 of 1,595. The independent Steam Vents
registration would join Forager to complete one additional Izzet Delver
variant. Its main deck has two Foragers and one Steam Vents. Its frozen
admission record has `play_accepted: false`.
[Variant delta and frozen inputs](identity-a01.json)

A read-only merge check against `98b29e12`, which already integrates Steam
Vents, found a conflict in the Python catalogue test. Combining the two
registrations yields 159 names in that inventory and 162 runtime
definitions. The baseline Python membership hash still describes the 157
names before both registrations.
[Python catalogue guard](../../../../tools/test_coverage_index.py) · [Rust family guard](../../../../crates/mtg-cards/tests/family_registration.rs)

## Reproduction

Run from `f9f62c50` with the pinned checkouts, Maven and
offline dependencies under the primary checkout's `.tmp`. Use a
worktree-local scratch directory with space for both Cargo and Maven. The
native runner locks the Git common directory before building each engine.
The Cargo commands below use the same exclusive lock.
[Frozen reference revisions](../../../../data/reference-engines.json) · [Native runner](../../../../tools/ethereal-forager/run-native.sh)

```bash
mkdir -p .tmp
run=$(mktemp -d "$PWD/.tmp/forager.XXXXXX")
mkdir -p "$run"/{rust,recordings,config,cache,data,runtime}
chmod 700 "$run/runtime"
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
unset SWAYSOCK HYPRLAND_INSTANCE_SIGNATURE
export CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export XDG_CONFIG_HOME="$run/config" XDG_CACHE_HOME="$run/cache"
export XDG_DATA_HOME="$run/data" XDG_RUNTIME_DIR="$run/runtime"
FORAGER_RECORDINGS="$run/recordings" FORAGER_PROJECTIONS="$run/rust" \
  flock -x "$lock" cargo test --locked --offline -p mtg-runner --lib ethereal_forager
flock -x "$lock" cargo test --locked --offline -p mtg-core --lib delve::tests
flock -x "$lock" cargo test --locked --offline -p mtg-desktop --features gui-tests --test decision_forms
FORAGER_NATIVE_SCRATCH="$run" tools/ethereal-forager/run-native.sh forge "$run/forge"
FORAGER_NATIVE_SCRATCH="$run" tools/ethereal-forager/run-native.sh xmage "$run/xmage"
python3 tools/ethereal-forager/compare.py fixtures/ethereal-forager/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/ethereal-forager/audit.py "$run/identity-a01.json"
```
