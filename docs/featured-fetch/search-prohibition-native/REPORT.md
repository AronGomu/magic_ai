# Q02 and M05 forbidden fetch comparison

Fresh headless runs compared five blocked activations and one reopening after
removal on Rust and the [pinned XMage and Forge revisions](../../../data/reference-engines.json).
The [comparison](comparison.json) contains observed checkpoints and native
callback details for each case. The [receipt](receipt.json) binds those results
to inputs, executables, run logs and replay recordings.

| Cases | Shared observations |
| --- | --- |
| Bloodstained Mire, Flooded Strand, Misty Rainforest, Polluted Delta and Scalding Tarn with Silt Archive Gate in play | The fetch moves to the graveyard at activation, its controller pays one life, and one ability remains on the stack. Resolution offers no private cards or land choice, puts no land onto the battlefield and shuffles the complete six-card library once. The opponent's library still contains its original card. |
| Flooded Strand with Unseal the Archive cast in response | The remover goes onto the stack above the paid fetch and destroys the Gate. The pending fetch offers Island, Thundering Falls and Volcanic Island from its controller's library. The scripted choice puts Volcanic Island onto the battlefield untapped, and the remaining five cards shuffle once. The fetch and remover are in their controller’s graveyard, and the Gate is in its owner’s graveyard. |

The [original Gate and remover overlay](../../../fixtures/featured-fetch/prohibition.json)
uses the historical [featured fetch input](../../../fixtures/featured-fetch/search.json)
for the five actual fetch abilities and the shuffled library. Native adapters
register test-only cards using each engine's extension mechanism and exercise
stock fetch activation, search, stack resolution and shuffle. Forge additionally
asserts the fetch tap event before resolution. The all-zero bounded draws give
the same predictable rotation in each engine. Exact library order is inspected
inside the headless harness and kept out of the player-visible views.

XMage cancels the search event before calling its library-target chooser.
Forge invokes its change-zone controller once in every blocked case with an
empty candidate list and no delayed reveal. Its search counter stays at zero.
The pinned human controller's empty-list branch returns before opening a dialog
when no delayed reveal exists. That last observation comes from source
inspection in `PlayerControllerHuman.chooseSingleEntityForEffect`. The run
uses Forge's headless AI controller. The reopened branch reaches the chooser
in both engines and carries the delayed reveal in Forge. Rust has no pending
resolution prompt for either seat when blocked and rejects injected choices
without mutation. It serializes and verifies each recording.

The fresh native comparison uses one acting seat, one Gate, and one removal
response. Existing Rust coverage exercises both seats, and tests ability loss
and controller change before resolution. Search replacements, whole-card
qualification and the qualified matchup campaign retain their existing open
status. The original featured-fetch fixtures, adapters and evidence are
preserved. The original comparator still accepts all ten historical cases.

## Reproduction

Run from this repository using the project-local Maven toolchain, cache and
reference clones. The scripts use the common Git BUILD lock, extract fresh
archives at the pins and copy the Maven cache into isolated build directories.
Set up a private Cargo cache and target for Rust as shown below. Neither path
uses a host display, workspace or input.

```bash
out=$(mktemp -d)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"

tools/featured-fetch/run-native.sh --prohibition "$out/xmage" xmage
tools/featured-fetch/run-native.sh --prohibition "$out/forge" forge

mkdir "$out/rust" "$out/cargo-home"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$out/cargo-home/"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target" \
    CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
    MAGIC_AI_FORBIDDEN_FETCH_EVIDENCE="$out/rust" \
    flock -x "$lock" cargo test --locked --offline \
        -p mtg-runner --test featured_fetch -p mtg-replay --test m05_mechanics

python3 tools/featured-fetch/compare-prohibition.py "$out/rust" "$out/xmage" "$out/forge"
```
