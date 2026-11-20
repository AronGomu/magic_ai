# Mishra’s Bauble redirected draw loss

The activator starts turn one’s first main phase with two Mishra’s Baubles
and an empty library. The opponent controls Notion Thief and has a one-card
library containing Mountain. Each side controls Orcish Bowmasters. Rust,
Forge and XMage ran the same setup with the activator in each physical
seat. Each engine applies the printed effects in its own game loop.
[Fixture](../../fixtures/card18-m08/redirect-empty-destination.json).

| Window | Result in both seat orientations |
| --- | --- |
| First main phase | Each Bauble is sacrificed before priority. Its controller privately looks at the opponent’s Mountain, which stays on top. Each resolved look schedules a separate draw for the next turn’s upkeep. |
| Opponent’s turn-two upkeep | The activator puts the two untargeted draws on the stack in activation order. The second activation’s draw resolves first. |
| Last successful draw | Notion Thief’s controller draws Mountain in place of the Bauble activator. Their library becomes empty. The activator’s Bowmasters targets the actual drawer and resolves above the remaining Bauble trigger. It deals 1 damage, taking that player to 19, and creates a 1/1 Orc Army under the activator’s control. |
| Failed draw | Thief’s controller also receives the first Bauble’s redirected draw and attempts it from the empty library. No card is drawn and there is no second Bowmasters trigger. The stack empties and the active player loses at the state-based check before priority. The Bauble activator wins during the same upkeep. |

All eight pre-loss priority checkpoints per seat match, including ordered
libraries and stacks, hands, life, battlefield and tapped state, graveyards,
exile and Army counters. Both native engines also capture the same state
after the final ability finishes and before the loss. Forge records a sole
Thief replacement callback for each Bauble, one successful draw for the
recipient, and that player’s `Milled` loss. XMage records both redirected
attempts and one successful draw event. Rust records the failed-draw flag
for the recipient and verifies 29 decisions and 30 checkpoints, including
both permitted views and the terminal assertion, per orientation.
[Comparison](../../fixtures/card18-m08/redirect-empty-destination-comparison.json),
[raw traces and replays](redirect-empty-destination-raw).

The only terminal difference is the losing player’s hand, at
`/points/terminal/players/Two/hand` when the activator is in One and
`/points/terminal/players/One/hand` in the mirror. Rust and Forge report
`["Mountain"]`. XMage reports `[]` after `PlayerImpl.leave` clears the
hand. Both losing creatures are still present in all three terminal
snapshots. The comparison applies R01’s disposition for post-duel
containers. The replacement can apply to an original draw from an empty
library, and the failed draw is attributed to the player who attempts the
replacement draw. [Pinned rules, CR 104.1, 104.2a, 121.4, 614.11, 704.3–5b and 800.4a](../../data/rules/MagicCompRules-20261106.txt),
[R01 disposition](../r01/IMPLEMENTATION.md).

## Reproduce

From the repository root, with the pinned reference clones and offline
Maven dependencies in the common checkout’s `.tmp` directory:

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card18-redirect-XXXXXX")
for engine in rust forge xmage; do
  tools/card18-m08/run-draw-routing.sh "$run/$engine" "$engine" --redirect-empty-destination
done
python3 tools/card18-m08/compare-redirect-empty-destination.py \
  "$run/rust/traces" "$run/forge/traces" "$run/xmage/traces" "$run/comparison.json" \
  --expected fixtures/card18-m08/redirect-empty-destination-comparison.json
```

The comparator also accepts `docs/card18-m08/redirect-empty-destination-raw/{rust,forge,xmage}`
for review without a build. Each build held `magic-ai-serial-build.lock`
in the Git common directory. Tests used in-process actions and callbacks
with display and session sockets unset and AWT headless. No desktop
workspace or host input was used. The default draw-routing run reproduced
the earlier 20-scenario comparison byte for byte. Some fresh XMage raw
callbacks enumerated the same legal player targets in a different order.
All seven earlier CARD18 comparison reports also reproduced from their
archives, and all 267 earlier fixture and evidence files matched the base
Git blobs. CARD18 remains a controlled slice.
[Validation receipt](redirect-empty-destination-receipt.json),
[test focus policy](../TEST_FOCUS_POLICY.md).
