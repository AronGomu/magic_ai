# Featured land validation · CARD31 and CARD32

The branch starts at `efcc639e9156eaf99ded175dc86b457f87347142`, which includes
the [featured fetch validation](../featured-fetch/VALIDATION.md) and the
[Q02 readiness audit](../coverage/Q02.md). CARD31 and CARD32 have bounded
evidence on this branch and remain pending whole-card qualification.
The [receipt](receipt.json) pins the inputs, source tree, executable, recording
identities, reference outputs and lock history.

Land play is a special action (CR 305.1–2). The cases exercise main-phase
priority and an empty stack, a new untapped battlefield identity, and the
normal one-land limit. Spell casting, spell modes and alternate spell costs
are inapplicable to these lands. Their mana abilities resolve immediately
under CR 305.6 and 605.1a/605.3b and have no target. Unspent mana empties at the
step boundary. Wasteland's destruction ability uses the stack under
CR 602.2, pays tap and sacrifice at announcement, and checks its target again
under CR 608.2b. The ability has no duration.

## CARD31

**Volcanic Island** · Oracle `c718911c-c955-4eb9-9e16-be4bd49a4e4e` · four main
and zero sideboard per registered seat.

- Played from hand in either seat. The two public views agree on Land, Island
  and Mountain, with no Basic supertype. The actor can immediately choose
  exactly blue or red. Each adds one mana without a stack item and taps the
  source once. Invalid color, second use, second land play and out-of-window
  land play are rejected atomically.
- The generalist funds Brainstorm with blue and Lightning Bolt with red using
  the ordinary staged cast path in each seat. A separate staged Price of
  Progress cast uses Volcanic red and Wasteland colorless. Changing the red
  activation to green rolls back the prior colorless activation. Price deals
  four to the controller of Volcanic Island and Wasteland, and two to the
  controller of Island and Thundering Falls.
- Current Rust re-executes the five merged fetch candidates, including
  Volcanic Island via Bloodstained Mire's Mountain predicate and Flooded
  Strand/Polluted Delta/Misty Rainforest's Island predicate. The shared native
  projections cover candidate presence, Falls entry and decline/shuffle.
  Volcanic entry itself is exercised through the Rust bot and the existing
  fetch response regression.
- Daze returns a tapped Volcanic Island as its Island cost while keeping floated
  blue mana. The returned card has a fresh hand identity visible to its
  owner. The opposing view loses the old battlefield identity. Wasteland can
  initially target Volcanic and cannot destroy the returned card.

