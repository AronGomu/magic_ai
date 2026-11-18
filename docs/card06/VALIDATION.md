# Q02 Cori-Steel Cutter and Monk interaction evidence

This controlled slice starts from local main `92e6f1f8c8d2bc087060790e3c55fdde964aa61e`.
It uses the registered Cutter and Monk definitions and ordinary game actions.
The [receipt](receipt.json) binds the definition, source, build and replay
identities. The origin and qualification gates remain in [CARD06](../../tickets/parallel-implementation/card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md)
and the [Monk object ticket](../../tickets/parallel-implementation/selected/object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2.md).

## Response decisions

The [shared fixture](../../fixtures/card06/flurry.json) uses two paid Bolts and
the two legal Izzet responses below. The scripted Rust seat is rotated across
both players and the projections normalize those roles to the corresponding
native seats.

| Response | Decisions and observations |
| --- | --- |
| Abrade before flurry | The artifact mode is announced and funded while Bolt and flurry are on the stack. Rust rejects the creature mode against Cutter atomically. Abrade destroys the original Equipment. The surviving trigger creates a white 1/1 Monk with prowess. The absent Equipment produces no attach confirmation in the compared paths. The second Bolt resolves. |
| Daze on the second Bolt | The alternate cost moves Island to a new private hand identity. Rust excludes the flurry ability as the target and rejects a malformed tax payment. The Bolt's controller declines the 1 mana tax and Bolt goes to the graveyard. The queued flurry still creates a Monk. The controller accepts the optional attachment. The Monk is 2/2 with haste and trample and no boost from the spell that created it. |

The fresh [XMage](../../fixtures/card06/xmage) and [Forge](../../fixtures/card06/forge)
projections are byte-identical for both branches. The
[Rust driver](../../crates/mtg-runner/tests/q02_cutter.rs) compares cast
counts for both players, life totals, stack size, Cutter on the battlefield,
Bolt in the graveyard and Monk identity and characteristics across four state
checkpoints per branch. Native decision callbacks supply the selected Abrade
mode, Daze tax actor and decline, and the flurry attachment actor and choice.
The role-normalized projection covers these fields at the selected boundaries.
The Rust scripts separately verify the original trigger identity, the protected
decision windows and the new object IDs.

## Additional ordinary replay decisions

- **Copy and cast.** The two authored copy producers exercise the existing M09
  primitives with Cutter, an existing Monk and Dragon's Rage Channeler. The
  eligible instant copy appears directly on the stack after the second cast.
  It contributes no cast, token, prowess or surveil trigger. In the paired
  case the offered graveyard card copy must be cast by the actor. Casting it is
  the second spell and queues flurry, existing-Monk prowess and Channeler
  surveil. The controller orders the three triggers and declines attachment.
  The new Monk stays 1/1 as the existing Monk reaches 3/3. Cleanup resets both
  cast counts and the existing Monk's temporary stats. The scripts check
  different public copy flags, copy cessation, private surveil and copy
  prompts, and rejected trigger ordering or stale copy identities.
- **Cast and equip.** Cutter is cast for blue and red mana, then Bauble is the
  second spell. Declining attachment leaves the generated Monk 1/1. The
  staged equip query offers only that creature and locks the printed
  `{1}{R}` with blue paying the generic amount. Shroud, protection from
  artifacts, opponent control and the Equipment itself exclude the other
  candidates. Repeated or insufficient staging and illegal targets preserve
  both views, the snapshot and random tape. The costs stay paid when Bolt
  kills the Monk, Abrade removes the source or the Monk gains artifact
  protection before resolution. A separate branch equips first, then checks
  protection-driven detachment after the new prowess trigger resolves. The
  existing prowess bonus survives detachment.
- **Control and token cessation.** Real Gilded Drake selects and gains control
  of the equipped Monk. Cutter stays attached under its original controller.
  Only the new controller's noncreature spell triggers the Monk. Boomerang
  Basics, cast by that controller, bumps it again, draws a card and removes
  the token from both permitted views. Cutter remains in play unattached.

Every authored decision sequence uses the normal priority, target, payment,
trigger-order and resolution actions. The Generalist's ordinary attachment
choice matches the accepted action in both seats. Each sealed replay compares
every snapshot hash and both permitted views with the stepped game. Serialization
is deterministic on re-execution and altered observation checkpoints fail
verification.

## Headless hosting and featured replay

The [prepared Session test](../../crates/mtg-runner/src/session/q02_cutter_tests.rs)
checks both human seats through the typed attachment and Equip queries. It
checks stale and wrong-seat rejections, an invalid resolution response and an
unfunded activation without changing either frame or the game snapshot. The
human branch declines attachment and stages the mixed red and blue payment.
The bot branch accepts attachment through the ordinary Session advance path.
Both play out to a terminal draw-step loss and verify the exported replays.

The unmodified [stock featured registration](../../fixtures/matches/featured-izzet-mirror.json)
at seed 1 completes two development games, with seat Two winning 2–0.
In game 1, seat Two casts Cutter at decision 334 and it enters as object 236
at checkpoint 344. Seat One casts it at decision 373 and it enters as object
244 at checkpoint 378. Both stage blue and red mana. The independent
`match-verify` invocation accepts the complete recording. This trajectory
shows the stock cast and entry for both players. The attachment and equip
witnesses use the prepared decisions above.

## Prior evidence and original attribution

