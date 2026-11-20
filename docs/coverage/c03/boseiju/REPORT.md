# Boseiju, Who Endures validation

The controlled turn catalogue implements both abilities for the
[selected Boseiju ticket](../../../../tickets/parallel-implementation/selected/card-bf1341dd-41a3-49f6-87ec-63170dde4324.md).
Whole-card, deck and A01 campaign qualification remain open.

## Oracle and rules

The pinned normal face is a colorless Legendary Land with green color identity.
Ordinary land play enters untapped, and the printed tap ability adds one green
mana without using the stack. The land play, legend rule and mana paths are
shared with the existing land definitions.

Channel is an ability word under CR 207.2c. The printed ability requires
priority, Boseiju in its owner's hand, and a legal opponent-controlled artifact,
enchantment, or nonbasic land target. CR 602.2 and 601.2f lock the cost before
mana abilities can change the battlefield. Each currently controlled legendary
creature reduces the generic component by one. The remaining green symbol must
be paid, and the chosen copy of Boseiju is discarded through the zone-cost and
replacement path. The activated ability has its own stack identity. An illegal
sole target on resolution prevents the entire effect under CR 608.2b.

The target's controller gets the search offer after the destroy instruction.
Indestructible and other supported destruction replacements can preserve the
target without suppressing the offer. Acceptance opens a private library
window. CR 205.4c and 305.6 distinguish the Basic supertype from the five basic
land types, so Volcanic Island can be found and Wasteland cannot. CR 701.23
allows a qualified search to fail to find. An accepted search shuffles that
player's library whether it found a card or failed to find. A decline consumes
no shuffle. Any chosen land goes through normal battlefield entry and its
printed entry behavior. The shared engine waits until the ability finishes
before giving players priority or stacking its entry triggers.

