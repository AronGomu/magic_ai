# Brainstorm and Ponder with Flooded Strand

The five cases exercise the registered Brainstorm, Ponder and Flooded Strand
through cast, activation, priority and resolution. Rust runs each case from
both seats. Pinned XMage and Forge run the same cases with seat One as caster.
All 39 compared boundaries per seat orientation agree across the engines.
The [fixture](../../fixtures/card04-card22/fetch-interference.json),
[compared checkpoints](../../fixtures/card04-card22/fetch-interference-traces.json)
and [receipt](fetch-interference-receipt.json) record this bounded Q02 slice.

| Case | Compared result | Bounded random outcomes |
| --- | --- | --- |
| Flooded Strand in response to Brainstorm | Strand finds Volcanic Island. Brainstorm draws Unholy Heat, Force of Will, and Thundering Falls from the shuffled library. Its whole-hand choice puts Daze above the drawn Unholy Heat. | Fetch 4 |
| Flooded Strand after Brainstorm | Brainstorm puts Daze over Unholy Heat. Strand declines to find despite two legal lands. The shuffle moves Daze to the bottom and Unholy Heat to the top. | Fetch 4 |
| Flooded Strand in response to Ponder | Strand declines to find and shuffles. Ponder looks at Unholy Heat, Force of Will, and Volcanic Island, moves Volcanic Island to the top, keeps the order, and draws it. | Fetch 5, Ponder 0 |
| Flooded Strand after Ponder keeps | Ponder draws Force of Will and leaves Unholy Heat over Lightning Bolt. Strand declines to find, then shuffles Lightning Bolt to the top and Unholy Heat to the bottom. | Ponder 0, fetch 4 |
| Flooded Strand after Ponder shuffles | Ponder accepts the shuffle and draws Unholy Heat from the shuffled top. Strand then finds Volcanic Island and shuffles the remainder with a separate tape segment. | Ponder 5, fetch 3 |

The captures compare the ordered stack at cast, activation, and each
resolution boundary, as well as life, library order, hand, battlefield and
graveyard. Activation immediately pays one life and sacrifices the source.
The search always offers Thundering Falls and Volcanic Island. When chosen,
Volcanic Island enters untapped before the remaining cards shuffle.
A decline keeps both lands in the library. Brainstorm's
initial put-back candidates, Ponder's initial look window, and the later
shuffle confirmation match at the corresponding resolution decisions.
The rules basis is 117.2e, 117.3b–c, 117.4, 117.7, 121.2,
401.4, 701.23a–b and 701.24a in the [pinned rules](../../data/rules/MagicCompRules-20261106.txt).

## Parity and private decisions

- Rust checks the actual eligible object IDs, including the fresh identities
  of cards moved between zones. It rejects a foreign eligible land, a
  nonmatching land, a battlefield ID, foreign and duplicate ordering IDs,
  a fourth Ponder card, choices from the wrong seat, and priority actions
  submitted during resolution. The in-resolution activation probe covers
  the cases where Flooded Strand is still untapped and available afterward.
  Each rejection preserves the snapshot and random cursor.
- Substituting hidden hand and library cards in either seat preserves the
  other seat's permitted view at every action. At all 26 search, order or
  shuffle prompts, substituting the noncaster's hidden cards preserves the
  caster's prompt, Generalist decision and remaining work budget. Only the
  caster can query the resolution prompt.
- Each Rust action checks the exact newly consumed tape segment. An
  otherwise valid tape that runs out on the last swap rolls back the whole
  response, including any land entry. The Ponder continuation can still
  decline the shuffle after that failure. Rust derives the shuffled Ponder
  library from the actual drawn card and the remaining ordered library
  because shuffle and draw finish within one action.
- Forge records its native shuffle input and output and checks the random
  call count. XMage checks the position of its native random stream
  immediately after each shuffle with a test-only probe. Both use locally
  seeded Java streams to produce the fixture's bounded swap indices.
  Rust consumes those outcome indices directly.
- All 106 Rust checkpoints match the independently executed rules recordings
  for the snapshot hash, both seat observations, and the priority and
  resolution prompts. All ten recordings verify after JSON round-trip and
  through `mtg-runner rules-verify`. The repeated run produces identical
  recordings and checkpoint projections.
  Editing the recorded search candidates or the tape invalidates replay.
  The full inspection traces and rules exports contain private data and
  are evidence artifacts. The tested game and policy views use their normal
  visibility contracts. [Rust test](../../crates/mtg-runner/tests/cantrip_fetch.rs).

Forge's headless fixture drives the native spell and ability stack and
supplies answers through its controller callbacks. XMage's scripted players
use the native priority loop. Forge collects Brainstorm's selections and
then orders them, while XMage makes the put-backs one at a time in reverse
order. The comparison records the first offered whole-hand set and the
resulting order and zones. Ponder uses native look or reorder callbacks and
the separate shuffle decision in both engines. Forge also asks for explicit
confirmation when the player declines to find a card with legal candidates
available. Its adapter accepts that confirmation as part of the decline.

## Remaining gates

- **CARD04** still needs a reviewed translation or applicability disposition
  for XMage's `MiracleTest#testMiracleWillWorkFromHand` and the other
  [Q01 originals](../coverage/q01/CARDS.md#card04--brainstorm).
  Forge parity for the earlier joined
  Brainstorm–Ponder–Bauble cases remains open. The previous XMage comparison
  ends at Bauble's look, with its delayed draw firing and timing outside that
  comparison.
- **CARD22** still needs a reviewed translation or applicability disposition
  for XMage's `GiftTest#testLongRiversPull` and the other
  [Q01 originals](../coverage/q01/CARDS.md#card22--ponder).
  The joined Bauble comparison gap above applies here too.
- **Both** still need production catalog admission for the exact featured
  60+15 pools, qualified seat-paired Session play and replay, worker/resume
  parity, catalog-gated client export and reopen, actual human client
  acceptance under the [focus policy](../TEST_FOCUS_POLICY.md), and
  independent review. Q02 M3 remains pending.

The [earlier validation](VALIDATION.md), [short-library continuations](CONTINUATIONS.md),
and [R01 terminal disposition](../r01/IMPLEMENTATION.md) retain their
original evidence. CARD04 and CARD22 remain at bounded evidence.

## Reproduction

Run from the repository root with the pinned reference clones and offline
Maven dependencies in the common checkout's `.tmp` directory. The native
driver uses a fresh source archive, offline Maven cache and JVM home for
each engine, then verifies every archived regular file. Rust runs with an
isolated Cargo registry and target. All builds take the common Git BUILD
lock. No graphical display or desktop input is used.

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card04-card22-fetch-XXXXXX")
tools/card04-card22/run-fetch-interference.sh "$run/native" xmage forge
mkdir "$run/cargo-home" "$run/rust"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$run/cargo-home/"
build_lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target"
export MAGIC_CANTRIP_FETCH_OUTPUT="$run/rust" MAGIC_CANTRIP_FETCH_NATIVE="$run/native"
flock "$build_lock" cargo test --locked --offline -j 1 -p mtg-runner \
  --test cantrip_fetch --test cantrips --test private_library --test featured_fetch
flock "$build_lock" cargo build --locked --offline -j 1 -p mtg-runner
for replay in "$run"/rust/*.replay.json; do
  "$run/target/debug/mtg-runner" rules-verify "$replay"
done
```
