# Meltdown validation

The controlled turn registry includes Meltdown. Its receipt covers the
printed cast and mass destruction in prepared games. Whole-card, deck
admission, and A01 campaign qualification remain open.
[Selected card ticket](../../../../tickets/parallel-implementation/selected/card-8fd85a54-f0c7-4e9f-a4b4-b9b513b98d95.md)

## Printed clause and rules

The frozen row has one red sorcery face with cost `{X}{R}`, mana value 1
outside the stack, and one instruction, “Destroy each artifact with mana value
X or less.” The row has empty keyword, alternate face, semantic object, and
deck-limit exception inventories. Meltdown produces no permanent or token
of its own and has no modes, targets, or additional printed costs.
[Frozen C03 row](../backlog.json)

- Normal sorcery timing requires the active player's main phase, priority,
  and an empty stack. The cast announces a single value for X, then applies
  increases and reductions before funding. Casting without paying the mana
  cost forces X to zero and still pays applicable increases. On the stack
  the mana value is one plus the announced X. A spell copy inherits X, and
  a card copy offered as a cast makes a fresh announcement. CR 107.3,
  117.1a, 202.3e, 307.1, 601.2b and 601.2f–h, 707.10, and 707.12.
- Resolution finds current artifacts across the entire battlefield and uses
  their current mana values, including copiable values. The instruction
  applies once to the resulting set. Targeting restrictions have no role
  in the selection. Indestructible prevents destruction, regeneration
  can replace it, and zone replacements apply to the simultaneous event.
  Tokens cease to exist in their destination zone during the following
  state-based actions. CR 115.1a, 202.3, 400.7, 608.2h, 614.6, 701.8,
  702.12, 704.5d–e, and 707.2.
  [Pinned Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt)

## Native comparisons

The four authored windows ran with each seat as the caster in Rust, Forge,
and XMage. The 16 role-relative comparisons match on announced X, stack
mana value, target count, mana paid, and public zones at each included
checkpoint. In the copy window they also match on the copy's controller and
X, and on the separate copy and original resolutions.
[Authored windows](../../../../fixtures/meltdown/windows.json) · [Comparison](comparison.json)

| Window | Observed outcome |
| --- | --- |
| Zero | One red mana casts Meltdown at X=0. Mishra's Bauble, Vault of Whispers, Ornithopter, and two Servo tokens leave the battlefield. Torpor Orb and the nonartifact lands survive. Tokens cease to exist. |
| Reduced | Goblin Electromancer lets X=3 cost three mana. Basalt Monolith and Tormod's Crypt are destroyed. Darksteel Myr survives through indestructible and Thran Dynamo through mana value 4. Meltdown's stack mana value is 4. |
| Stack copy | The opponent's Twincast creates an untargeted copy with X=2. Its resolution destroys eligible artifacts on both sides. The original keeps X=2 and later resolves with the remaining battlefield intact. |
| Simultaneous | Mycosynth Lattice makes Rest in Peace and the lands artifacts. At X=6 Rest in Peace exiles itself and every other departing permanent, including Lattice. Meltdown then goes to its owner's graveyard. |

The Forge and XMage adapters use the unmodified native card definitions at the
pinned revisions. The Rust companion fixtures reproduce the clauses and
characteristics involved in these windows. The projection covers the
Electromancer reduction for the Meltdown cast, Lattice's battlefield artifact
effect, the Vault's battlefield types, and the token and copy actions. Native
reproduction uses staged test choices. The phase boundary and preexisting zones
come from prepared games in all three engines.

The pinned test trees contain no direct Meltdown name match under Forge's
`src/test` paths or XMage's `Mage.Tests`. The archive preserves both searches.
The authored native windows provide the comparisons above.

## Host and replay evidence

In both seats the human Session advertises an ordinary untargeted cast and
asks for X before opening the payment form. Queries leave both observations
unchanged. The Session rejects a guessed hidden identity and an absent
identity alike. It also rejects stale revisions, the wrong actor, a missing
X announcement, a targeted cast request, X greater than zero on a free
cast, and invalid allocations after staged mana activation. The last check
proves that taps and sacrifices roll back.

