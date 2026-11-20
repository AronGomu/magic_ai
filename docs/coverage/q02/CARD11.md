# CARD11 Force of Negation on the opponent's turn

Both [authored cases](../../../fixtures/card11/negation-windows.json) start in
the first main phase of Lightning Bolt's controller. Force of Negation's
caster has Ponder and Mountain in hand and controls two untapped Islands and
an untapped Mountain. The active player has Brainstorm in hand. The cast
choices include the printed {1}{U}{U} cost and the pitch alternative. Ponder
is the only eligible pitch card, and Lightning Bolt is the only legal target
in this stack position.

| Case | Cost committed when Negation is cast | After Negation resolves | After the stack clears |
| --- | --- | --- | --- |
| Opponent's turn, printed mana | The two Islands and Mountain tap and pay {U}{U}{R}. Ponder stays in hand. | Negation goes to its owner's graveyard and counters Bolt, sending it to exile. | Both players remain at 20 life. |
| Opponent's turn, protected pitch | Ponder moves from hand to exile with a new zone identity. The lands stay untapped and the caster spends zero mana and zero life. | Negation goes to its owner's graveyard. The same Bolt stays on the stack and Ponder stays exiled. | Bolt deals 3 to Negation's caster and goes to its owner's graveyard. |

In the protected case, Bolt's controller resolves Veil of Summer while Bolt
is on the stack, before Negation is cast. The fixed library card stays in the
library because the opponent has yet to cast a blue or black spell. Veil's
counter prohibition applies to Bolt, which remains a legal target.

## Decision and replay evidence

The [Rust Session fixture](../../../crates/mtg-runner/src/session/q02_negation_windows.rs)
submits each branch with Negation in each seat and checks both permitted
observations. It captures the ordinary cast prompt and a staged payment
preview that projects {U}{U}{R} from an empty mana pool while the pitch option
is available. The previews leave the rules snapshot and Session frames
intact. The fixture rejects pitching Negation itself, pitching Mountain,
pitching the opposing player's Brainstorm, casting without funding, and
allocating three blue when the staged sources produce two blue and one red.
It also rejects wrong-seat submissions and a repeated submission with a
stale revision. Each rejection preserves the snapshot, both frames and the
revision. Both observers see the committed public zone and tap changes.

Each Session log checks both live observations at every checkpoint against
deterministic re-execution through a terminal game result. All four recordings
also passed the separately built runner's `rules-verify` under schema 59.
The test run passed 63 Rust tests, including the historical Negation fixtures,
the registered card and copy tests, and the M02 and M06 replay regressions.

The [XMage adapter](../../../tools/card11/xmage/MagicAiNegationWindowsTest.java)
captures the native cost menu, the hand-exile candidates at announcement,
and the stack target choices. The
[Forge adapter](../../../tools/card11/forge/MagicAiNegationWindowsTest.java)
checks both payable spell abilities, the native exile cost and chooser, and
the stack target validator. Both query the counter prohibition and use their
native cast, payment and resolution paths. Each executes a single seat order
and verifies the pitched card's zone change in that engine's identity model.
Both native engines and both Rust seat orders agree at every compared
checkpoint, from legal choices and cost commitment through Negation resolving
and the stack clearing. The [comparison](card11-comparison.json) orders the
players as `[Bolt controller, Negation caster]`.

## Reproduction

The [receipt](card11-receipt.json) binds the pinned Forge and XMage revisions,
the source archives, card definitions, Oracle and rules snapshots, adapter
classes, native JUnit results, and Rust build and recording hashes. Raw
recordings, prompts, projections and logs are in `artifacts/q02-card11-r0S5Zf`
in the shared project root.

```sh
out=$(mktemp -d)
tools/card11/run.sh rust "$out/rust"
tools/card11/run.sh xmage "$out/xmage"
tools/card11/run.sh forge "$out/forge"
python3 tools/card11/compare.py "$out/rust" "$out/xmage" "$out/forge" "$out/comparison"
```

The suites use isolated offline build trees and acquire and release the
Git-common `magic-ai-serial-build.lock`. Display and Wayland sockets, X
authority, the host runtime directory and the session bus are unset. Native
Java runs use headless AWT. Scripted choices are in-process and use no desktop
workspace or input. [Test focus policy](../../TEST_FOCUS_POLICY.md).

Whole-card qualification and the remaining CARD11 cases are tracked in the
[counterspell ledger](COUNTERS.md#remaining-gates).
