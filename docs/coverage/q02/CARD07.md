# CARD07 Daze costs, targets and resolution windows

The [case matrix](../../../fixtures/card07/daze-windows.json) drives six
project-original cases through the Rust Session and the pinned XMage and Forge
engines. The Rust cases reverse the seats and compare both permitted
perspectives. The native cases use one seat order. Each starts in the first
main phase with the required permanents on the battlefield, including the dual
land to be returned. The XMage harness sets the prepared dual untapped before
the first main-phase decision. Its battlefield setup otherwise applies Falls'
entry tap. The later tap for {U} uses the native mana ability.

| Case | Daze returns | Window after Daze is cast | Bolt outcome |
| --- | --- | --- | --- |
| Volcanic paid | Tapped Volcanic Island | Bolt's controller activates Island and pays {1} | Survives Daze and deals 3 |
| Falls declined | Tapped Thundering Falls | Bolt's controller declines {1} with Island available | Countered by Daze |
| Protected paid | Tapped Thundering Falls | Veil resolves. Bolt's controller still activates Island and pays {1} | Survives Daze and deals 3 |
| Protected declined | Tapped Volcanic Island | Veil resolves. Bolt's controller declines {1} with Island available | Survives the counter attempt and deals 3 |
| Lost target | Tapped Thundering Falls | Counterspell removes Bolt. Daze has no live target and offers no tax | Countered by Counterspell |
| Countered Daze | Tapped Volcanic Island | Counterspell removes Daze. No tax is offered | Resolves and deals 3 |

In each case the Daze caster taps the dual for {U} before returning it. The
mana stays in the caster's pool through the compared checkpoints, and the
land acquires a new zone identity in its owner's hand. The land stays there
if Daze loses its target or is countered. In the Veil cases, the targeted spell
acquires protection after Daze is cast. Veil draws the fixed Ponder because
the opponent cast a blue spell. The payer starts the tax window with an empty
pool and an untapped Island. Payment taps that Island and spends the mana in
the resolution window, while decline leaves the Island untapped.

## Validated choices and comparison

- The [Rust Session fixture](../../../crates/mtg-runner/src/session/q02_daze_windows.rs)
  rejects the caster's Mountain and the opponent's Island as return costs.
  At the tax window it rejects a submission by the wrong player, an unfunded
  payment, an invalid allocation after proposed mana activation, and an
  activation of the other player's Mountain. Each rejection preserves the
  full rules snapshot, both Session frames and the revision. The opponent
  cannot see the newly returned object's private hand identity, and only the
  acting player sees the pending decision.
- The [XMage adapter](../../../tools/card07/xmage/MagicAiDazeWindowsTest.java)
  invokes the Daze cost's native target validator and checks the exact singleton
  candidate. The [Forge adapter](../../../tools/card07/forge/MagicAiDazeWindowsTest.java)
  checks the native payable count and the cost chooser's selected land.
  Both compare the before/after projection around these read-only checks. Their
  resolution callbacks capture the assigned payer, target, {1} and protection
  status. The native payment paths and later board state establish the tap
  and spend. The rejected raw submissions are exercised through Rust Session.
- The [comparison](card07-comparison.json) records checkpoint projections for
  the stack, life, hands, graveyards, battlefield tap state and blue mana, plus
  return eligibility, hand identity change and the tax callback. Seat-relative
  values use the order `[Bolt controller, Daze caster]`. The
  [receipt](card07-receipt.json) binds the pins, adapter and fixture sources,
  JUnit results, logs, Oracle and rules snapshots, and all 12 Rust recordings.
  Rust seals and re-executes each game and the separately built runner verifies
  each recording.

## Reproduction

The committed receipt points to the raw native logs, JUnit XML, projections
and Rust recordings in the primary checkout's `artifacts` directory. The
commands below require the pinned source mirrors, Maven toolchain and populated
offline caches used by the repository's other native runs.

```sh
out=$(mktemp -d)
tools/card07/run-rust.sh "$out/rust"
tools/card07/run-native.sh xmage "$out/xmage"
tools/card07/run-native.sh forge "$out/forge"
python3 tools/card07/compare.py "$out/rust" "$out/xmage" "$out/forge" "$out/comparison"
```