Both seats observe X and the correct mana value on the stack while each
opponent hand and both library contents remain private. The 16 Session
recordings replay from their prepared setups with an empty random tape and
verify every canonical checkpoint. An additional audit checked privacy across
all 248 observations. Tampering with the cast decision's X fails verification.
The in-memory desktop form chooses X=2 and reaches the ordinary funding query
in both seats.

The additional Rust windows cover gaining and losing artifact type in
response, a newly entered permanent becoming a lower-mana-value artifact
copy, a paying sacrifice that removes its own spell tax after the tax is
locked, the cast mana value enabling Up the Beanstalk, and a free card copy
at X=0 with an additional mana tax. The generalist bot takes the least
mana-value threshold that reaches a destructible opposing artifact in the
tested setup and funds X=2 through the ordinary staged route in both seats.
[Session tests](../../../../crates/mtg-runner/src/session/meltdown_tests.rs) · [Desktop form tests](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Validation and retained attempts

The focused sweep passed 468 Rust tests across the library, registration,
integration, and headless form suites. Formatting and Clippy with warnings
denied passed. C03 reproduced all 846 generated files and passed its 13
tests. The generated A01 block and the selected Meltdown ticket match their
base bytes.

The [receipt](receipt.json) binds the implementation source tree, Rust
toolchain and test binaries, Oracle and rules files, input windows, native
source archives, and native adapter classes. [Raw evidence](raw.tar.gz)
contains the recordings, projections, commands, logs, and retained attempts.

- The first focused Rust build used the map's extension method through a
  read-only definitions dereference. Using the registry's disjoint extension
  method fixed the build. A later focused attempt used a characteristics-only
  fixture for Vault of Whispers. The setup now uses a supported land and a
  battlefield artifact type effect.
- The first XMage build rejected the adapter's Java `var` declarations under
  its Java 8 source level. The final adapter uses explicit types.
- An XMage rerun spent the Mountain on Servo Exhibition in one seat and
  left Meltdown without red mana. Both adapters now use the two Plains
  explicitly for Servo Exhibition. The failed run and its seven completed
  projections are archived.
- The aggregate workspace attempt found the live registry count needed its
  Meltdown increment. It was stopped during the long B01 worker exercise
  to release the common BUILD lock, before completing the workspace sweep.
  Focused verification includes the corrected registry assertion.
- Seven old runner catalogue hash tests disagree with their historical
  expectations on the base revision and the implementation revision.
  Removing the two newest card definitions in a probe still left the
  Bowmasters projection discrepant. The frozen values and old receipts
  remain intact.
- The first C03 check ran before this report was saved and found the pending
  A01 link. The retry passed after the report was present.

## Reproduce

Run in a clean checkout. Rust uses an isolated worktree-local Cargo target.
The desktop check uses in-memory egui events. Native tests use headless
AWT, temporary source archives, an offline Maven cache, and isolated Java
profiles. The commands unset session display and input endpoints and take
the common Git serial BUILD lock for each build.

```bash
run=$(mktemp -d /tmp/meltdown-evidence.XXXXXX)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"
mkdir "$run/rust" "$run/recordings"
export MELTDOWN_PROJECTIONS="$run/rust" MELTDOWN_RECORDINGS="$run/recordings"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR

flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-runner --lib meltdown
flock -x "$lock" cargo test --locked --offline -j 2 -p mtg-desktop --features gui-tests --test decision_forms
tools/meltdown/run-native.sh forge "$run/forge"
tools/meltdown/run-native.sh xmage "$run/xmage"
python3 tools/meltdown/compare.py fixtures/meltdown/windows.json \
  "$run/rust" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
```

## Remaining gates

Independent integration review and broader selected-pool interactions are
pending, including native comparisons for the authored Rust-only response,
permission, and locked-cost windows. This receipt exercises the live form
in an offscreen harness and the headless Session in both seats. P03 still
needs a live worker-to-desktop session with Meltdown for each seat. A01
still needs deck admission, representative complete matches, sideboarding,
worker-count parity, and resumed campaigns.
