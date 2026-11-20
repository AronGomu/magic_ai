# Mishra’s Bauble draw replacements and observers

The fixture starts in the activator’s first main phase with printed Bauble
on the battlefield and one Orcish Bowmasters on each side. The activator
taps and sacrifices Bauble, then privately looks at Mountain on top of
the other player’s library. The card stays in place. Each resolved
activation creates its own untargeted draw for the activator at the
other player’s turn-two upkeep. The two-Bauble cases order those abilities
by activation, with the second activation’s draw resolving first. All
ten branches run in both physical seats. [Fixture](../../fixtures/card18-m08/draw-routing.json).

| Branch | Upkeep result | Draw-step boundary |
| --- | --- | --- |
| `draw` | The activator draws Island. The opponent’s Bowmasters triggers. | The opponent draws Mountain as their first draw in their own draw step. |
| `skip-empty` | The activator accepts their Obstinate Familiar’s replacement with an empty library. They stay in the game and neither Bowmasters triggers. | The opponent draws Mountain. |
| `decline` | The activator declines Familiar, draws Island, and their opponent’s Bowmasters triggers. | The opponent draws Mountain. |
| `redirect-empty` | The opponent’s Notion Thief redirects the activator’s empty-library draw. The opponent draws Mountain and the activator’s Bowmasters triggers. | The opponent draws Brainstorm. |
| `familiar-first-skip` | The activator orders their Familiar before the opposing Thief, then accepts the skip. Both libraries and hands stay intact. | The opponent draws Mountain. |
| `familiar-first-decline` | The activator chooses Familiar first and declines. Thief redirects the draw to the opponent, who draws Mountain. The activator’s Bowmasters triggers. | The opponent draws Brainstorm. |
| `thief-first` | The activator chooses Thief. The opponent now answers their own Familiar’s prompt and skips the redirected draw. | The opponent gets a fresh Familiar prompt, declines, and draws Mountain. |
| `reciprocal` | Both Thieves apply once. The draw returns to the activator, who draws Island and triggers the opponent’s Bowmasters. | The opponent draws Mountain. The activator’s Thief exempts this first draw in the opponent’s own draw step. |
| `limit` | The activator declines Familiar and draws Island. After Bowmasters resolves, Spirit of the Labyrinth prohibits the second Bauble draw before Familiar can offer a choice. | The opponent draws Mountain. In turn three the limit resets and the activator declines Familiar and draws Ponder. |
| `limit-redirect` | Thief redirects the first and second Bauble draws to the opponent. They draw Mountain on the first. Spirit prohibits the second, so only the first produces a Bowmasters trigger. | Spirit also prohibits the opponent’s regular draw in the same turn. Brainstorm stays on top. |

For every successful upkeep draw, the opponent of the actual drawer
targets that drawer with Bowmasters. Both players are legal targets.
The ability deals 1 damage to the drawer and creates a 1/1 Orc Army
under the watcher’s controller. An upkeep that skips or prohibits its
only draw leaves life and the battlefield intact. Every first draw in
its player’s own draw step is exempt from Bowmasters, including draws
after that player has already drawn in upkeep.

## Shared rules behavior

Notion Thief uses the existing controller redirection. Obstinate Familiar
uses the existing optional draw replacement and consent journal. The new
`LimitDrawsPerTurn` static ability checks successful draws for the current
drawer before offering replacements or checking for an empty library. The
same check runs when a replacement changes the drawer. Successful draws
advance the history and notify watchers. The history includes draws from
before a limit entered and clears on the next actual turn. The draw-step
history still governs the first-draw exemptions independently.
[Card definitions](../../crates/mtg-cards/src/interaction_family.rs),
[draw routing](../../crates/mtg-core/src/game/draws.rs),
[turn history](../../crates/mtg-core/src/game/turns.rs),
[CR 121.2, 121.4–7, 603.3, 614.5–6, 614.11, 614.17c, and 616.1](../../data/rules/MagicCompRules-20261106.txt).

The Rust cases exercise `ActivateArtifact`, priority passes, the private look
acknowledgement, trigger ordering and targeting, and replacement ordering
and consent through `Game::act`. The opposing seat cannot read or answer a
private prompt. Wrong actors, replacement IDs, ability orders and targets
leave the snapshot, views and random tape intact. The 20 schema-59
recordings cover 546 submitted decisions and 566 checkpoints with both
permitted views. Each live checkpoint matches the replay’s state hash;
changing the actor on the redirected Familiar prompt fails strict
verification. Private card faces appear in the permitted decision prompt or
the actual drawer’s hand. The inspector projections also record both ordered
libraries for comparison. [Rust test](../../crates/mtg-runner/tests/bauble_draw_routing.rs),
[recordings and hashes](draw-routing-receipt.json).

