# M05 battlefield entry and draw routing

This continuation starts from accepted main `7ec5961f05052fd2bc865082dcf49c48276f2306`. The
[entry and zone receipt](entry-zone-receipt.json) binds the tested source, commands,
logs, executables, and recordings. It retains the accepted
[Oracle pins](pins.json) and uses the local
[2026-11-06 Comprehensive Rules](../../data/rules/MagicCompRules-20261106.txt).
The [original report](REPORT.md), [event-mechanics report](EVENT_MECHANICS.md), and
[finite-damage report](FINITE_DAMAGE.md) retain their evidence and dispositions.

| Boundary | Implemented behavior |
|---|---|
| Entry priority | The entry planner applies control-changing replacements before ordinary ones, using the pending controller to choose (CR 616.1b, e–f). It reevaluates the prospective battlefield characteristics and applicable effects after each choice, and bounds each effect to one application per incoming object. Printed tapped entry and devour use the same planning path as battlefield rules that tap entrants or exile uncast nontoken creatures. |
| Simultaneous entry | The planner uses the pre-entry battlefield for replacement sources and schedules choices in APNAP order by the current pending controller. Devour reserves creatures across the batch, then moves the chosen sacrifices through the graveyard journal before committing newcomers (CR 614.12–13, 702.82). A rule on a simultaneous newcomer cannot replace another entry from that batch. The committed battlefield supplies entry triggers. |
| Fetch and ordinary land play | The shared entry route preserves printed tapped entry and applies matching external effects to searched and played lands. The fetch activation still pays life and sacrifices before search. When search suspends for an entry choice, a valid journal response resumes into the mandatory shuffle. Exhausting the random tape rejects the response atomically. Existing optional failure-to-find remains covered by the registered fetch regressions. |
| Zone moves and costs | Independent graveyard- and exile-to-hand moves can be diverted to face-up exile, alongside the existing battlefield- and library-to-hand routes. Re-exile allocates a fresh identity and ends permissions tied to the previous one (CR 400.8). Graveyard replacement sources require their current printed abilities. Existing rules still distinguish the controller who chooses from the owner who receives the card. |
| Draws and loss | A draw can go to the replacement source's controller, including the configurable exemption for the first draw in a player's own draw step. The final drawer's library, replacements, triggers, and loss state govern the result. Multiple draws remain sequential. Exiling the top card replaces a draw even on an empty library. A genuine empty draw sets the losing player's flag for the next SBA check (CR 121.2, 121.4–6, 614.5). Flow State uses its independent library-to-hand put route. |
| Shared hosts and replay | The runner and desktop use the existing `ChooseReplacement` response. The existing devour resolution response follows replacement ordering when it is chosen. Card entries retain the zone prompt shape. Token prompts bind the public token definition and its index in the batch. Replay schema 47 checks both observers and rejects schema 46 and tampered replacement prompts. |

The [core fixtures](../../crates/mtg-core/src/game/entries/tests.rs) cover
ability removal on an incoming land, APNAP across a simultaneous entry, and
ordering exile against a devour sacrifice. The
[replay fixtures](../../crates/mtg-replay/tests/m05_mechanics.rs) cover a
control-priority choice followed by a new chooser for tapped entry and devour,
simultaneous token choices, graveyard return routed to exile, and redirected draws
including top-card exile and empty-library loss. The
[runner fixture](../../crates/mtg-runner/tests/m05_mechanics.rs) exercises the
fetch route through the same host action dispatch used by the development policy.

Remaining unsupported entry combinations include priority for entry-copy and
back-face replacement effects, arbitrary effect-specific self-replacement
producers, general as-enters name choices with a control change or ability removal,
conflicting tapped and untapped effects, and conditions that depend on
replacement costs removing other replacement sources.
Uncast creature diversion uses the supported non-stack card entry routes.
Other unsupported draw and zone work includes optional replacements such as
dredge, whole draw-instruction count changes, generalized move destinations and
linked exile, and draw-follow-up actions that refer to a particular drawn card.
The damage gaps in the prior continuation, exact-native comparison, and full
card-consumer evidence remain open. M05 acceptance and all card, deck, and
original-translation qualification gates retain their prior status.

## Validation

Runtime verification uses headless binaries with GUI features disabled.
`DISPLAY`, `WAYLAND_DISPLAY`, and `WAYLAND_SOCKET` were unset.
No window, workspace switch, or desktop-global input was used. The GUI decision
form is covered by the all-target Clippy compile. The receipt records the serial
BUILD release and identifies the durable local logs and recordings.

On the tested commit, 543 core, card, replay, and policy tests passed, along
with 41 runner and 16 desktop tests. The desktop check reported eight
intentional child-only fixtures as ignored. The prior implementation commit
passed the full 17-test desktop selection, including the long featured-match
replay. The final desktop rerun focused on the other presentation and process
checks after the replay source-hash binding changed. Formatting and strict
workspace all-target Clippy passed. Fourteen fresh schema-47 recordings and all
attempt logs are archived at the path in the receipt.
