# CARD27 and CARD29 development evidence

The [alternate featured registration](../../../fixtures/matches/featured-izzet-alternate-sideboard.json)
is byte-identical to the preserved Q02 config. Both seats register the exact
60+15 pool and bring in Torpor Orb through the six-card post-board plan.
The development Session completed three games from opening decisions to
a 2–1 match win for seat One. Actual starters were Two, One, Two.

The [Session driver](../../../crates/mtg-runner/examples/q02_torpor_orb.rs)
uses the bot for seat One and submits scripted human decisions for seat Two.
It uses the same bounded policy for unscripted choices and compares both
Session views with a separately stepped game at every decision. Seat Two
keeps Orb through the ordinary Brainstorm hand-order prompt and then stages
a normal cast when priority, the empty stack and mana permit it. The cast
query is read-only. Unfunded, stale-revision and wrong-seat submissions are
rejected with both views and the revision unchanged. The exported ordinary
recording verifies its seeded random tape and both observations.

### Featured replay checkpoints

Indices are zero-based. A decision consumes the checkpoint at its index and
produces the following checkpoint.

| Game | Index | Evidence |
| --- | --- | --- |
| 3 | 287 | Seat Two puts back Misty Rainforest and Cori-Steel Cutter through Brainstorm, keeping Orb object 272. |
| 3 | 371–374 | On turn 13 in seat Two's precombat main, Island 189 and Mountain 206 supply the two generic mana. Orb goes from hand object 272 to stack object 302 and resolves as permanent 303. |
| 3 | 388–390 | With Orb 303 present, seat Two's Talent 313 enters, queues its own entry ability and creates Otter 315. |
| 3 | 420–426 | With Orb 303 present, seat One pays for Talent 263's level 2. Target selection follows the level change. Brainstorm 216 leaves the graveyard and returns as private hand object 327. |
| 3 | 436–438 | Assigned combat damage removes Otter 315. It ceases to exist during SBAs while Orb 303 remains in play. |
| 2 | 394–400 | Seat One's first staged level-2 line includes Karakas white mana for a generic portion and returns Ponder from its graveyard. |

The exact six-card exchange leaves Gilded Drake in the sideboard. This
trajectory demonstrates Orb casting, Class entry, the level trigger and
token cessation. The project-authored paired scripts below exercise actual
suppression. Catalog admission and manual play are still open.

### Project-authored checkpoints

- [Ordered Orb and Drake](../../../crates/mtg-runner/tests/q02_orb_talent.rs).
  A separately named artifact fixture adds flash to Orb's static ability.
  It enters above a Drake spell in one branch and above Drake's already
  targeted exchange in the other. The first branch has no target prompt or
  exchange. In the second, the same ability and target survive the artifact's
  entry and the exchange resolves. Abrade removes the artifact in each branch
  and does not cause a suppressed trigger to reappear. The existing Otter
  gets prowess on the artifact cast.
- [Copy, Falls and Class](../../../crates/mtg-runner/tests/q02_orb_talent.rs).
  A creature entering as a copy of Drake still makes the entry-copy decision.
  Its copied exchange is suppressed with real Torpor Orb and resolves without
  Orb. Falls enters tapped and offers its private surveil under either state.
  A creature entering as an enchantment copy of a level-3 Talent has its own
  level 1 and produces its own entry Otter under Orb.
- [Level and zone lifecycle](../../../crates/mtg-runner/tests/q02_orb_talent.rs).
  Real Talent creates a blue and red 1/1 Otter with the Otter subtype and
  observable prowess. Staged level activations cost (3+U) and (5+U) and
  require the supported sequential main-phase windows. The level-2 prompt
  excludes the opponent's instant and the controller's artifact. Consign
  counters the return trigger without undoing level 2. In the target-loss
  branch, the project-authored graveyard purge moves the chosen card to a
  fresh exile ID and the trigger resolves without returning it. At level 3,
  the original instant casts make Otters and buff the existing Otters.
  The stack copy registers neither an additional cast nor a token or prowess
  trigger. Boomerang Basics returns the original Talent under a fresh hand
  ID, and it enters again at level 1. Reusing the pre-bounce source ID fails.