- [Q01 Cutter](../coverage/q01/CARDS.md#card06--cori-steel-cutter) and
  [M06 mirrors](../m06-integration/mirrors/comparison.json) retain the six
  historical paired attach, decline, equip, prowess, bounce and Stifle scripts.
  The existing [Rust Cutter cases](../../crates/mtg-cards/tests/cutter.rs)
  cover flurry on the opponent's turn, casting Cutter itself as the second
  spell, creature-spell counting, haste, cleanup, token exile and response
  removal. The [self-play cases](../../crates/mtg-runner/tests/self_play.rs)
  cover staged bot equip and assigned trample damage with the generated Monk.
- [CARD01](../featured-modals/VALIDATION.md) establishes Abrade's existing
  mode and modified-toughness boundary. The new response removes Cutter
  before there is an attachment. The existing CARD01 case removes Cutter
  from an already boosted Monk.
- [CARD08](../card08-card18/VALIDATION.md) supplies private surveil and a real
  Consign replicate interaction. [CARD27](../coverage/q02/CARD27-CARD29.md)
  supplies the companion Class/Otter copy and token lifecycle. These provide
  separate scopes for the combined Cutter/Monk copy decisions.
- The [M04 attachment and source receipts](../m04/attachments-receipt.json),
  [M06 layers](../m06-integration/receipt.json),
  [M08 token creation](../m08/token-creation-receipt.json), and
  [M09 stack-copy evidence](../m09/STACK_COPY.md) and [card-copy evidence](../m09/CARD_COPY.md)
  retain their original bounds.
- At the XMage pin, pristine `SpellCastTriggerTest.testMonasteryMentor` passes.
  It supplies a mechanic-level original for different old/new Monk sizes on
  two noncreature casts. Mentor's every-noncreature trigger has a different
  predicate and supplies no Cutter attachment or second-spell comparison.
  `EquipAbilityTest.testEquipHexproof`, `testEquipShroud`,
  `testEquipOpponentsCreature`, `testEquipIllegalTargetDoesNotMoveEquipment`,
  `testEquipFallsOff`, and `EquipRestrictedTest.testMagneticTheftAttachesAcrossControllers`
  are remaining original candidates. Printed quality restrictions and
  conditional Equipment hosts in the other `EquipRestrictedTest` cases are
  companion mechanics. Cutter has generic Equip and no printed host restriction.
- The pristine Forge `ProwessTimingTest` class passes all four methods. It
  exercises AI timing with Monastery Swiftspear and Boltwave. Three methods
  assert the heuristic result and the tapped-creature method is a setup smoke
  check. This is adjacent AI evidence. The two authored Forge branches supply
  the Cutter rules and callback comparisons.

## Validation and isolation

The focused Rust run passed 68 regressions across Cutter, CARD01, CARD08,
CARD27, M04, M06, M08 and M09. The new Session test passed as well. The
18 prepared-game and four Session recordings verify at rules schema 59.
An independent CLI invocation verifies the six registered-definition rules
recordings and the four Session recordings. The copy and protection adjuncts
use their test definitions for replay verification. Exact commands and hashes
are recorded in the receipt. The shared project keeps the raw runs under
`artifacts/q02-card06-mKnE7Y`.

Builds, native runs and replay validation held the Git-common
`magic-ai-serial-build.lock`. Commands unset the host X11, Wayland and
session bus sockets. The [native launcher](../../tools/card06/run-native.sh)
archives pristine pinned commits and uses offline Maven with a separate Maven
cache, Java home and headless AWT. It accepts a fresh output path followed by
`xmage` or `forge`. The Rust checks use ordinary action and Session APIs.
No check opens a display or desktop workspace or injects system input.

## Open gates

- Obtain paired native rechecks for mixed staged equip, gained protection,
  legal untargeted attachment through shroud, lost target and source,
  control exchange and token bounce, combat assignment and cleanup. The new
  native scripts compare selected response decisions and state.
- Compare the offered-card-copy cast and actual paid Consign spell-copy paths
  with Cutter, both controllers' Channelers, prowess and Talent level 3 in a
  joined APNAP script. Compare second spell on the other turn natively,
  including a creature second spell and a third cast with multiple Monks.
- Translate or adjudicate the pinned equip and protection originals, including
  `ProtectionFromTypeTest.testProtectionFromArtifacts`. Close or disposition
  Cutter animation/ability and type changes, its source leaving and returning
  during a pending activation, independent source control changes, protection
  for untargeted attachment, and the token-copy, creation replacement and
  simultaneous zone-event branches. M08's homogeneous replacement and
  attachment-choice receipt stays separate.
- Finish stock-pool human and bot attachment and equip witnesses, worker
  protocol parity, isolated installed-client acceptance, independent review
  and production catalog admission.
  Run the qualified Q02 match campaign across starting seats and registered
  sideboard plans, including reopen and resume. Keep CARD06 and Monk
  qualification pending.

Cutter's printed modes and alternate costs are absent. Its normal cast is
untargeted. Only Equip targets, with sorcery timing and the printed payment.
Flurry's optional attachment is untargeted and unpaid. Equipment bonuses have
no fixed turn duration. Each separate prowess ability's boost lasts until
cleanup. The generated Monk has no cast cost or deck-entry eligibility.

These token findings also apply to the [Monk object gate](../../tickets/parallel-implementation/selected/object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2.md).
The generated object ticket remains reproducible from its frozen inputs.
