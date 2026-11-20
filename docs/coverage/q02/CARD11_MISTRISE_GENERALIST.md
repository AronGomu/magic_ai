# CARD11 Mistrise Village in Generalist play

The Generalist can use the registered Village ability before a mana-funded
creature or untargeted spell cast from hand with mana value two or more. It
considers protection in its own main phase with an empty stack, when the
opponent has cards in hand and a public sign of available blue mana. That
signal can be blue mana in the pool or an untapped public mana source. The
same public position produces the same decision and work count whether the
opponent holds Force of Negation and Ponder or two Mountains.
[Generalist selection](../../../crates/mtg-policy/src/generalist.rs)

The runner selects the ordinary cast first. It queries the actor's legal
activation and the cast's current mana cost, then uses the staged payment
preview to find enough mana for both. The preview excludes the activating
Village from its own funding. The plan uses only nondamaging tap mana
abilities, pays the fixed activation cost, and floats the mana for the cast
in the same phase. The Generalist passes with its protection ability on top
of the stack and goes back to ordinary cast selection after resolution. An
existing next-spell grant or turn-wide protection makes another activation
redundant. When the combined plan is unavailable, the ordinary decision
still applies, including using the Village for blue mana if needed.
[Funding](../../../crates/mtg-runner/src/funding.rs)

The optional search uses half the remaining decision budget and considers
up to two sources in engine order. It reuses the staged search limits of
24 previews per source and eight mana activations per plan. The public
blue-mana signal is a heuristic. Free counters outside that signal,
targeted and modal casts, and protection outside the Generalist's main
phase are outside this slice. An opponent response can change the follow-up
and the Generalist makes its next choice from the resulting legal prompts.
The Village is exercised through the opt-in development definitions.
Qualification and manual host acceptance remain open.
[Registered definition](../../../crates/mtg-cards/src/mistrise_companions.rs) · [Remaining gates](COUNTERS.md#remaining-gates)

## Validation

The four focused tests passed on base `cca4e4a7`. Both seat orders cover
staged and pooled activation, rejection of self-funding, the ordinary
fallback when extra blue mana is missing, and passing through a pending
activation when another spell or Village is available. The contested case
commits Force of Negation's pitch payment and a legal target. The protected
stack object survives and Narset resolves.
[Focused tests](../../../crates/mtg-runner/tests/mistrise_generalist.rs)

Two ordinary seed-17 Session runs produced byte-identical three-game match
recordings. Each seat activated the Village twice and followed each
activation with a protected cast in the same main phase. Seat One protected
two Bear Cubs and Seat Two protected two Grizzly Bears. The serialized match
verified with the opt-in definitions. Its SHA-256 is
`55caf824d147cfd226d26621e2c02f35094ec340e6ffee823c8b9c54bee0dd14`.

The original Rust regression batch passed 455 tests, with eight ignored by
default. Its ten Mistrise recordings match the archive byte-for-byte, and
the standalone verifier passed on the archived files. The existing XMage
and Rust receipts remain preserved. The workspace all-targets check with
app-local forms enabled, strict Clippy for the policy and runner crates,
and formatting and whitespace checks passed.
[Original-case receipt](card11-mistrise-receipt.json)

All checks ran headless. The Cargo builds and tests used the Git-common
serial build lock. The test environment removed the display sockets, X
authority, session bus and host runtime directory. Game input used in-process
actions and form checks used app-local input. The host workspace and focus
were untouched.
[Test focus policy](../../TEST_FOCUS_POLICY.md)

```sh
out=$(mktemp -d)
lock="$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock"
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
export CARGO_TARGET_DIR="$PWD/target"
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
export CARD11_MISTRISE_GENERALIST_RECORDING="$out/match.json"
flock -x "$lock" cargo test --locked --offline -j 1 -p mtg-runner \
    --test mistrise_generalist -- --test-threads=1
tools/card11/run-mistrise-rust.sh "$out/originals"
mkdir "$out/archived"
tar -xzf docs/coverage/q02/card11-mistrise-raw/rust-recordings.tar.gz -C "$out/archived"
diff -r "$out/archived" "$out/originals/recordings"
for recording in "$out/archived"/*.json; do
    "$CARGO_TARGET_DIR/debug/examples/verify_card11_mistrise" "$recording"
done
flock -x "$lock" cargo clippy --locked --offline -j 1 -p mtg-policy -p mtg-runner \
    --all-targets -- -D warnings
```
