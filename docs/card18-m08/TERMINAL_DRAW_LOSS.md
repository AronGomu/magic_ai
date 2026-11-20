# Mishra’s Bauble terminal draw loss

The controlled setup reproduces the existing two-Bauble regression. The
first player starts turn one’s precombat main phase with two untapped
Mishra’s Baubles and one Island in their library. The opponent’s library
is empty. The controller activates and resolves each Bauble in turn,
targeting the opponent both times. The three engines ran the same setup
with the controller in each physical seat. [Fixture](../../fixtures/card18-m08/terminal-draw-loss.json), [existing regression](../../crates/mtg-cards/tests/bauble.rs).

| Checkpoint | Evidence in both seat orientations |
| --- | --- |
| Each activation | The activated ability targets the opponent. Its source is already sacrificed when priority is available. Each empty look resolves and preserves both players’ hands and libraries. |
| Opponent’s first upkeep of turn two | The nonactive Bauble controller receives both distinct draws in the ordering choice. The submitted bottom-to-top order is first activation, then second activation. The two draws have no targets. |
| First draw resolves | The second-activated Bauble draws Island. The controller has an empty library and one Island in hand. One trigger remains, both players are still in the game at 20 life, and the active opponent and controller each get priority again in that order. |
| Second draw resolves | The first-activated Bauble attempts the empty draw. The stack is empty when the controller loses in the same upkeep. The opponent wins before either player receives priority again or reaches the draw step. |

Numbering follows activation order and stays tied to the distinct source
objects when the abilities trigger and resolve. The comparison checks
each seat’s life, hand, ordered library, battlefield and tapped state,
graveyard, exile and both priority passes for each draw. All seven
checkpoints through the first draw agree across Rust, Forge and XMage.
Immediately after the second resolution and before the loss, both native
engines still show Island in the losing player’s hand and both Baubles in
their graveyard. Rust applies the post-resolution state-based check in the
same action as the final pass. Its last live priority window and terminal
snapshot carry those same zones. [Exact comparison](../../fixtures/card18-m08/terminal-draw-loss-comparison.json).

## Rules disposition

Each resolved activation creates its own delayed trigger, retaining the
source and controller. Both trigger for the opponent’s upkeep. The
controller chooses their order before the active player gets priority.
Successive passes resolve the top ability, then priority returns to the
active player. Drawing the last card succeeds. The later failed draw
causes a loss at the state-based check after that ability finishes
resolving. [Pinned rules, CR 117.3b–5, 121.4, 405.2, 503.1a, 603.3b, 603.7a–b, 603.7e, 608.2n, and 704.3–5b](../../data/rules/MagicCompRules-20261106.txt).

At the terminal checkpoint Rust and Forge retain Island in the loser’s
hand and both Baubles in their graveyard. XMage records the failed draw
and the loss before `PlayerImpl.leave` clears the losing player’s hand,
library and graveyard. The library was already empty. The exact terminal
differences in both seats are the missing Island and two missing Baubles
in XMage. The stack, winner, turn, active seat, upkeep ordinal, and all
other projected fields agree. CR 104.1 and 104.2a end this duel as soon as
the remaining player wins. CR 104.5 and 800.1/800.4a describe player
departure and the rules for a continuing multiplayer game. The comparison
requires exact pre-loss play and preserves the differing post-duel
containers under the existing R01 disposition. [Pinned rules](../../data/rules/MagicCompRules-20261106.txt), [R01 disposition](../r01/IMPLEMENTATION.md).

## Evidence and reproduction

| Engine | Controller in seat One | Controller in seat Two |
| --- | --- | --- |
| Rust | [Projection](terminal-draw-loss-raw/rust/One.json.gz), [replay](terminal-draw-loss-raw/rust/One.replay.json.gz) | [Projection](terminal-draw-loss-raw/rust/Two.json.gz), [replay](terminal-draw-loss-raw/rust/Two.replay.json.gz) |
| Forge | [Projection](terminal-draw-loss-raw/forge/One.json.gz) | [Projection](terminal-draw-loss-raw/forge/Two.json.gz) |
| XMage | [Projection](terminal-draw-loss-raw/xmage/One.json.gz) | [Projection](terminal-draw-loss-raw/xmage/Two.json.gz) |

Both Rust recordings contain 24 submitted decisions and 25 checkpoints
with both permitted seat views. The trigger-order prompt is at checkpoint
19, the two stacked triggers at 20, the successful draw at 22 and the
loss at 24. The standalone runner verifies both recordings against the
registered definition set. The state inspector used for the projections
can read the ordered libraries. The replay observations use the regular
per-seat visibility rules.

The native harnesses use the unmodified pinned engine and card code. Forge
starts at the configured precombat main phase and runs its native priority
loop. XMage uses its scripted test player and observes the same main phase
after its first-turn setup. The adapters choose the activation targets
and order the two native triggers. Each engine resolves and applies
state-based actions through its own game loop.

From the repository root, with the pinned clones and cached Maven
dependencies in the common checkout’s `.tmp` directory:

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card18-terminal-XXXXXX")
for engine in rust forge xmage; do
  tools/card18-m08/run-terminal-draw-loss.sh "$run/$engine" "$engine"
done
python3 tools/card18-m08/compare-terminal-draw-loss.py \
  "$run/forge/traces" "$run/xmage/traces" "$run/rust/traces" "$run/comparison.json" \
  --expected fixtures/card18-m08/terminal-draw-loss-comparison.json
```

The scripts use the common Git build lock and isolated output directories.
All runs were headless and used in-process inputs. The receipt binds the
source pins, replay hashes, archived captures and validation commands.
CARD18 remains a controlled slice with its broader qualification gates
still open. [Receipt](terminal-draw-loss-receipt.json), [test focus policy](../TEST_FOCUS_POLICY.md).