- [Simultaneous entry and SBA](../../../crates/mtg-core/src/game/entries/tests.rs).
  The entry kernel receives an Orb-shaped artifact, creatures belonging to
  both seats and a land in the same batch, in both internal argument orders.
  An enchantment sees the creature and land entries in the inert-artifact
  control. With the suppressor, only the land watcher remains queued.
  A continuous effect makes the artifact a 0/0 creature. The ensuing SBA
  removes it in both branches and leaves the event-time queue unchanged.
  This tests entry followed by an SBA boundary.

The authored decision replays bind both views at every checkpoint, reject
a tampered public-life checkpoint and serialize deterministically on
re-execution. Rejected rule choices preserve the snapshot and random tape.
Fixtures use the project runtime definitions and authored adjuncts as
identified above. No external game assets are included.

### Outstanding qualification gates

| Scope | Required evidence |
| --- | --- |
| CARD29 card behavior and native parity | Exercise a registered game with a creature-entry ability actually suppressed, including the legal sideboard branch that brings in Drake. Exercise the opposing seat's ordinary cast and available bot form. Compare the new order, queue, token and copied-entrant checkpoints with native decisions. Close or disposition a single mixed move event with an Orb departure and creature entry, continuous type and ability changes, death/persist, protection/hexproof, and the one-or-more or intervening-if watcher gaps. The next-SBA case and ordered Abrade branches establish only their own timing. |
| CARD27 card behavior and native parity | Run an ordinary registered level-3 progression with actual cast triggers and complete the other-seat human/bot level and decision witnesses. Compare the joined copy, target-loss, Consign and bounce sequence natively. Close or disposition copied and changed Class abilities/types, applicable replacement and recheck cases, and the Otter object gate including combat/cleanup and zone behavior across both controllers. Join the broader APNAP ordering and countered-cast consumer evidence. |
| Original attribution | Preserve the pinned XMage Orb results for `testWallOfOmens`, `testMoonshadow`, `testHushbringer`, `testPitDweller` and `test_OneOrMoreTokensEnter` with their historical scope. Establish current-source translations or reviewed dispositions. `PersistTest.testInteractionWithToporOrb` remains an off-mirror original candidate involving death triggers, persist, lifelink and Wurm token creation. Talent has no literal-name original found in Q01 and still needs a mechanic-level original search and disposition. Preserve the historical M06 selected-state comparisons and M09's disabled Drake copy/exchange disposition. |
| Shared qualification | Issue reviewed card-local evidence with current-source native intermediate prompts, applicable rejected choices and privacy checks, production catalog and verified Session/worker parity, both permitted perspectives and independent review. Join the qualified match campaign and isolated real-client acceptance in Q02. |

Orb's only printed action cost is the two generic mana to cast it. It has no
target, mode, optional payment, activation, alternate cost or fixed turn
duration. Its static ability applies when present and effective for the entry
event. Talent has no modes, alternative costs or fixed turn duration for its
Class levels. The return trigger targets and rechecks a card. The Otter's
prowess modification lasts through the turn. These are applicability
dispositions for this card pair.

See the [validation receipt](card27-card29-receipt.json) for source, input,
build and replay hashes. Build and runtime used the Git-common serial build
lock. Forty selected regressions passed, and the independent `match-verify`
command accepted the complete recording. The optional second Session capture
was withdrawn while another task held the build lock. All locks acquired by
this work were released. The match and fixture scripts opened no displays
or desktop workspaces and injected no input. Historical pins remain in [Q01](../q01/CARDS.md),
[M06](../../m06-integration/mirrors/comparison.json) and
[M09](../../m09/permanent-copy-receipt.json).