## Reference checks

Both adapters use the pinned card implementations and native game loops.
Their scripted choices go through each native engine’s player callbacks.
All 148 priority checkpoints agree across Rust, Forge and XMage. They
compare ordered libraries and stacks, both hands, battlefield control and
tapped state, graveyards, exile, life, Army counters, private look recipients,
decision actors,
replacement offers and responses, and observer targets. The XMage trace
also records successful draw events independently of the zone projections.
[Comparison](../../fixtures/card18-m08/draw-routing-comparison.json),
[raw traces](draw-routing-raw).

Forge’s controller receives a callback for a sole applicable replacement.
The raw traces retain all 24 forced selections by source, actor and step.
XMage also enumerates the same Bowmasters player targets in a different
order in some cases. The comparison treats offers as unordered and
checks exact response and stack order. The raw differences remain
available alongside the projections. [Callback differences](draw-routing-raw/raw-callback-differences.json.gz).

The pinned XMage originals include seven Notion Thief tests in
`DrawEffectsTest` and the two `SpiritOfTheLabyrinthTest` cases. These cover
other producers including Opportunity in upkeep, draw multiplication,
draw-and-discard instructions and Honden across steps. The recorded
original executions supplement the authored Bauble scenarios. Their exact
Rust translations remain outside this slice. The Forge matches for
literal Bauble or Bowmasters names are AI, deck or target fixtures such as
the Welder choosing a spare artifact. The pinned test tree has no
literal-name reference to Familiar, Thief or Spirit. The authored
comparisons exercise the printed delayed-draw interaction.
[Original and authored test identities](draw-routing-receipt.json).

## Remaining branches

- Printed cases still to compare include declining the only skip on an empty
  library, redirecting into an empty destination that loses, and adding,
  removing or suppressing the companions while a Bauble draw is pending.
  Rust verifies both seat orientations when Notion Thief redirects two
  Bauble draws to the same recipient. The first draws the last card and
  triggers Bowmasters. The second causes an upkeep loss without another
  observer trigger. Both recordings pass standalone verification.
  [Rust regression](../../crates/mtg-runner/tests/bauble_draw_routing.rs#L661).
  A separate Rust check covers a limit entering after a draw earlier in
  the same turn.
- Observer coverage here is one eligible Bowmasters per successful draw.
  The printed Bauble comparison still needs multiple observers on one
  event, APNAP ordering with other triggers, two successful draws in one
  upkeep, and watcher removal or control changes. The earlier M08 fixtures
  cover APNAP with synthetic watchers. [M08 watcher evidence](../m08/BATTLEFIELD_WATCHERS.md).
- Dredge, whole-instruction replacements such as Alms Collector, draw
  multiplication, optional draw instructions and costs under a prohibition,
  and interactions with follow-up actions on drawn cards remain open for
  broader draw qualification.
- CARD18 remains a controlled slice. Animated-artifact readiness, additional
  player-protection combinations, full original-case dispositions, and
  matchup bot and live-client decisions remain open. Prior schedule, target
  protection and draw-loss evidence remains available in the CARD18 ticket.

## Reproduce

Use the pinned clones, offline Maven dependencies and Maven toolchain in the
common checkout’s `.tmp` directory. All runs use local decisions in headless
processes with display and session sockets unset. Builds hold the serial
BUILD lock in the Git common directory. The Java runs build fresh archives,
verify the archived files byte for byte, and retain a copy of each adapter’s
source hash. [Test focus policy](../TEST_FOCUS_POLICY.md).

```sh
mkdir -p artifacts
run=$(mktemp -d "$PWD/artifacts/card18-draw-routing-XXXXXX")
for engine in rust forge xmage; do
  tools/card18-m08/run-draw-routing.sh "$run/$engine" "$engine"
done
python3 tools/card18-m08/compare-draw-routing.py \
  "$run/rust/traces" "$run/forge/traces" "$run/xmage/traces" "$run/comparison.json" \
  --expected fixtures/card18-m08/draw-routing-comparison.json
```

For comparison using the retained captures, pass
`docs/card18-m08/draw-routing-raw/{rust,forge,xmage}` as the three trace
directories. The same Rust directory contains the compressed strict
replays. Six historical CARD18 comparisons reproduced their sealed
reports, and the eight control/protection and terminal-loss replays passed
their respective frozen verifiers. The 589 Rust rules regressions, 15 focused
runner regressions and strict Clippy passed. [Receipt](draw-routing-receipt.json).
