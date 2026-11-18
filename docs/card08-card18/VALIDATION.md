# Q02 Channeler and Bauble interaction evidence

CARD08 and CARD18 remain controlled slices. The new [fixture](../../fixtures/card08-card18/interaction.json)
uses the registered card definitions and post-board Izzet cards. The starting
zones are authored to isolate the interactions. The stock-pool Session gives
separate evidence for ordinary match play. The [receipt](receipt.json) binds
the source and evidence pins.

## Compared decisions

| Branch | Boundaries |
| --- | --- |
| Keep and draw | Casting Bauble produces Channeler's trigger above the spell. Four graveyard cards include two lands, so keeping Gilded Drake leaves Channeler 1/1. Sacrificing Bauble introduces the fourth type and makes Channeler 3/3 with flying before either player responds. Bauble looks privately at the other seat's Brainstorm. The activator's draw triggers during the other seat's upkeep and draws the kept Drake. |
| Mill and counter | Putting the Drake into the graveyard makes Channeler 3/3 with flying while Bauble is still a spell. The later sacrifice preserves delirium. Consign has no legal target while the activated look is on the stack, then has exactly the delayed draw as a target in the next upkeep. Countering that trigger leaves both libraries and the paid sacrifice intact. |
| Replicate | Consign is cast at Channeler's trigger while Bauble is a spell. The responder orders their own Channeler and paid replicate together, putting replicate on top. The copy changes target to the Bauble spell. It adds neither a cast nor a surveil. Once the copy counters Bauble, the original Channeler trigger remains on the stack. The responder's surveil resolves once, then the original Consign counters the original Channeler trigger. No Bauble activation or draw is scheduled. |

The shared projection compares named decision boundaries, both hands and graveyards,
battlefield names and tapped state, library sizes, life, current Channeler
power/toughness and flying, turn, cast counts, ordered stack kinds and controllers,
Consign targets and private callback recipients. Hidden-zone data in this
projection is for evidence inspection. During play only the deciding seat
receives the private choices. Rust compares both seat orientations to the
same role-normalized native projections and checks every replay checkpoint
against the live snapshot hash. It checks both permitted observations after
rejected decisions, compares byte-identical recordings with a clean run,
and rejects recorded prompt tampering.
Changing the opponent's top card changes the authorized Bauble prompt while
preserving both public-facing views and the acknowledging Generalist's choice
and work.

## Verification

- The three [pinned XMage projections](../../fixtures/card08-card18/xmage)
  compare all 28 named outputs against six schema-59 Rust recordings.
  The same isolated Maven invocation reruns five methods of the pristine
  `DeliriumTest` original. The test adapter samples the entry to priority
  after the native engine applies effects. An earlier sample immediately
  after activation captured Channeler's stale 1/1 stats before that refresh.
  The initial sample and its log are retained with the corrected comparison.
- The stock featured Session at seed 7 completed three development games.
  Each human seat used the legal response API against the Generalist. Seat
  One submitted five Channeler surveils, four Bauble casts and four Bauble
  activations, acknowledged four private looks, and controlled four upkeep
  draws. Seat Two submitted ten surveils, four casts and three activations,
  acknowledged three looks, and controlled three upkeep draws. The four
  exports with inspection enabled or disabled are byte-identical and verify
  after deserialization. The Session rejects wrong seats, stale revisions,
  and malformed surveil or look responses without changing the inspected
  state.
- The focused regressions cover registered Channeler, Bauble and Replicate,
  M08 scheduling, M09 card and ability copying, and the private library
  continuations. The audit validates the frozen checklist and backlog.
  Runs unset the host display and session sockets, use JVM headless mode
  and the shared serial BUILD lock, and perform no desktop input.

## Retained and open work

- **CARD08.** Keep the pinned [Q01 Channeler scenarios and delirium original](../coverage/q01/CARDS.md#card08--dragons-rage-channeler)
  and the standalone Rust Channeler test in which Bolt removes the Channeler
  before surveil. This slice uses an ordinary spell copy. The offered-card-copy
  cast path retains its [M09 evidence](../m09/CARD_COPY.md). Registered
  fetch/Talent type gain and loss through resolution, current control and layer
  changes, ability removal and cast-trigger suppression/multiplication, combined
  Cutter/flurry/prowess and APNAP, graveyard exile/replacement, and interacting
  attack costs/restrictions or blockers remain open for whole-card review.
  Channeler has no printed activation, target, modes, or alternative cost.
- **CARD18.** Keep the [Q01 Bauble comparisons and original candidates](../coverage/q01/CARDS.md#card18--mishras-bauble)
  for empty targets and Stifle on the activation or delayed draw. Keep the
  [M08 extra/skipped turns and upkeeps](../m08/TURN_SCHEDULE.md) and
  [post-cantrip private library](../card04-card22/VALIDATION.md) evidence at their
  own pins. Changed target legality and player protection, artifact animation
  and tap readiness, activation under changed control, sacrifice/zone and draw
  replacements or event observers, exact native extra/skipped upkeep comparisons,
  simultaneous delayed draws, and terminal empty-draw timing remain open for
  whole-card review. Bauble has no printed mana activation, mode, or alternative
  cost. The private look targets a player while the later draw belongs to the
  activator.
- **Both cards and Q02.** Review and translate applicable pinned originals or
  record dispositions. Fresh Forge projections of these joint branches,
  remaining shared mechanic obligations, full legal-choice and independent rules
  review, and live installed-client forms and manual play remain open.
  Evidence-backed catalog admission, qualified exact-pool games and matches
  across starting seats and sideboard plans, and production export/reopen,
  worker parity and interrupted/resumed campaign verification remain open.
  No card checklist, frozen evidence, catalog status or qualification is promoted.
