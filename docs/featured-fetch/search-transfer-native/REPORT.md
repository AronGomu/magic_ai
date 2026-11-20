# M05 and Q02 transferred fetch search

Archive Keeper transfers the private search decision to the opponent.
Archive Aperture limits the original searcher to four cards. The
[project-authored transfer fixture](../../../fixtures/featured-fetch/search-transfer.json)
uses the [finite-window libraries](../../../fixtures/featured-fetch/search-window.json)
and the ordinary Bloodstained Mire, Flooded Strand, Misty Rainforest, Polluted
Delta and Scalding Tarn abilities. Keeper carries only a search-control effect.
This isolates choice control from Opposition Agent's separate exile effect.
The [frozen rules](../../../data/rules/MagicCompRules-20261106.txt) cover
failure to find a card with a stated quality in a hidden zone (701.23b),
shuffling (701.24), and the distinction between controlling a player and
controlling that player's objects (724.3–5).

| Branch | Decision offered to the opponent | Resolution in all three engines |
| --- | --- | --- |
| Choose | Volcanic Island at position four | The land enters untapped, owned and controlled by the original searcher. All six remaining library cards shuffle. |
| Decline | The same Volcanic Island | No land enters. All seven cards shuffle. |
| Deep-only | Four nonlands with eligible lands below them | The candidate list is empty. No land enters. All eight cards shuffle. |

The activation checkpoints capture one life paid, the fetch in the original
owner's graveyard, and the stack ability under the original searcher's control.
The shuffle uses zero-valued bounded draws. The first remaining card rotates to
the bottom past the unsearched cards. The opponent's library order stays the
same. Native traces record the chooser payload, the pre-shuffle library and
the shuffle recipient. Rust exposes eligible cards in the actor's resolution
prompt. It verifies both seats, rejects submissions from the original searcher
and picks below the window or from the other library without mutation, and
verifies all thirty serialized recordings.

All 15 scenarios agreed on the chooser, ability controller, eligible cards,
selection or decline, land ownership and control, and final library orders.
Both native suites passed 15 tests. The 20 focused Rust tests and strict
scoped Clippy passed. The [receipt](receipt.json) records the frozen pins,
raw comparison and failed setup attempts. The existing unrestricted and
prohibited receipts reverified, and the updated finite-window Rust test
reproduced its historical comparison byte for byte.

## Native entry points

XMage uses `CardTestPlayerBase` and the stock
`YouControlYourOpponentsWhileSearchingReplacementEffect`. Aperture limits the
native search event. The test records the actual callbacks on both scripted
players and runs the engine's seeded shuffle.
XMage asks the original searcher to order the two search-event replacements.
It then asks the opponent to continue after the temporary control change and
sends that opponent the private search payload.

Forge uses `AITest`, the stock `ControlOpponentsSearchingLibrary` static ability
parameter and the `LimitSearchLibrary` keyword. The game creates the opponent's
temporary controller through Forge's lobby factory. The adapter scripts the
choice returned by the native callback and records the receiving controller
separately from the in-game player passed as `decider`. The engine resolves its
ordinary stack item and emits the shuffle event. The harness counts the draws.
Forge asks the opponent to confirm cancellation when a legal land was offered.
It skips that confirmation in the deep-only branch. Rust accepts one explicit
decline decision. The comparator retains these callback sequences along with
the native role labels and reveal payloads.

Both native implementations can temporarily control the searching player.
Rust transfers the individual typed decision. These fixtures exercise only
fetch decisions, with no cards in hand or cards playable while searching.
Search-then-top, named multi-zone search, competing transfer sources, broader
client visibility, and the applicable upstream original cases retain their
own verification requirements. This comparison supplies bounded mechanic
evidence for M05 and Q02 and grants no card, matchup or original-case credit.

## Reproduction

Run from the repository root with the local pinned reference clones and Maven
toolchain. The [focus policy](../../TEST_FOCUS_POLICY.md) applies. The native
runner uses fresh archives, private offline Maven caches and JVM homes, and
`java.awt.headless=true`. Both paths remove the host display and session
endpoints. The builds use the common Git lock and require no graphical
workspace or desktop input.

```bash
out=$(mktemp -d)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"

tools/featured-fetch/run-native.sh --transfer "$out/xmage" xmage
tools/featured-fetch/run-native.sh --transfer "$out/forge" forge

mkdir "$out/rust" "$out/cargo-home"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$out/cargo-home/"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target" \
    CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
    MAGIC_AI_FETCH_TRANSFER_EVIDENCE="$out/rust" \
    flock -x "$lock" cargo test --locked --offline \
        -p mtg-runner --test featured_fetch -p mtg-replay --test m05_mechanics

python3 tools/featured-fetch/compare-transfer.py "$out/rust" "$out/xmage" "$out/forge"
```