The Rust and Maven builds run with the shared Git-common
`magic-ai-serial-build.lock`. Each uses an isolated build tree and cache.
Display and Wayland sockets, X authority, the host runtime directory and the
session bus are unset. Java runs in headless mode. The tests open no workspace
and send no desktop input. [Test focus policy](../../TEST_FOCUS_POLICY.md).

## Consign and printed-cost comparisons

A headless Session replay in each seat puts Torpor Orb on the stack, then
casts Daze targeting Orb by returning Volcanic Island. Consign's cast prompt
offers Orb and excludes the blue Daze. A staged submission targeting Daze
is rejected atomically. Consign legally counters Orb, and Daze resolves
without a tax prompt. The returned land remains in its owner's hand.
Both recordings passed standalone `rules-verify` and are retained with the
focused test log in `artifacts/q02-daze-consign-SNNkAN/`.

The [gate cases](../../../fixtures/card07/daze-gates.json) rerun this
sequence in both Rust seats and each pinned engine. XMage records its
native target chooser's candidates and validator result for Daze. Forge
enumerates the stack with the same spell validator used by its target
chooser. The projection captures the stack colors, selected target, stack
after Consign resolves and absence of a Daze tax window. Consign is cast
with zero Replicate payments.

The printed-cost case starts with Lightning Bolt on the stack and an
untapped Island and Mountain controlled by Daze's caster. The ordinary Rust
Session previews {1}{U} with {U} and {R} available from the proposed
activations. The preview, unfunded cast and invalid allocation leave both
Session frames, the revision and full rules snapshot intact. XMage selects
the normal-cost option and records the locked cost at its mana callback.
Forge selects the base spell ability and records its cost before the native
payment. Both native casts start with the lands untapped and use their
payment engine to activate the lands and spend the mana during casting.
The after-cast projection and recorded spend show the tapped Island stays
on the battlefield. The Bolt controller declines {1} with an untapped Island
available, and Bolt goes to the graveyard without dealing damage.

The [gate comparison](card07-gates-comparison.json) records the checkpoints
and decision projections for both Rust seat orders, XMage and Forge. Both
cases agree on all compared rules behavior. The exact difference at
`/stack_colors/Torpor Orb` is `""` in Rust and XMage and `"C"` in Forge.
Forge's `ColorSet.C` exposes a colorless marker when iterated. All three
engines treat Orb as colorless and give Consign the same target list.
The comparison retains the raw difference and Forge's projection.

The [gate receipt](card07-gates-receipt.json) binds both native runs
(two tests each), 35 Rust tests and all four standalone-verified Rust
recordings with the live Session cast and funding prompts. Paired values
use the order `[initial spell controller, Daze caster]`. The gates compare
native legal choices and committed casts. The Rust fixture also submits
rejected actions and checks rollback.

The default suite also reran all six original cases on both pinned engines
and verified their 12 Rust recordings. Its comparison reproduced the
original JSON byte for byte. The rerun logs and receipt are in
`artifacts/q02-card07-gates-n6II2X/regression/`.

The gate suite uses the same display isolation and shared serial build
lock. Reproduce the two comparisons with fresh output paths.

```sh
unset DISPLAY WAYLAND_DISPLAY WAYLAND_SOCKET XAUTHORITY DBUS_SESSION_BUS_ADDRESS XDG_RUNTIME_DIR
out=$(mktemp -d)
tools/card07/run-rust.sh "$out/rust" gates
tools/card07/run-native.sh xmage "$out/xmage" gates
tools/card07/run-native.sh forge "$out/forge" gates
python3 tools/card07/compare.py --suite gates "$out/rust" "$out/xmage" "$out/forge" "$out/comparison"
```

## Remaining CARD07 evidence

The land cases begin with each land under its owner's control. Controller
and owner divergence, return and mana triggers, replacement continuations
and broader native legal-choice comparisons still need their own cases.
The Forge lethal-burn strategy original, opening-hand candidates and
qualified host evidence remain in the [counterspell ledger](COUNTERS.md).