Both clauses use the same printed face. The Channel stack ability is the
sole generated object in scope. The instructions sequence discard,
destruction, entry and shuffle as separate events. The frozen row binds
these clauses to the reviewed family rules. See the
[frozen C03 row](../backlog.json) and
[Wizards' Channel release notes](https://magic.wizards.com/en/news/feature/kamigawa-neon-dynasty-release-notes-2022-02-09).

## Evidence

The three authored native windows exercise the printed Boseiju definition in
Forge and XMage. Rust repeats each window with the two seats swapped and
compares the role-relative traces. The comparison checks legal targets, actual
mana paid, discard destination, the separate stack ability, the search choice
and visible library window, shuffle count, entry under the correct controller,
and final zones. Exact library order and random consumption are verified on
Rust's explicit tape. Both engines agree with Rust in all three windows.
[Authored windows](../../../../fixtures/boseiju/channel.json) ·
[Comparison](comparison.json)

| Window | What it exercises |
| --- | --- |
| Full cost, find a dual | Pay two mana, destroy Wasteland, and put an untapped Volcanic Island onto the battlefield. |
| One legend, decline | Pay one green, destroy Torpor Orb, and decline before seeing the library. |
| Two legends, find nothing | Pay one green, discard into exile under the opposing Leyline of the Void, destroy that enchantment, and shuffle after a search that finds no card. |

The additional Rust Session paths exercise normal land play and green mana,
staged off-turn bot activation, invalid and stale inputs, Stifle, a departed
target, a discount that remains locked when mana funding sacrifices the
counted creature, indestructible, colorless source protection, active search
prohibition, and a limited search that puts Thundering Falls onto the
battlefield tapped. The recording verifier re-executes both seat observations
and rejects a missing private search prompt. Illegal inputs preserve the
snapshot and both Session frames.
[Session scenarios](../../../../crates/mtg-runner/src/session/boseiju_tests.rs)

Five focused tests produced 20 successful seat-specific recordings. All 13
offscreen decision-form tests passed, including Channel target selection,
staged payment, the search opt-in, and the private candidate list. Formatting,
Clippy with warnings denied, and the 13 C03 generator tests passed.

All eight registration tests passed. The targeted runner sweep passed 40
tests, including fetch and ability-copy regressions. Seven historical
catalogue hash assertions failed with the same observed and expected hashes
as a fresh run at base `38b9f763`. Their historical expectations remain
in the tests and the matching failures are recorded in the receipt.

The receipt pins the source tree, Oracle extract, rules, native revisions,
tools and compiled test binaries. The raw archive preserves the recordings,
native traces, original test reports and failed attempts.
[Receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Upstream cases

| Pinned original | Disposition |
| --- | --- |
| Forge `FlatMonteCarloActivatedAbilityTest#aChannelAbilityIsDiscoveredAsRemoval` | Run as an unchanged native discovery test. The ordinary Rust bot activation is covered by its authored off-turn case. |
| Forge `AiReportScenarioTest#aiBehavesAsReported`, issue `5935` | Run as an unchanged native AI-policy probe with the original approximate-fidelity label. The uncontrolled AI scoring and its Sol Ring setup are outside the normalized trace comparison. |
| Forge tests with Boseiju in a deck list | Deck, combo and simulation scenarios incidentally include the card. They supply no isolated Boseiju assertion. Full-roster and matchup work remains with A01. |
| XMage pinned test tree | The Boseiju-named original, `cards.watchers.BoseijuTest`, covers Boseiju, Who Shelters All. The authored adapter exercises the printed Who Endures class. |

## Preserved attempts

- The first Forge adapter used reference equality for the shuffle event's
  player view. The rerun matched the engine's player IDs. The first XMage
  adapter used language and library features newer than the harness's Java 8
  target. The rerun used Java 8 syntax and collection factories.
- The first workspace run used a long temporary path and repeatedly exceeded
  the desktop worker's Unix-domain socket path limit. It was stopped and
  restarted with a short, isolated temporary directory. The initial GUI lint
  run found the missing Channel field in the live replay initializer. The
  tested source adds that initializer.
- The short-path workspace sweep passed the desktop worker tests, B01 Izzet
  both-seat exports, live tests and M01 worker regression. It stopped during
  M02 to release the shared lock for the native run and targeted regressions.
- C03 verification initially parsed the earlier CARD11 receipt link as an
  A01 dependency. A heading now places both receipt links in the authored
  validation section. The earlier receipt text, generated blocks and
  selected-card tickets retain their original bytes.

## Reproduce

Run from the repository root. The Rust tests use an isolated temporary
directory. The egui forms run in memory with application-local AccessKit
events. The native runners build exported reference archives offline with
headless AWT, isolated Maven caches and Java homes, and scripted engine
choices. All rendering and input stay in the test processes. The Git-common
BUILD lock serializes Rust and native builds.

```bash
run=$(mktemp -d /tmp/boseiju-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/recordings" "$run/rust"
export BOSEIJU_RECORDINGS="$run/recordings" BOSEIJU_PROJECTIONS="$run/rust"
export TMPDIR="$run" CARGO_TARGET_DIR="$run/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR

flock -x "$lock" cargo test --locked --offline -j 1 -p mtg-runner --lib boseiju
flock -x "$lock" cargo test --locked --offline -j 1 -p mtg-desktop --features gui-tests --test decision_forms
tools/boseiju/run-native.sh forge "$run/forge"
tools/boseiju/run-native.sh xmage "$run/xmage"
python3 tools/boseiju/compare.py fixtures/boseiju/channel.json "$run/rust" \
  "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
python3 tools/generate_c03_backlog.py --verify
```

## Remaining gates

- P03 and the card owner still need a live worker-to-desktop Boseiju play
  session for each seat. Offscreen form tests and headless Session replay cover
  their respective decision boundaries.
- The card owner and relevant mechanics owners still need reviewed native
  evidence for dynamic control and type changes, ward and regeneration,
  interacting replacement choices, search-prohibition and chooser-transfer
  effects, ability copying, and typed-land entry variations. Cost increases to
  activated abilities and other unsupported corpus interactions remain family
  gates.
- A01 and the deck owners still need reviewed admission, representative
  full matches and sideboarding, plus paired-seat, worker-count and resumed
  campaign equivalence. The selected ticket's other dependency gates remain
  open, including the broader R01 discrepancies and independent integration
  review.
