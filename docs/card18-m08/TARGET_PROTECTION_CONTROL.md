# Mishra’s Bauble control and player hexproof

The three cases start in turn one’s first main phase. The active player
casts Invoke the Winds on the opponent’s Mishra’s Bauble for
{1}{U}{U}{U}{U}. The same untapped artifact stays on the battlefield
under the caster’s control and retains its owner. Its new controller
activates it targeting its owner. Both seats are legal at announcement.
At the first priority window after activation, Bauble is already in its
owner’s graveyard and the ability is on the stack under its activator’s
control. The native tap events name that activator. Each case runs with
the activator in each physical seat. [Fixture](../../fixtures/card18-m08/target-protection-control.json).

| Former owner’s response | Resolved activation | Former owner’s next upkeep |
| --- | --- | --- |
| Pass | The activator alone looks at Lightning Bolt, which stays on top of the former owner’s library. | Bauble’s untargeted trigger draws Ponder for the activator. |
| Lazotep Plating | Plating creates a 1/1 Zombie Army with hexproof and gives the former owner hexproof. The Bauble ability keeps its original target on the stack until the legality check removes it. There is no private look or delayed registration. | The upkeep stack is empty and the activator still has Ponder on top of their library. |
| Veil of Summer | Veil draws Lightning Bolt because the opponent cast blue Invoke the Winds. Its color-specific hexproof permits the colorless Bauble ability, so only the activator sees the new top card, Mountain. | Bauble’s untargeted trigger draws Ponder for the activator. |

The former owner has priority while Invoke the Winds is pending and may
still activate their own artifact at that point. Rust rejects an attempted
activation by the future controller before the transfer and rejects reuse
of the sacrificed battlefield identity. Another Bauble stays on the new
controller’s battlefield throughout. Plating removes the former owner from
that spare Bauble’s offered targets. Rust rejects a submission of that
target without altering the snapshot, either seat view, or random tape.
Veil leaves both options legal.

The shared control path records an indefinite control change from the
resolving source, preserving the permanent’s object identity and resetting
creature readiness when control changes. The targeted effect checks current
battlefield types and optionally untaps the target, as Invoke requires.
Plating uses the existing amass and temporary targeting-grant instructions.
Bauble uses its existing cost, target revalidation, private look and
next-turn upkeep paths. [Shared control](../../crates/mtg-core/src/game/control.rs),
[printed companion definitions](../../crates/mtg-cards/src/interaction_family.rs),
[CR 110.2, 113.7–8, 400.7, 601.2c/h, 602.2b, 603.7e, 608.2b, 701.21 and 702.11c–d](../../data/rules/MagicCompRules-20261106.txt).

## Verification

Rust and freshly built pinned Forge and XMage agree at all 50 shared
checkpoints. The comparison includes turn and active seat, stack order,
source, target and controller, both hands and ordered libraries, life,
graveyards and battlefield tapped state. It also checks private callback
recipients, legal targets before and after the response, both native
tap traces, and Rust and XMage’s pending delayed-trigger registries.
Both native adapters submit the printed spells and activation through their
test players’ normal game loops. They use the source’s tracked identity
through the controller change and both abilities. The inspector projections
include hidden zones for comparison. [Exact comparison](../../fixtures/card18-m08/target-protection-control-comparison.json).

The six Rust recordings contain 27, 30 and 32 decisions per seat in the
pass, Plating and Veil cases respectively. Each recorded checkpoint
matches the live state hash and both permitted observations. Successful
looks use the activator’s private acknowledgement prompt. The other seat
cannot query or acknowledge it, and the looked-at card is absent from both
ordinary views. The draw goes to the activator’s private hand. The final
checkpoint is in upkeep, before the ordinary draw step. The complete recording
includes the private prompt for strict replay. Changing a recorded ability
controller fails the verifier. [Rust test](../../crates/mtg-runner/tests/bauble_target_control.rs),
[receipt and archived trace hashes](target-protection-control-receipt.json).

The three engines used a headless process, local game actions, and the
Git-common serial build lock. The Java builds used independent archived
source trees and Maven cache copies. The initial XMage adapter attempts
exposed Java 8 API compatibility issues and a script filter that skipped
the response spells. The final fresh run consumed all actions in both
seats. Archived files in the pinned native trees passed byte checks.
[Test focus policy](../TEST_FOCUS_POLICY.md).

CARD18 remains a controlled slice. The registered companions provide an
out-of-mirror control and protection comparison. General player protection,
animated-artifact readiness, delayed-draw replacements and observers,
original-test dispositions and the full matchup’s bot and live client
decision checks remain open. A literal-name search of both pinned test trees
found no originals for Invoke the Winds or Lazotep Plating. [Q01 Bauble audit](../coverage/q01/CARDS.md#card18--mishras-bauble).

## Reproduce

Run from the repository root with the pinned reference clones and Maven
cache in the common checkout’s `.tmp` directory.

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card18-target-control-XXXXXX")
for engine in rust forge xmage; do
  tools/card18-m08/run-target-control.sh "$run/$engine" "$engine"
done
python3 tools/card18-m08/compare-target-control.py \
  "$run/rust/traces" "$run/forge/traces" "$run/xmage/traces" "$run/comparison.json" \
  --expected fixtures/card18-m08/target-protection-control-comparison.json
```

For a comparison without builds, use the retained
[`rust`](target-protection-control-raw/rust),
[`forge`](target-protection-control-raw/forge) and
[`xmage`](target-protection-control-raw/xmage) trace directories. The run
script also builds the Rust verifier and checks each uncompressed replay.
