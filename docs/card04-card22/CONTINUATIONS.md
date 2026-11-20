# Brainstorm and Ponder short-library and replacement continuations

This follow-up adds nine project-authored cases to the
[Brainstorm and Ponder validation](VALIDATION.md). It uses the registered
Brainstorm and Ponder definitions in Rust, plus the unmodified card
implementations from the pinned Forge and XMage sources. Each native engine
ran the nine cases with seat One as caster. Rust ran every case with each
seat as caster and verified all 18 rules recordings after JSON round-trip.
The [build receipt](continuations-receipt.json) binds the tested source,
toolchains, fixtures, captures, and replay hashes.

## Results

| Case | Compared continuation | Outcome |
| --- | --- | --- |
| Brainstorm, empty | The single old hand card, Daze, returns to the library. | Seat Two wins after the return. |
| Brainstorm, one card | One draw joins the whole hand. Unholy Heat goes above Daze. | Seat Two wins after both returns. |
| Brainstorm, two cards | Both draws enter the hand. Daze goes above Unholy Heat, leaving Lightning Bolt and Force of Will in hand. | Seat Two wins after both returns. |
| Brainstorm, mixed replacements | Accept at library size two, decline at one, accept at zero. Unholy Heat is exiled, Lightning Bolt is drawn, then Daze goes above Lightning Bolt. | Active |
| Ponder, empty | The order window is empty. The caster declines shuffle and reaches the mandatory draw. | Seat Two wins. |
| Ponder, one card | The window contains only Lightning Bolt. The caster keeps it and draws it. | Active |
| Ponder, two cards and shuffle | Reverse the two-card window, accept shuffle, and draw the shuffled top, Lightning Bolt. | Active |
| Ponder, four cards and replacement | Order only the top three, shuffle all four, and replace the mandatory draw. The replacement exiles Lightning Bolt from the shuffled top, leaving Wasteland, Unholy Heat, then Force of Will. | Active |
| Ponder, empty shuffle and replacement | Accept a shuffle with zero swaps, then accept replacement of the mandatory draw. Both hand and library stay the same. | Active |

[Shared fixture](../../fixtures/card04-card22/short-and-replaced-draws.json),
[Forge captures](../../fixtures/card04-card22/native-continuations/forge.json),
and [XMage captures](../../fixtures/card04-card22/native-continuations/xmage.json).
The replacement source, Blind Archive, is a test enchantment that lets its
controller exile their top card instead of drawing. Forge installs an
in-memory card script using its Draw replacement and Dig action. XMage
installs a test-only Draw replacement and calls its native exile move. Rust
uses the existing optional draw replacement primitive and verifies those
recordings with the fixture definition installed. In every engine the
ordinary spells issue the draw events and continue resolution.

## Comparison boundaries

- Both engines supplied the same initial Brainstorm hand candidates and
  Ponder top windows, with comparable actor, exact library order, hand,
  graveyard and exile at the recorded decisions. Forge selects the
  Brainstorm cards and then orders the selected batch. XMage moves each
  selected card to the top immediately, so its scripted selections go in
  reverse order. Forge also issues an empty selection callback in the
  one-card hand case. The stored callbacks retain those differences.
- Forge calls the Ponder order hook for zero or one card. XMage reports
  the look and asks for an ordering selection only when there is a choice.
  Rust skips the empty order prompt and presents a singleton order when
  there is one card. All three reach the separate shuffle decision.
- The accepted shuffles use fixture swap indices. The native tests seed
  their existing random streams to reproduce those bounded indices and
  record the actual resulting library before the draw. Rust observes
  the shuffled library at the replacement prompt or reconstructs it
  from the actual drawn object and ordered remainder when the draw
  finishes in the same action.
- The four terminal cases agree on the winner. The two native engines
  capture the same zones after spell resolution and before loss, which
  match Rust's retained terminal zones. Forge also retains them after the
  loss. XMage's `PlayerImpl.leave` clears the losing seat's hand, library
  and graveyard. The new fixtures expose hand clearing when the caster
  has cards left. The test requires both the full pre-loss match and the
  exact post-loss XMage cleanup. The original [R01 disposition](../r01/IMPLEMENTATION.md)
  remains in force under rules 104.1 and 800.1/800.4a. Draws, replacement
  and the timing of the loss are covered by 121.2, 121.4, 121.6a–b,
  614.11–11a, and 704.5b.

Rust checks exact object IDs in the hand and ordered look window, including
the new identities of drawn and returned cards. It rejects a fourth library
card, an opponent hand ID, duplicate IDs, count changes, wrong actors,
priority passes, and an unrelated replacement ID without mutating state or
randomness. The truncated shuffle tape fails after two swaps and leaves
the pending shuffle usable. Changing hidden hand and library contents
in either seat leaves the other seat's permitted view unchanged. Changing
the noncaster's hidden cards also preserves the caster's prompt, Generalist
choice, and work budget. Altering the saved replacement prompt fails strict
replay verification. [Rust test](../../crates/mtg-runner/tests/common/cantrip_continuations.rs).

## Follow-up evidence and remaining gates

The [fetch comparison](FETCH_INTERFERENCE.md) covers interference around the
cantrip resolution windows. The [joined Bauble upkeep comparison](VALIDATION.md#joined-brainstorm-ponder-and-bauble-through-upkeep)
covers both keep and shuffle through the first next-turn upkeep. The
[original-case review](ORIGINAL_CASES.md) records the remaining translation
dependencies and the completed policy assertions.

Both cards still need production-admitted Session and worker/reopen evidence,
human client acceptance under the focus policy, and independent review.
CARD04 and CARD22 remain at bounded evidence and Q02 M3 remains pending.

## Accepted shuffle in a complete seeded Session

The stock featured 60+15 mirror completed all three games at seed 7 with
seat One controlled by the Generalist and seat Two scripted through the
ordinary human Session API. At game 2 decision 226 (zero-based), seat Two
accepted Ponder's shuffle and the model recorded 46 random outcomes for
that action. Both seat views matched the independent rules model throughout.
Seat Two won 2–1 and the standalone `match-verify` command accepted the
export. This is development Session evidence.

The recording and log are under
`artifacts/q02-ponder-shuffle-CdXjzU/`. The recording SHA-256 is
`bf549611e180f9b46d35a022798a8db532fc3d23a71828f3c49a5a86bd8acbb7`.

## Reproduction

Run from the repository root with the reference clones and cached Maven
dependencies in the common checkout's `.tmp` directory. The native driver
uses the common Git BUILD lock, a fresh Git archive and separate offline
Maven cache and JVM home for each engine. It verifies every archived regular
file after the build. The Rust test uses an isolated Cargo registry copy
and target directory. Both runs follow the [focus policy](../TEST_FOCUS_POLICY.md)
and avoid desktop input and windows.

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card04-card22-continuations-XXXXXX")
tools/card04-card22/run-continuations.sh "$run/native" xmage forge
mkdir "$run/cargo-home" "$run/rust"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$run/cargo-home/"
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target" \
  MAGIC_CANTRIP_OUTPUT="$run/rust" MAGIC_CANTRIP_NATIVE="$run/native" \
  flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner --test private_library
```

With the same headless environment and build lock, reproduce the Session
evidence with a new output path:

```sh
flock "$build_lock" cargo run --locked --offline -p mtg-runner \
  --example q02_torpor_orb -- "$run/ponder-shuffle.json" ponder-shuffle 7
flock "$build_lock" cargo run --locked --offline -p mtg-runner \
  -- match-verify "$run/ponder-shuffle.json"
```