The [Q01 inventory](../coverage/q01/CARDS.md#card31--volcanic-island) retains 32
candidate files and nine historical Isochron Scepter method results. The
receipt binds the candidate inventory to pinned file bytes. XMage's
`IsochronScepterTest.testSimultaneousCardCopiesKeepReplicatePaymentsIndependent`
uses Volcanic as a red mana supply in a replicate-copy test. The historical
pass stays with that method. `SubTypeChangingEffectsTest.testKeepOtherTypes`
and `testKeepOtherTypes2` use Volcanic for Dragonshift funding and assert
creature characteristics. `DuneChanterTest.test_Deserts_All_Zones` directly
exercises a changed land subtype in the graveyard. Its off-mirror all-zone
translation or reviewed disposition is pending. The disabled
`DisturbTest.test_SpellAttributesOnStack2` retains its ignore marker.
The Forge Dredge candidate has a deck/AI context and no named method in
the Q01 inventory. Complete method-level applicability review and any required
exact translations remain pending for that inventory. Fresh native Volcanic
land play, both mana choices and payment windows, a Volcanic-selecting fetch
and the Daze-return and Price cases still need comparisons. M06/M07 still
need signoff on current subtype and competing mana-ability continuations.

## CARD32

**Wasteland** · Oracle `09a70ae8-3859-4a09-901d-dce063fa3b5f` · four main and
zero sideboard per registered seat.

- Wasteland plays untapped and can immediately tap for exactly colorless
  without using the stack. That prevents tap-and-sacrifice activation while
  tapped. It can pay the generic portion of Price in the same announced
  transaction as Volcanic's red.
- In either seat, the target prompt admits an opposing Volcanic and Wasteland
  itself. A basic, a hand land, a nonland and an unknown identity are rejected.
  The generalist selects the opposing Volcanic and destroys it after passes.
  Self-targeting is legal at announcement and becomes stale when Wasteland is
  sacrificed. The sacrificed land has a fresh zone identity. Its ability
  keeps the announced target and controller under a separate stack identity.
- The Daze branch tests the normal zero-copy Consign announcement and verifies
  that it rejects the activated ability without spending mana or changing
  state. Daze targets the underlying Bolt, returning the tapped target before
  resolution. Wasteland's graveyard identity persists after its ability leaves
  the stack. The existing featured fetch response tests cover all five fetch
  names in both seats. The historical Stifle companion counters the ability
  with the sacrifice paid.
- Explicitly off-mirror, project-original response effects grant Basic,
  Indestructible or regeneration to Volcanic Island. Basic invalidates the
  target without removing its two subtypes. Indestructible leaves it in play.
  Regeneration consumes its shield and taps it without a zone change. The
  indestructible fixture exposed a creature-only keyword lookup that ignored
  a grant to a land. The lookup now honors Indestructible on battlefield
  permanents of any type. Other keyword lookup conditions are unchanged.
- Project-original control effects give both lands controllers other than
  their owners. Wasteland's controller activates the ability, and both
  land cards move to their owners' graveyards. A separate replacement case
  offers two exile redirects for each move. The source is already tapped
  during the sacrifice choice, with neither player holding priority and no
  ability on the stack yet. The source's controller chooses for the cost and
  the target's controller chooses for destruction. Each move resumes once
  with a fresh exile identity.

Fresh Rust recordings match the pinned XMage and Forge outputs for
the unchanged `wastelandDestroysDual`, `fetchRespondsToWasteland` and
`stifleWasteland` fixtures at the public activation and final checkpoints.
Those adapters used seat One and Tundra. Their comparison projects life,
zones, tapped status, public creature state, stack size and library sizes.
Native decision lists, individual stack targets, complete priority sequences
and private library order remain outside those projections.

The [Q01 inventory](../coverage/q01/CARDS.md#card32--wasteland) retains two
candidate files. XMage's
`AngelOfJubilationTest.testOpponentCanSacrificeNonCreatureSource` is directly
applicable. It checks that the opponent can sacrifice Wasteland and destroy
Tundra through Angel of Jubilation. Exact original execution, the Angel
restriction in Rust and an attributable intermediate comparison remain open.
Forge's `FlatMonteCarloGraveyardLandsTest` candidates use Wasteland in deck,
opening-hand or land-order policy contexts. They supply no direct rules
evidence for its mana or destruction. Their exact AI comparison remains
outside this slice. Further mechanic-level discovery remains open.

Fresh native comparisons are still due for Wasteland's colorless and staged
mana, Volcanic-specific destruction, Daze/Consign, live characteristic
changes, control, protection and replacement choices. The remaining
card-specific mechanic checks include Wasteland source/type/ability changes
and competing mana sources (M06/M07), protection and Ward on its target
(M04), broader destruction/sacrifice replacement ordering (M05), and tap
and sacrifice triggers and simultaneous-event ordering (M08).

## Shared qualification gates

The new authored cases use validated headless actions and ordinary rules
replay. They compare the two permitted observations after each action to the
corresponding replay checkpoint and repeat the same recording bytes. Selected
rejections compare the snapshot, decision actor and both views before and
after submission. Scripts and the generalist exercise the decision contracts
described above. P03/U01 still need the card-specific Session/worker parity
and actual human forms, including illegal and stale input and export/reopen
in the qualified client. Independent rules review, P01 coverage and P02A
registration review, exact production admission, and the Q02 qualified
60+15 campaign remain pending. The receipt applies to the named source
tree. A joined integration build needs its own source and replay evidence.

## Reproduction

All Cargo builds and Clippy used the shared Git serial BUILD lock. The
processes ran headless with no graphical features and with desktop endpoints
removed. The desktop workspace, focus and input were untouched. Native
comparisons read the pinned artifacts in place. No reference build was
required.

From the branch root, create fresh output directories and run the receipt's
test commands through the same lock. Set `MAGIC_AI_FEATURED_LAND_RECORDINGS`
to an existing empty directory to retain the land recordings. The standard
[featured fetch recipe](../featured-fetch/VALIDATION.md#reproduction) describes
the projection and recording environment for its Rust test. For the three
historical land comparisons, use `reference_results` and `normalize` from
[compare_damage_scenarios.py](../../tools/compare_damage_scenarios.py) with
family `lands`; compare against the pinned native results from the project
root. The receipt also links the exact read-only comparison script and logs.
