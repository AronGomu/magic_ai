# Q02 and M05 finite fetch search comparison

The project-authored Archive Aperture fixture uses a four-card search window
against Bloodstained Mire, Flooded Strand, Misty Rainforest, Polluted Delta,
and Scalding Tarn. All fifteen cases agreed at the shared checkpoints in
fresh headless Rust, XMage and Forge runs. The fetches use their ordinary engine
implementations. Archive Aperture is an opponent-controlled enchantment
registered only in the harnesses. It bounds XMage's native search event and
uses Forge's stock top-four search keyword. The test inputs share the
[featured fetch identities and subtype predicates](../../../fixtures/featured-fetch/search.json)
and the [finite-window scenario](../../../fixtures/featured-fetch/search-window.json).

| Branch | Expected resolution | Shuffle |
| --- | --- | --- |
| Choose | Volcanic Island is eligible at position four and enters untapped. Eligible lands below it stay hidden. | All six remaining cards, five bounded draws |
| Decline | Volcanic Island is offered. The scripted player declines and places no land. | All seven cards, six bounded draws |
| Deep-only | All four visible cards are nonlands. Volcanic Island and other eligible lands below the window stay hidden, and no land enters. | All eight cards, seven bounded draws |

The shared checkpoints cover the paid activation, one ability on the stack,
candidate list, selection, entry, final life and graveyards, the exact
whole-library permutation, and the opponent's unchanged library. With all
bounded draws zero, the entire remaining library rotates left once. The top
card moves to the bottom past the unsearched cards. Forge counts its RNG calls
and emits a native shuffle event. XMage captures the pre-shuffle library and
calls its native shuffle with a seed chosen for zero draws. Rust checks its
consumed tape and the authoritative library order.

The [comparison](comparison.json) records the observed native chooser
payloads and shuffle checkpoints for all fifteen cases. Both native
choosers received exactly four cards and offered no land in deep-only
cases. XMage's scripted chooser returned false on decline. Forge's chooser
returned null, and Forge requested cancellation confirmation when Volcanic
Island was available. It skipped confirmation when the candidate list
was empty. Rust exposes eligible candidates in the acting player's prompt.
The Rust harness exercises both acting seats, rejects eligible cards below
the window and valid lands from the other library without mutation, and
verifies all thirty serialized recordings. The native runs use one acting seat. This comparison supplies
bounded mechanic evidence for the single top-four restriction. Competing
restrictions and the search-then-top and multi-zone consumers retain their
[Rust evidence](../VALIDATION.md#partial-library-search). Search controller
replacement, original-test dispositions, whole-card qualification and Q02
matchup acceptance remain open.

The [receipt](receipt.json) binds exact logs, reports, projections and
recordings to the base source, test inputs and frozen pins. Raw artifacts,
including failed setup attempts, are retained under the shared repository's
`artifacts/` directory. The unrestricted and prohibited-search comparators
also rechecked their existing artifacts. A negative comparison flagged both
an injected deep-card reveal and a changed whole-library permutation. The
focused Rust suites passed 34 tests, and formatting and strict scoped
Clippy passed. The native suites passed 15 tests each.

## Reproduction

Run from the project root with the local reference clones and Maven toolchain.
The [focus policy](../../TEST_FOCUS_POLICY.md) applies throughout. The native
runner extracts fresh sources at the frozen revisions, copies the Maven
cache into a private build directory, and gives each JVM a private user home.
The Rust run uses a separate Cargo registry and target directory. The commands
remove the host display and session endpoints, use the shared Git BUILD lock,
and exercise headless controllers without workspace changes or input
automation. They collect correctness evidence without a timing workload.

```bash
out=$(mktemp -d)
common=$(git rev-parse --path-format=absolute --git-common-dir)
lock="$common/magic-ai-serial-build.lock"

tools/featured-fetch/run-native.sh --window "$out/xmage" xmage
tools/featured-fetch/run-native.sh --window "$out/forge" forge

mkdir "$out/rust" "$out/cargo-home"
cp -a --reflink=auto "${CARGO_HOME:-$HOME/.cargo}/registry" "$out/cargo-home/"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
    -u DBUS_SESSION_BUS_ADDRESS -u XDG_RUNTIME_DIR \
    CARGO_HOME="$out/cargo-home" CARGO_TARGET_DIR="$out/target" \
    CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 \
    MAGIC_AI_FETCH_WINDOW_EVIDENCE="$out/rust" \
    flock -x "$lock" cargo test --locked --offline \
        -p mtg-runner --test featured_fetch -p mtg-replay --test m05_mechanics

python3 tools/featured-fetch/compare-window.py "$out/rust" "$out/xmage" "$out/forge"
```
