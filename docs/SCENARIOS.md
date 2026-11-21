# Scenario contracts

The runner supports two distinct scenario contracts. Full development matches use
the separate [match interface](MATCHES.md). Unsupported setups must fail rather
than approximate Magic rules.

## Verified replay presentation

`mtg_desktop::replay::Replay` loads a schema-29 rules recording or a schema-1
complete match. Loading calls the ordinary rules/match verifier before exposing
any frame. It rejects incompatible engine/content fingerprints, malformed input,
tampered checkpoints/actions and incomplete matches. It does not repair a saved
recording or promote recorded state into a live game.

The model owns immutable recording data and indexes a timeline. Match timelines
include starter/sideboard decisions, every embedded game's checkpoints and the
match state after each event. Game numbers start at one; checkpoints and flattened
frame indexes start at zero. Checkpoint zero precedes the first decision. Scores
advance only after the corresponding game event; end-of-recording is separate from
a Magic outcome, because a valid standalone scenario may stop at an active choice.
Out-of-range seeks return an error without changing the cursor.

`frame()` exposes the selected player's canonical observation, their current
prompt and previous/next decision context. Another player's actor identity is
visible, while their raw action payload is withheld: it may encode private bottom,
library-search or sideboard choices. Recorded subprompts include those present in
the replay contract, not a new enumeration of every possible future payment or
target combination. `set_inspection(true)` enables a separate `inspection()` result
with both recorded observations and private prompts/actions, or the privileged
between-game match state. Library order that was never recorded as an observation
or prompt is not invented. Changing perspective or inspector visibility never
changes `game_observation(actor)` or `match_observation(actor)`.

The `mtg-desktop` executable is a JSON diagnostic client for this model:

```sh
cargo run -p mtg-desktop -- RECORDING.json --frame 0 --player one
cargo run -p mtg-desktop -- RECORDING.json --game 2 --checkpoint 10 --inspect
python3 tools/verify_flute_upgrade.py artifacts/flute-upgrade-new
```

Use a new output directory for the evidence command. It re-executes the 169 shared
scenarios preceding Disruptor Flute, compares their complete trajectories against
preserved schema-27 recordings, validates native receipt chains and projections,
and verifies diagnostic frames and a complete featured match. Only explicitly
checked schema/source/definition headers may differ; all case bodies, decisions,
state hashes, observations and prompts must remain equal. Every new recording
independently passes current verification. Historical recordings remain unchanged
and incompatible versions fail closed.

The current Surgical schema-30 checkpoint is indexed in
`artifacts/surgical-evidence.json`. Its earlier local-only validation remains in
`artifacts/surgical-local-progress.json`; native discrepancies remain explicit.
The Flute audit below remains historical evidence for schema 28.
Earlier GUI, import/live-client, worker and performance indexes remain evidence for
their recorded builds. They do not establish manual-client or performance
qualification for this build. The existing zone-primitive `ReplayModel` remains
separate from this game/match model.

### Native replay viewer

```sh
cargo run -p mtg-desktop --features gui --bin mtg-replay-viewer -- RECORDING.json
MAGIC_GUI_ARTIFACTS=artifacts/my-gui-check cargo test -p mtg-desktop --features gui-tests --test gui
```

The filename is optional. Enter a path or drop one JSON file into the window.
Verification runs on a worker thread; a failed load reports the error and preserves
the previous verified replay. The viewer displays life, mana, priority/decision
actor, battlefield, hands, library counts, public graveyard/exile, stack, card
state and match scores. Battlefield cards follow their controller; public zones
follow their owner. Card types come from the verified immutable definition set.
Cards currently use text and state labels, without art or Oracle rules text.

Use the timeline, First/Previous/Next/Last buttons or game selector to navigate.
Arrow keys step, Home/End jump, and Space toggles playback while the filename field
is unfocused. Playback advances recorded frames every 650 ms; this clock never
affects engine or policy decisions. Player selection changes perspective.
**Private inspection** reveals recorded opposing hands and between-game decks;
turning it off clears any selected private card. No inspector data feeds a policy.
Wide windows place details beside the board. Narrow windows stack the sections and
scroll selected card/zone details into view.

The board/interaction spike retains **eframe/egui 0.37.0** for this client. It calls
the existing Rust presentation model directly, with the same UI code exercised by
accessibility-driven input tests and WGPU captures. The GUI dependencies are behind
optional `gui`/`gui-tests` features. No headless rule or policy depends on the toolkit.
The native X11 smoke probe renders the real eframe viewport, saves its pixels and
closes only its own window:

```sh
cargo run -p mtg-desktop --features gui-tests --example replay_window_smoke -- RECORDING.json 0 /tmp/magic-replay-window.png
```

Use a fresh output path. The recorded check ran in a private Xvfb display;
`artifacts/gui-spike/native-window.json` pins its input, probe and screenshot.
X11 and Wayland support compile, but Wayland runtime behavior, screen-reader
acceptance and desktop packaging remain unverified. This executable provides
read-only visual playback. The separate [live client](LIVE_CLIENT.md) now connects
human targeting/payment, mulligans, combat and sideboarding to the shared session.
Strict text-deck admission and input review are connected in that client. Qualified
release catalogs, complete featured/manual acceptance, polish and packaging remain
required for M6.

## Zone primitives (schema 2)

`scenario INPUT OUTPUT` inserts and moves objects and checks explicit assertions.
This is useful for identity and observation tests. `verify OUTPUT` re-executes
its canonical checkpoints. Older schema-1 recordings are rejected.

## Rules scenarios (input schemas 2–5, recording schema 26)

`rules-scenario INPUT OUTPUT` uses `mtg-cards`' immutable scenario definitions
and `mtg-core::game`'s priority/mana/stack slice. `rules-verify OUTPUT` requires
matching engine source, dependency lockfile and definition hashes, then replays
every decision, opening/resolution/priority/targeted-cast/turn prompt and assertion. Older recordings are incompatible.
These are source/content fingerprints, not a claim
of platform-specific binary attestation.

Supported setup: basic Mountains/Forests, Lightning Bolt, and the creature/stat
fixtures listed in mtg-cards, with positive initial life. Clear a Path is permitted
only as graveyard type metadata, not as a castable spell. Supported decisions: tap a controlled untapped Mountain
for red mana, cast the instant at a player or creature with explicit payment, and pass
priority. Two successive passes resolve the top spell. Two passes on an empty
stack reach the beginning-of-combat boundary. That boundary is not a game draw.
Life at or below zero after resolution produces a winner for this restricted
slice. Marked creature damage, lethal/zero-toughness state-based actions and
graveyard-type-derived stats are supported. Prevention, other continuous effects,
triggers and complete decks remain unsupported in this flow.

The shared inputs in `fixtures/rules` translate the intent of six original XMage
LightningBoltTest methods. Their source revision, method and MIT license are
retained. The original six-method suite was run before adaptation.

## Differential execution

```sh
python3 tools/run_xmage_damage.py
python3 tools/run_forge_damage.py
python3 tools/compare_damage_scenarios.py
python3 tools/update_reference_dispositions.py
```

The first two commands require the pinned checkouts and local Maven toolchain under
`.tmp`. Each verifies the upstream revision and absence of tracked source edits,
adds the project-owned Java adapter as an untracked test, and captures JUnit
results and hashes binding the adapter, input scenarios and exported states.
Only tracked upstream tests appear in the reference-source inventories.

The adapters reject scenarios outside their narrow supported shape. XMage's test
scheduler handles priority passing; Forge uses scripted targets, its cost-payment
engine and test stack resolver. Neither adapter exports a full priority loop.
The comparison therefore covers final life,
hand, graveyard, battlefield/tapped status, creature power/toughness/damage and stack size only. It does not yet
compare intermediate legal decisions, library state, arbitrary random outcomes,
or the complete engine state. Matching projections are evidence for these six
scenarios, not certification of Lightning Bolt or a complete deck.

The comparison command checks both Java receipts, pinned revisions, input/output
hashes, adapter source, logs and JUnit reports. It executes Rust, verifies Rust
replay, archives content-addressed recordings, and writes
`artifacts/differential/damage-comparison.json`. A mismatch returns failure.
The final command refreshes source-linked baseline dispositions and their comparison
hashes from the archived evidence. It does not infer full applicability or card support.

## Decision prompts and development policy

`Game::priority_prompt(actor)` returns available mana sources and instants payable
from the current pool. Mana must be floated first in this scenario interface.
`Game::cast_prompt(actor, spell)` then returns legal targets, the cost and available
mana without enumerating every target/payment combination. Both queries require
priority; `Game::act` revalidates submitted choices and leaves state unchanged on
rejection, including choices from stale prompts.

`mtg-policy::rules::DamagePolicy` demonstrates this interface with a fixed work
budget and actor-specific observations. It spends mana deterministically and aims
damage at the opponent. It is not a generalist bot. Tests cover legal controlled
lethal resolution, repeatable choices, exact generic/colored payment, exhausted
budgets and independence from the opponent's hidden card identities.

Rules recordings store an opening, priority or turn-decision prompt at each
active checkpoint. All are absent at a terminal outcome or damage-flow boundary.
These Rust prompts are not yet compared to Java legal-decision sets.


## Continuous turn scenarios

Input schema 3 accepts `flow: "Turns"`; omitted flow defaults to the original
`DamageBoundary`. Schema 2 cannot request turns. `Game::with_turns` starts from a
controlled first precombat-main setup with positive life and preexisting battlefield
objects; it is not an opening-hand or mulligan shortcut for release matches.
Libraries follow setup insertion order, top first. Hidden identities and library
order remain outside player observations.

`Game::decision_actor()` identifies the actor for the current decision. Query
`turn_prompt(actor)` first: attackers, blockers, combat damage, and cleanup discard
are mandatory turn actions before priority. Otherwise `priority_prompt(actor)`
includes mana sources, payable instants/creatures and playable lands. Creature
casting exposes a separate cost/payment prompt. Submitted decisions are transactional.

Supported mechanics include one land per turn, creature casting at sorcery timing,
untap/upkeep/draw, empty-library loss, combat, end and cleanup. Combat implements
summoning sickness, defender, flying/reach, vigilance, haste, menace, first/double
strike, trample, deathtouch, lifelink and indestructible. Multi-block damage uses
current CR 510.1c, without the old damage-assignment ordering requirement. Damage
assignments from both players resolve simultaneously before state-based actions.
Blocked status persists after blockers leave; blockers remain in combat after their
attackers leave. Cleanup discards to seven and removes marked damage.

These mechanisms are not complete card coverage. Triggers, replacement/prevention,
continuous-effect layers, alternative costs, planeswalker/battle attacks, multiple
blocks by one creature, pregame card abilities and match flow remain unsupported. The five named
combat fixtures in `turn_scenario_definitions` use pinned Oracle metadata; scenario
availability does not enable deck import or certify whole-card release support.

`fixtures/combat/firstStrikeBoth.json` adapts the original XMage test after running
its 16-case suite and the six-case LifelinkInCombatTest. It asserts marked damage
after first-strike and regular damage and retains both creatures in postcombat main.

```sh
python3 tools/run_reference_combat.py xmage
python3 tools/run_reference_combat.py forge
python3 tools/compare_damage_scenarios.py --family combat
python3 tools/update_reference_dispositions.py
```

Both combat adapters deliberately accept only this one nonbranching setup and
choice sequence. Forge uses its combat assignment/damage APIs with the unique
one-on-one allocation; XMage uses its scheduler. Final comparison has the same
projection limits as the six damage fixtures. Independent receipt paths prevent
mixing combat and damage evidence. The original 22-case combat baseline remains
separate from this one adapted case; its other cases have pending dispositions.


## Opening hands and London mulligans

Input schema 4 accepts `flow: "Opening"` with an `opening` object instead of a
prepared `setup`. It contains `starting_player`, the two starting `decks` in stable
pre-shuffle order, and explicit `random_outcomes`. The starting-player choice is
already determined under CR 103.1; match-level chooser selection is unfinished.

`Game::start` initializes life at 20, shuffles both libraries, draws seven, and
requests declarations in starting-player order. Each Fisher–Yates shuffle consumes
outcomes with descending exclusive bounds `deck_size, deck_size - 1, ..., 2`.
Players redraw only after all required declarations. Both redraws and random-tape
consumption are one atomic state transition. A bad or exhausted tape is a technical
error, never a game draw. The policy never receives this tape or library order.

After each mulligan, the player bottoms exactly the number of cards matching their
mulligan count, in their chosen top-to-bottom order, then makes the next declaration.
This follows CR 103.5 directly rather than shortcutting bottom choices until keep.
A player who keeps cannot mulligan again; two-player Legacy has no free first
mulligan, and the seventh mulligan leaves a zero-card hand. After both players keep,
the same game enters the first upkeep and skips the starting player's first draw.

`Game::opening_prompt(actor)` supplies the authoritative declaration/bottom choice.
`mtg-policy::opening::LandCountPolicy` uses only the actor's view and public basic-land
metadata, under a deterministic work budget. It is a development opening strategy,
not complete archetype planning. The old independent policy-only mulligan validator
was removed; all choices now go through `Game::act`.

The rules constructor accepts libraries with at least seven supported cards for
controlled tests. It does not certify constructed-deck legality: production callers
must still pass the strict catalog/import validator. Fixture-only card definitions
are rejected. Companion, Leyline, Serum Powder and other pregame abilities remain
unsupported and must be implemented before their scoped decks can be certified.

`fixtures/opening/londonMulliganIntoFirstTurn.json` records a controlled shuffle,
one mulligan, bottom choice and first main phase. `artifacts/opening-replay.json`
points to its verified content-addressed Rust recording. No opening differential
comparison is claimed yet. Original XMage LondonMulliganTest (seven cases) and
Forge OpeningHandTest (13 cases) passed and have separate archived baseline receipts
and pending per-case dispositions. Forge's suite tests policy behavior, not the
full opening rules state machine.


## Spell resolution and private library choices

The core now executes non-targeted spell instructions without granting priority
between instructions. `resolution_prompt(actor)` exposes a pending choice only to
the resolving spell's controller; other observations show its public identity and
controller without leaking looked-at library cards. `decision_actor()` follows the
resolving controller even when that player is not active. `CostPrompt` supplies
cost/payment information for `CastSpell`; sorceries require ordinary sorcery timing.

Implemented instructions draw one card at a time, return chosen hand cards to the
library top in order, privately look/reorder, split looked-at cards between hand and
library bottom, and optionally shuffle. Pending choices are transactional. Invalid
partitions, duplicate/stale objects and exhausted shuffle tapes leave state unchanged.
A failed draw is remembered and causes a loss at the next state-based-action check,
after the spell finishes, even if its later instructions refill the library.
Putting cards into hand with Stock Up is not drawing cards and does not cause an
empty-library loss by itself.

Controlled definitions now include Brainstorm, Ponder and Stock Up, grounded in
`data/references/cantrip-fixtures.json`. Counterspell targets only stack spells;
it removes a countered spell before resolution, while a counterspell whose target
has left the stack resolves without effect. Tests include countering a counter,
a nonactive player's Brainstorm response, short/empty libraries and private looks.
These scenarios do not certify the cards against draw replacement effects,
triggers, uncounterable effects or the full selected pool.

Prepared scenarios can supply `random_outcomes` with schema 5 and `flow: "Turns"`.
Opening scenarios retain their tape inside `opening`; ambiguous tape locations are
rejected. Recording schema 6 includes resolution prompts and fingerprints the new
resolution module. `fixtures/cantrips/ponderExplicitShuffle.json` verifies an explicit
shuffle and draw; `artifacts/cantrips-replay.json` points to current Rust evidence.
No three-engine cantrip/counterspell comparison is claimed yet.


## Counterspell differential fixture

`fixtures/counter/counterLightningBolt.json` scripts Counterspell responding to
Lightning Bolt with exact payments and priority passes. Both reference adapters
reject input outside that single supported shape. XMage uses its scheduler and
Forge uses its cast/payment and stack APIs. The final projection agrees across
Rust, XMage and Forge, with verified Rust replay:

```sh
python3 tools/run_reference_combat.py xmage --family counter
python3 tools/run_reference_combat.py forge --family counter
python3 tools/compare_damage_scenarios.py --family counter
```

Evidence is in `artifacts/differential/counter-comparison.json` and separate
counter-family receipts. Receipt validation binds adapters, exact inputs, response
files, logs and JUnit reports. Tests reject damage inputs or unrelated execution
logs against these receipts. Original XMage CounterspellTest's four methods also
passed; they use split spells and spell copies that remain unsupported in Rust.
They are archived as pending dispositions, not claimed as adapted cases.


## Intrinsic dual-land mana

`Definition::TypedLand` records the basic land subtypes of nonbasic lands whose
only abilities are intrinsic mana abilities. The ten original dual lands are
available as controlled scenario definitions, grounded in pinned Oracle metadata
in `data/references/dual-land-fixtures.json`. They enter untapped, count toward the
one-land-per-turn limit, and are recognized as lands by graveyard type counting
and the development opening policy.

`priority_prompt` lists available mana source identities; `mana_prompt(actor,
source)` supplies the legal colors. Submit `TapLand { source, mana }` for a typed
land. Activation validates control, zone, untapped status, intrinsic color and
pool capacity before mutation; it resolves immediately without using the stack
and leaves priority with the actor. The old `TapForMana` action remains for basic
land fixtures. The damage-only policy does not plan colors; controlled self-play uses the staged
mana choice described below.
Fetch abilities, shockland entry choices, land-type changing effects and full
card/deck certification remain pending. Replay fingerprints include `lands.rs`.


## Controlled self-play mana decisions

The runner routes a source selected by `ControlledPolicy` through the engine's
`mana_prompt` before requesting a color. The policy receives a `Prompt::Mana` and
chooses a color missing from the costs of cards in its own visible hand, falling
back to the first legal color when no colored requirement is missing. Immutable
card costs are initialized from definitions; hidden hands, library order and game
randomness are never supplied to the policy. This is a deterministic development
heuristic; sequencing and archetype-specific mana planning remain unfinished.

The same staged routing handles basic lands and original duals. All prompt stages
share one fixed per-decision work budget. If selecting a color exhausts the budget,
no activation is submitted and the game is unchanged. Runner regressions exercise
autonomous Brainstorm games using four blue duals, repeated traces and replay
verification, alongside the existing generated combat and opening-flow games.
These controlled fixtures do not fulfill the complete scoped-deck matchup gate.


## Fetch abilities and private search (recording schema 7)

`fixtures/fetch/floodedStrandToTundra.json` activates a fetchland, passes priority,
selects a typed dual privately, and shuffles with explicit outcomes. `ActivateFetch`
pays costs before priority returns. The stack entry is an `Ability` with a fresh
identity and source information; it is not another physical card. `SearchLand`
accepts one eligible object or no object. Search plus mandatory shuffle commits
atomically; invalid selections or random-tape exhaustion leave the choice pending.

`Counter` targets spells only; `CounterAbility` targets implemented stack abilities
only. Mana abilities do not enter the stack and cannot be targeted. Recording schema
7 is intentionally incompatible with older recordings; regenerate their evidence
from the original input fixtures. The source fingerprint includes the land module.

The three fetch-family fixtures now compare the after-activation and final public
projections in Rust, XMage and Forge, including library sizes.
Search restrictions, triggered search/shuffle events, replacement effects and other
entry behaviors require future scenarios before full card validation.


Run the fetch reference family and verify its evidence:

```sh
python3 tools/run_reference_combat.py xmage --family fetch
python3 tools/run_reference_combat.py forge --family fetch
python3 tools/compare_damage_scenarios.py --family fetch
```

The hash-locked adapters explicitly select Tundra, decline a qualified search, or
cast Stifle in response. XMage's test driver rejects its generic skip token for a
min-one qualified search, so the project-owned player driver returns a cancellation
for that search choice (CR 701.23b). Forge's scripted controller is retained for the
searching player during stack resolution. Neither reference engine's tracked rules
or card sources is modified. Different fixture bytes are rejected until the adapter
is extended and rerun.

The activation checkpoint compares life, zones, tapped status, stack size and
library sizes before any response or search resolution. The final checkpoint uses
the same projection. Library order and Java shuffle outcomes are deliberately not
compared; Rust alone consumes and verifies the supplied random tape. The result
is evidence for those projections, not complete legal-decision equivalence.


## Wasteland targeted ability (recording schema 8)

`fixtures/lands/wastelandDestroysDual.json` checks an immediate sacrifice followed
by destruction after both players pass. `fetchRespondsToWasteland.json` activates
the targeted fetchland, finds Tundra and then removes the now-illegal Wasteland
ability from the stack without destroying Tundra. `stifleWasteland.json` counters
the ability while preserving the sacrificed source in its owner's graveyard.
These are project-owned scenarios derived from the pinned Oracle text and rules
113.7a, 205.4c, 602.2, 608.2b and 701.8. All three now run in Rust, XMage and Forge
with matching activation and final public-state projections. The exact-hash
Java adapters schedule the fixture actions through the original card abilities;
they do not modify the reference engines or synthesize their final state.

The card integration tests additionally check self-targeting, basic/hidden-zone
exclusion, payment by tapping for colorless mana, stale or tapped sources, and
Counterspell/ability separation. Replay tests compare the exact public zones and
reject changes to the target or the offered ability sources. The autonomous
runner chooses an opposing nonbasic land using only its actor observation and
staged engine prompts. It preserves its own lands when there is no opposing
candidate. This is a development policy, not a strategic performance claim.

Run `cargo test -p mtg-cards --test wasteland` for the card cases and
`cargo test -p mtg-replay wasteland` for source-bound replay checks. To produce
an inspectable recording, use `mtg-runner rules-scenario INPUT OUTPUT` followed
by `mtg-runner rules-verify OUTPUT` with one of the three inputs above and a new
output path. Current recordings are indexed in
`artifacts/land-replays/manifest.json`. Schema 7 recordings are incompatible.


To reproduce the Wasteland differential evidence:

```sh
python3 tools/run_reference_combat.py xmage --family lands
python3 tools/run_reference_combat.py forge --family lands
python3 tools/compare_damage_scenarios.py --family lands
```

The comparison includes both players' life, hands, graveyards, battlefield names
and tapped state, creature stats/damage, library sizes and stack size immediately
after activation and at the end. It does not compare the complete legal-action
sets, every intermediate state, stack target identities or shuffle order. The
report is `artifacts/differential/lands-comparison.json`. Evidence tests reject
unrelated input families, corrupt execution receipts, and activation-state
mismatches even when final states still match. No whole-card support promotion
follows from these three cases.


## Targeted exile and life gain

The three `fixtures/removal` inputs cover Swords to Plowshares exiling opposing
Grizzly Bears, exiling one's own Craw Wurm, and failing to resolve after Lightning
Bolt kills the target in response. Life is gained from the last battlefield power
by the creature's controller. The spell's graveyard transition occurs afterward.
The rules tests additionally cover negative power, indestructible, changed power,
previous controller, capacity rollback and removal from combat.

```sh
cargo test -p mtg-cards --test removal
python3 tools/run_reference_combat.py xmage --family removal
python3 tools/run_reference_combat.py forge --family removal
python3 tools/compare_damage_scenarios.py --family removal
```

Both Java adapters bind the exact input hashes and execute original card code.
The comparison captures life, hands, graveyards, battlefield/tapped state,
creature stats/damage, stack and library sizes, and exile names grouped by owner.
It checks the after-cast checkpoint as well as the final state. Evidence tests
reject missing exile transitions and a mismatched cast checkpoint even when
other fields agree. The report and content-addressed Rust recording paths are
in `artifacts/differential/removal-comparison.json`. This does not compare every
legal action, stack target identity or intermediate state, and does not establish
full Swords support in arbitrary scoped-deck interactions.


## Daze and resolution payment (recording schema 9)

`fixtures/daze/dazeDeclined.json` returns an Island as Daze's casting cost, then
declines the {1} payment and counters Lightning Bolt. In
`dazePaidWithLandMana.json`, Bolt's controller taps a Forest while Daze is resolving,
pays {1}, and Bolt subsequently resolves. Daze's controller and the payment actor
are different players. The pending prompt and actor-visible mana state are bound
to replay; no priority prompt exists during payment.

Run `cargo test -p mtg-cards --test daze` for ordinary/alternative payment,
tapped dual eligibility, invalid-cost rollback, in-resolution mana activation,
optional refusal and counter responses. Replay tests verify both scenarios and
reject a substituted actor or altered mana checkpoint. A controlled internal test
checks that an Island controlled by one player returns to its owner's hand;
this is not support for a control-changing card. Policy tests finish deterministic
self-play both with and without a spare land to pay the tax.

Use `mtg-runner rules-scenario INPUT OUTPUT` and `rules-verify OUTPUT` to reproduce
these recordings. `artifacts/daze-replays/manifest.json` indexes current
content-addressed outputs. Both cases also agree with the pinned XMage and Forge
engines; the complete comparison report is artifacts/differential/daze-comparison.json.
The new resolution payment support covers the implemented land mana abilities;
it does not yet provide general mana activation during spell-cost payment.


To reproduce Daze's reference comparison:

```sh
python3 tools/run_reference_combat.py xmage --family daze
python3 tools/run_reference_combat.py forge --family daze
python3 tools/compare_damage_scenarios.py --family daze
```

The adapters select the engine's original alternative cost and supply the player's
pay/decline choice. Return-to-hand, mana activation, payment and countering execute
through original engine code. XMage's driver uses a non-target choice for the land
return. Forge uses its original alternative-cost generation and CostPayment path.
Both record the tax actor/cost; full public projections are compared immediately
after the alternative cast and at completion. A final match cannot hide a missing
returned Island or the wrong player being asked to pay. This does not compare all
intermediate legal decisions or all mana-pool values during resolution.


## Force of Will compound alternative cost

`fixtures/force/forceCountersBolt.json` pays one life and exiles Brainstorm to
counter Lightning Bolt. `forceIsCountered.json` counters Force itself and confirms
that both costs remain paid when Bolt resolves. `forcePaysLastLife.json` stops at
the caster's loss after paying the last life, with both spells still on the stack.
Exiled cards are public to both players and receive fresh object identities.

Run `cargo test -p mtg-cards --test force_of_will` for card eligibility, ordinary
mana payment, life payment and counter responses. Core casting tests additionally
force identity exhaustion after exile but before stack entry, proving rollback
includes life, zones, identities and stack. Replay checks reject changed cost
checkpoints; policy tests submit the same actions and cannot partially commit
an alternative cost on work-budget failure.

The schema-12 recording format includes the alternative payment
variant and its observations. Current recordings are indexed in
`artifacts/force-replays/manifest.json`. Generate them with `rules-scenario` and
check with `rules-verify`. Both pinned Java engines run all three inputs using
their original card and cost implementations:

```sh
python3 tools/run_reference_combat.py xmage --family force
python3 tools/run_reference_combat.py forge --family force
python3 tools/compare_damage_scenarios.py --family force
```

The comparison deliberately exits 1: two complete projections match, while the
last-life case has one retained difference at `/stack_size` (Rust/XMage 2,
Forge 1). The report includes exact JSON-pointer differences; it does not waive
the mismatch. All three agree on the after-cast state, including both spells on
the stack, the paid life and exiled Brainstorm, and on the final winner and other
projected fields. Mutating cost or outcome evidence still fails regression checks.

At pinned Forge revision `75a77f431f84c32dda05c43a44980acbaef872f0`,
`GameAction.checkGameOverCondition` calls `Game.onPlayerLost`, which unconditionally
calls `MagicStack.removeInstancesControlledBy` before recording game over. This
removes Force's stack instance even in a two-player game. The adapter asserts
that Bolt remains pending, neither graveyard contains a spell, and the caster has
lost at zero life. Rust and XMage retain both terminal stack instances. The pinned
rules' 104.1 immediate game end supports stopping before either effect resolves;
post-game storage conventions are not a reason to change live-game stack rules.
This diagnosis concerns only this terminal case, not multiplayer elimination.

Colors currently come from supported ordinary mana costs, so this evidence does
not cover color indicators, devoid, continuous color changes, cost modifiers,
life-payment restrictions, or exile replacement effects.


## Entry triggers and surveil (recording schema 22)

`fixtures/surveil` contains `surveilKeepTop`, `surveilToGraveyard`,
`fetchThenSurveil`, and `stifleSurveil`. Run them with `rules-scenario` and verify
the output with `rules-verify`; current content-addressed outputs are indexed in
`artifacts/surveil-replays/manifest.json`. All four projections agree with the
pinned XMage and Forge adapters. Oracle text and identity provenance for all ten
surveil duals are pinned in `data/references/surveil-land-fixtures.json`.

`cargo test -p mtg-cards --test surveil_lands` covers all ten printed mana pairs,
tapped entry, optional/private choices, partial/empty libraries, ordering and
invalid partitions, fetch/shuffle timing, Stifle, and source destruction. The
core trigger tests use explicit synthetic entry fixtures to exercise APNAP
ordering, allocation rollback and triggers waiting through a pending resolution
and losing SBA. The synthetic fixtures do not add abilities to real card support.

`Action::OrderTriggers` lists every pending ability controlled by the actor in
bottom-to-top stack order. `TriggerPrompt` exposes independent ability identities,
controller, source identity/name and supported instructions. Ordinary priority is
unavailable while ordering. `SpellKind::TriggeredAbility` is a non-card stack
entry and resolves independently of its source. Only targetless self-entry
triggers are generated by current card definitions. Initial battlefield setup
represents existing permanents; it does not synthesize entry events.

`ResolutionPrompt::Surveil` privately supplies the looked-at cards.
`ResolutionChoice::Surveil` partitions all of them into `graveyard` and `top`
(top-first). The same instruction supports N cards; the lands use one. The policy
keeps the cards in their current order. No priority or SBA interrupts resolution.
Schema 11 includes trigger prompts and required-attack choices, and hashes both
the trigger and characteristic modules. Old schema-9 and schema-10 recordings
are incompatible and must be regenerated from their input scenarios.

Run the reference cases and compare them with:

```sh
python3 tools/run_reference_combat.py xmage --family surveil
python3 tools/run_reference_combat.py forge --family surveil
python3 tools/compare_damage_scenarios.py --family surveil
```

The comparison checks the public state after entry with the surveil trigger still
pending, the private resolution actor/card actually offered, and final life,
zones, tapped status, creature characteristics, stack and library sizes. Stifle's
case must never reach a surveil choice. It does not compare every priority decision
or the complete private library order. The adapters use unmodified card and rules
implementations, with scripted player choices and controlled shuffle outcomes.

For `fetchThenSurveil`, the remaining library starts Bolt/Island and must shuffle
to Island/Bolt. XMage's player shim selects a seed proven to yield the one required
Fisher-Yates index (zero), calls the original shuffle, and asserts the full resulting
order. Forge's existing `cheatShuffle` controller hook supplies that permutation
after asserting the same two-card set. Neither adapter replaces the search,
entry trigger, or surveil effect. Both assert that the trigger is pending before
the surveil callback; the comparison confirms that the callback sees Island.

The seven original XMage `SurveilTest` cases run separately and are recorded in
`artifacts/reference-tests/xmage-surveil-baseline-result.json`, with source, log
and JUnit hashes and per-case dispositions. Their out-of-pool cards and attack
triggers are not claimed as implemented by the shared land scenarios.


## Channeler cast triggers and delirium (recording schema 22)

`fixtures/channeler/channelerSurveilDelirium.json` casts Bolt, resolves the
Channeler trigger first, and mills the fourth graveyard type. Channeler becomes
3/3 while Bolt is still pending. `channelerStifled.json` counters that trigger,
retains the top library card, and resolves Bolt without enabling delirium.
`channelerMustAttack.json` records an obligatory attack and the absence of a legal
block by a creature without flying or reach. These Rust fixtures are indexed in
`artifacts/channeler-replays/manifest.json`; all three agree with the pinned
XMage and Forge adapters in `artifacts/differential/channeler-comparison.json`.
Pinned Oracle identity/text is in `data/references/channeler-fixture.json`.

Run `cargo test -p mtg-cards --test channeler`. Additional core tests cover
controller versus owner, conditional bonuses reverting after a graveyard change,
marked damage becoming lethal, identity exhaustion after paying casting costs,
and a last-life alternative cast ending the game before its queued trigger can
be stacked. The controller/graveyard mutations are synthetic internal fixtures.
The runner tests a complete, deterministic controlled game with two Channelers,
explicit trigger ordering and legal mandatory attacks; it is not a scoped deck.

`CreatureAbilities::cast_triggers` supports targetless triggers on the controller's
own casts, with `CastFilter` distinguishing any spell from a noncreature spell.
Triggers are captured after casting completes, before SBAs, and use the existing
APNAP ordering and independent ability identities. They are not emitted by stack
resolution, land play or activation. `ConditionalCreatureEffect` currently
supports a self-modifier conditioned on the controller's graveyard card-type
count. This does not implement general layers, dependencies or ability-removal
interactions. `AttackPrompt.required` contains eligible attackers whose supported
requirements must be obeyed, after tapped/sickness/defender restrictions.

Schema 11 adds that required-attacker observation and hashes
`game/characteristics.rs`; schema-10 recordings must be regenerated. Replay tests
reject altered cast-trigger stacks and removed attack requirements. Five original
XMage `DeliriumTest` cases are archived separately with source, log and JUnit
hashes in `artifacts/reference-tests/xmage-delirium-baseline-result.json` and
per-case dispositions. Passing those original tests does not certify their
unsupported tokens, Auras or other cards in Rust.


Run the Channeler reference comparisons with:

```sh
python3 tools/run_reference_combat.py xmage --family channeler
python3 tools/run_reference_combat.py forge --family channeler
python3 tools/compare_damage_scenarios.py --family channeler
```

Both Java adapters reject changed fixture bytes using their SHA-256 allowlist.
They use original card definitions, cast-trigger dispatch, surveil effects and
conditional characteristics. The cast scenarios compare the public board with
the spell and trigger pending, the board after surveil or Stifle with Bolt still
pending, the actual surveil actor/card request (absent when Stifled), and final
zones, life, creature characteristics, tapped status, stack and library sizes.

The combat fixture compares eligible and required attackers and legal blocker
pairs. XMage supplies its original forced-attacker map and declares Channeler
automatically without a scripted attack. Forge rejects the empty attack using
its original attack-constraint validator, accepts the single Channeler attack,
and checks Bears against its original blocker validator. Inferring the required
attacker from the invalid empty declaration is valid only for this exact
single-candidate fixture. The adapters do not implement combat requirements or
flying themselves. This does not certify general coupled attack restrictions,
attack costs, all priority decisions, multiplayer rules, or complete decks.


## Unholy Heat and resolution-time delirium (recording schema 22)

`fixtures/heat/heatNoDelirium.json` puts land, sorcery and creature cards in the
caster's graveyard. Heat deals two to Craw Wurm, then enters the graveyard; it
does not supply its own fourth type before damage. `heatSurveilDelirium.json`
adds Channeler and surveils an instant before Heat resolves, so six damage kills
Wurm. `heatStifled.json` counters that trigger; Wurm survives with two marked
damage. Channeler becomes 3/3 only after Heat itself reaches the graveyard in
that last case. The independently observed private request is absent when Stifled.

```sh
cargo test -p mtg-cards --test unholy_heat
python3 tools/run_reference_combat.py xmage --family heat
python3 tools/run_reference_combat.py forge --family heat
python3 tools/compare_damage_scenarios.py --family heat
```

All three projections agree. Evidence is indexed by
`artifacts/heat-replays/manifest.json`, with pinned Oracle text in
`data/references/unholy-heat-fixture.json`. The adapters use original Unholy Heat
and Channeler implementations and reject changed fixture hashes. Comparisons
include the pending spell/trigger stack, the post-trigger board before damage,
private surveil actor/cards, library sizes and final public state. Rust's exact
six-damage assertion uses an explicitly modified indestructible creature fixture;
the shared Java six-damage scenario instead observes the Wurm dying. Neither
result certifies general damage replacement/prevention or planeswalker targets.

`DamageAmount` evaluates conditions through the same controller-graveyard helper
as conditional creature characteristics. Target legality is rechecked before
computing damage. Conditional damage originally retained schema 11's shape; schema 12 now also
records artifact abilities and delayed triggers. Source and definition hashes
invalidate previous recordings, which have been regenerated. New enum variants
do not imply support for planeswalker objects or loyalty damage.


## Bauble private looks and delayed draws (recording schema 22)

`fixtures/bauble/baubleLookOpponent.json` sacrifices Bauble, privately looks at
Lightning Bolt in the opponent's library, then draws Ponder for the ability's
controller in the opponent's next upkeep. The looked-at Bolt remains in place.
`baubleEmptyTarget.json` targets an empty opposing library but still schedules
the draw. `baubleStifleActivation.json` counters the initial activation, so no
look or delayed draw is created. `baubleStifleDelayed.json` allows the private
look, then counters the independent draw trigger at the next upkeep. No cost is
refunded in either case. All four fixtures stop during upkeep before the normal
draw step and are indexed in `artifacts/bauble-replays/manifest.json`.

Run `cargo test -p mtg-cards --test bauble`. Additional tests cover an empty draw
causing a loss at resolution, activation during an existing upkeep waiting for
the following turn, APNAP ordering of three delayed triggers, Counterspell versus
Stifle target legality, newly cast artifacts activating immediately, Channeler
cast triggers and artifact sacrifice enabling delirium, and transactional identity
exhaustion. Core fixtures manipulate the allocator/phase only to exercise rollback.

`ResolutionPrompt::LookAtLibrary` is visible only to the resolving ability's
controller. `AcknowledgeLook` continues the same resolution without moving cards
or granting priority. The opponent's ordinary observation contains no looked-at
card name. `DelayedTrigger` exposes only the source, captured controller, creation
turn and instructions; it is removed when queued on the next turn's upkeep, so
countering it cannot make it recur. Multiple triggers use the existing explicit
controller ordering and APNAP stack placement. Policy and replay tests exercise
both the private acknowledgement and delayed draw, including tamper rejection.

Schema 12 adds the delayed-trigger observation and artifact activation candidates
and includes `game/artifacts.rs` in the engine hash. Old schema-11 recordings are
rejected; all existing differential recordings have been regenerated. All four
scenarios agree with the pinned XMage and Forge adapters in
`artifacts/differential/bauble-comparison.json`.
Pinned text is in `data/references/bauble-fixture.json`. General artifact animation,
extra/skipped upkeeps, target-player protection and draw replacement/prevention
are not supported by this slice.


Run the independent Bauble comparisons with:

```sh
python3 tools/run_reference_combat.py xmage --family bauble
python3 tools/run_reference_combat.py forge --family bauble
python3 tools/compare_damage_scenarios.py --family bauble
```

The adapters hash-guard the exact four inputs and use original Bauble/Stifle
cards and effects. They capture public state immediately after paying the
activation cost, after that activation resolves or is countered, on entering
turn 2 upkeep with the delayed trigger pending, and after the draw or counter.
Turn number, active player, phase and pending stack controllers are compared at
those boundaries. Final state remains in upkeep, before the normal draw step.

Private-look evidence comes from XMage's `lookAtCards` callback and Forge's
controller `reveal` callback used by `PeekAndRevealEffect`; callbacks to the
opponent fail the adapters. The nonempty look captures actor, library owner and
card names. Both references also invoke a callback for the empty library, which
contains no cards and normalizes to no request because Rust does not require an
acknowledgement for an empty look. The empty-target scenario still compares its
created draw trigger and resulting hand. This is explicit UI-event normalization,
not equivalence of every callback or priority decision.

XMage's scheduler stops after executing turn 2 upkeep. Forge's
`devAdvanceThroughTurnEnd(UPKEEP, null)` runs the original phase processing,
including the cleanup callback that registers Bauble's next-turn trigger, then
stops before resolving that trigger. The adapter performs original stack
resolution or casts Stifle at that point. It neither inserts a draw effect nor
manually constructs the delayed trigger. Other timing and replacement
interactions listed above remain outside these four comparisons.

## Boomerang Basics and Flow State (recording schema 22)

`fixtures/lessons/` contains six shared Rust/XMage/Forge scenarios:

- `bounceOwn`: returns the caster's creature and draws a card.
- `bounceOpponent`: returns the opponent's creature without drawing.
- `bounceGone`: a responding Lightning Bolt removes the target; no draw occurs.
- `flowOne`: chooses one of three cards, with no graveyard condition satisfied.
- `flowTwo`: chooses two with an instant and sorcery already in the graveyard.
- `flowSurveil`: Channeler mills a sorcery before Flow State checks the condition.

Run any input with `mtg-runner rules-scenario INPUT OUTPUT`, then
`mtg-runner rules-verify OUTPUT`. Content-addressed recordings and input hashes
are listed in `artifacts/lesson-replays/manifest.json`. Replay tests inspect the
private selection actor, card names and required count, ensure the opponent's
observation does not reveal the cards, and reject tampered observations/prompts.
The final assertions cover hand/library sizes, life, progress and stack size.

Card tests additionally cover creature/artifact targets, sorcery timing, illegal
target/payment rollback, fresh returned identities, empty-library draw loss,
controller/owner differences, resolution allocation rollback, wrong selection
partitions, short libraries and the chosen bottom order under remaining cards.
The development policy prefers enemy bounce targets but allows a friendly target
when no enemy target exists; Flow State uses the existing bounded selection policy.

Schema 13 replaces the targeted stack kind named `Instant` with `Targeted` and
adds conditional resolution instructions. Earlier schemas are rejected by the
current verifier. All existing differential comparisons and linked manifests
have been regenerated. All six scenarios agree with pinned XMage and Forge in
`artifacts/differential/lessons-comparison.json`. They establish controlled
behavior, not whole-card or full-deck support.


Run the original-card adapters and comparison with:

```sh
python3 tools/run_reference_combat.py xmage --family lessons
python3 tools/run_reference_combat.py forge --family lessons
python3 tools/compare_damage_scenarios.py --family lessons
```

The adapters hash-guard the six exact inputs and use original card implementations,
cost payment, stack resolution and Channeler triggers. They capture public state
after casting, after the Bolt response or Channeler trigger, and after the spell
finishes. Flow State's selected count and candidate cards come from the actual
XMage `chooseTarget` and Forge `chooseEntitiesForEffect` callbacks. The adapters
supply scripted choices through those callbacks; they do not choose the conditional
branch or insert cards into hand themselves. The selection actor must be player A.
Surveil candidates also come from the original engine callback.

Final library order is asserted in both Java adapters and separately in Rust card
tests. Library sizes are compared in the shared projection; hidden library order,
all legal choices, replacement effects and general permanent/token interactions
are outside this comparison. Python regression tests mutate raw branch counts,
selection actor/card names, the after-surveil graveyard, the removed-target state
and final library size, and require comparison failures against both references.


## Cori-Steel Cutter (recording schema 22)

Six shared Rust/XMage/Forge cases are archived through `artifacts/cutter-replays/manifest.json`:

- `cutterAttach` and `cutterDecline`: the second spell creates a Monk and the
  controller accepts or declines attachment; the Monk has no prowess bonus from
  the creating spell.
- `cutterProwess`: a third noncreature spell triggers the existing Monk and makes
  the attached token 3/3 for the rest of the turn.
- `cutterBounceToken`: Boomerang returns the caster's token and draws a card; the
  token ceases to exist and Cutter becomes unattached.
- `cutterEquip`: after declining the free attachment, the controller pays the
  equip cost and resolves the targeted ability.
- `cutterStifled`: Stifle counters flurry; the second spell remains cast and
  resolves without creating a token.

Replay tests bind cast counts, token markers and the optional-attachment prompt,
and reject tampering. Card/core tests cover haste, creature versus noncreature
casts, both players' turns, source/controller changes, spell-count and object-ID
capacity rollback, equipment movement, token bounce/exile, and prowess/damage
cleanup. Policy self-play also covers a blocked Monk assigning trample damage.

Schema 14 adds public token/attachment fields, turn spell counts and equip
candidates. Temporary modifiers and token identity participate in authoritative
state hashes; `game/equipment.rs` participates in the engine source hash. Earlier
recording schemas are rejected. All previous differential records and their
manifests have been regenerated. All six Cutter scenarios agree with the pinned
Java references. Broader interactions listed in STATUS remain pending; these cases
do not certify the complete card.


Run the Cutter differential checks with:

```sh
python3 tools/run_reference_combat.py xmage --family cutter
python3 tools/run_reference_combat.py forge --family cutter
python3 tools/compare_damage_scenarios.py --family cutter
```

The original flurry and prowess triggers determine all stack entries and bonuses.
The adapters record original optional-attachment callbacks and supply only the
scripted accept/decline choice. Equip uses its original targeted ability and mana
payment. Token disappearance after Boomerang and the Stifle counter use original
zone-change/SBA and counter rules. Comparisons include final public state, token
markers and attachment names, library sizes and per-player cast counts, plus the
second-cast/flurry and third-cast/prowess checkpoints where applicable.

XMage's test scheduler waits on A between casts. In the Stifle scenario B passes
exactly the first Bolt resolution, then casts Stifle on the flurry ability. A
wait-for-empty command for B can accidentally wait through the second cast too,
because the active player receives priority first. This is adapter scheduling,
not a rule change. Forge explicitly resolves one original stack object at each
checkpoint. No adapter constructs a token or applies a prowess bonus itself.

These six cases do not compare combat or exhaustive legal choices. Rust card and
self-play tests separately cover haste, trample, cleanup and other interactions.


## Stormchaser’s Talent

`fixtures/talent/` contains six schema-5 inputs with schema-16 recordings in
`artifacts/talent-replays/manifest.json`. Both pinned engines independently execute
all six and compare through `tools/compare_damage_scenarios.py --family talent`.

- `talentEntry` and `talentEntryStifled`: the enchantment resolves, then its entry
  trigger creates one 1/1 Otter or is countered. Compare the entry checkpoint.
- `talentReturn`: level 2 is activated with four Islands. The target callback
  offers the controller's Bolt and Ponder, excluding the opponent's Bolt and an
  artifact. Ponder is selected and returns to hand with a new object identity.
- `talentLevelStifled` and `talentReturnStifled`: countering the level activation
  leaves level 1; countering its subsequent return trigger leaves level 2 and the
  targeted Bolt in the graveyard.
- `talentLevelThree`: spend four then six blue mana to reach level 3; Bolt creates
  an Otter, then casting Bauble boosts that Otter through prowess without creating
  another. The Mountain is reserved for Bolt in all three implementations.

Public projections include Class levels, token markers and activation/entry/level-2
states. XMage captures its original graveyard-target chooser; Forge captures the
original simultaneous-trigger decision callback and queries the ability's actual
legal targets before submitting the scripted choice. Neither adapter changes the
Class level, moves the returned card or creates a token itself. XMage's Stifle
entry target uses the original stack display's `{this}` placeholder. Level 3's
final creature power is compared; exhaustive legal actions and all intermediate
priority windows are not.

Rust tests additionally cover APNAP ordering across targeted triggers, source
identity/control changes, stale graveyard identity, transaction rollback on
allocation failure, bounce/recast, timing, and autonomous payment/target selection.


## Seeded featured main-deck trials

`fixtures/self-play/featured-izzet-mirror.json` has the exact featured main deck
in both seats and no prefilled random outcomes. It is input to `seeded-self-play`,
which generates outcomes for the actual shuffle bounds and exports them into a
normal schema-16 recording. Supplying both a seed and explicit outcomes is rejected.
The algorithm is `sha256-counter-le64-rejection-v1`: hash the domain
`Magic_AI game random v1` followed by NUL, then the little-endian u64 seed and counter;
interpret the first eight digest bytes as little-endian u64. Reject words below
`2^64 mod bound`, then reduce modulo the bound. Increment the counter for every
word, including rejected ones. Only successful, committed game actions advance
the stored generator and tape. The policy receives neither generator nor tape.

`tools/run_featured_self_play.py` validates fixture counts against the source deck,
runs paired starting seats, archives full gzip recordings with fixed compression
timestamps, and verifies both ordinary replay and a repeated policy run from each
seed. Its manifest records limits and execution/source hashes. Failures remain
technical incidents without a game result; missing or duplicate trial entries
cannot produce a complete receipt. These games do not replace independent
reference comparisons or the complete matchup qualification review.


## Ponder and Brainstorm reference fixtures

`fixtures/cantrips/*.json` contains eight schema-5 Turns fixtures. Run both original
engine adapters and then the comparison:

```sh
python3 tools/run_reference_combat.py xmage --family cantrips
python3 tools/run_reference_combat.py forge --family cantrips
python3 tools/compare_damage_scenarios.py --family cantrips
cargo test -p mtg-runner --test cantrips
```

The comparison exits 1 for the three preserved XMage terminal-cleanup differences;
this is expected evidence, not a green qualification gate. `ponderReorder`,
`ponderExplicitShuffle`, `ponderShuffle`, `ponderShort` and `brainstormReturn`
match completely. `ponderEmpty`, `brainstormOne` and `brainstormShort` agree on
choices, state just before loss processing and winner, then differ in XMage's
cleared graveyard/library. The diagnosis is
`artifacts/differential/cantrips-terminal-diagnosis.json`.

Ponder compares the actual original look callback, chosen top-first order and
shuffle decision. Brainstorm compares initial private hand candidates and the
ordered selection; XMage's sequential single-card callbacks are aggregated into
top-first order. Both reference adapters assert remaining library order; the Rust
integration test separately asserts it from a privileged snapshot. That snapshot
is not a policy observation or a new replay projection. Empty look sets produce
no meaningful ordering request. Loss occurs only after the whole spell resolves,
even when Brainstorm has returned cards to an otherwise empty library.

The four-card Ponder shuffle uses bounded outcomes `[0, 1, 0]`, producing a
Mountain draw after the scripted reorder. The existing three-card fixture uses
`[0, 0]`. XMage's real shuffle is seeded only after proving these exact bounded
outputs; its post-shuffle order is asserted. Forge uses its existing shuffle
outcome hook and verifies card identities are preserved. This does not assume
that equal seeds imply equal random outcomes across engines.

## Force of Negation — opponent-turn alternate cost and counter-to-exile

`fixtures/negation/` adds five shared cases: an alternate-cost Bolt counter, normal
payment on the caster's own turn, Negation itself being countered, its target
being countered first, and an artifact-spell target. Project-owned adapters execute
these cases through unmodified pinned XMage and Forge sources. All five after-cast
and final public projections agree, including life, hands, battlefield/tapped
status, stack size, library sizes, graveyards and exile by owner. The adapter input
hashes bind their scripts; they do not claim complete legal-action equivalence.

```sh
python3 tools/run_reference_combat.py xmage --family negation
python3 tools/run_reference_combat.py forge --family negation
python3 tools/compare_damage_scenarios.py --family negation
cargo test -p mtg-cards --test force_of_negation
cargo test -p mtg-runner --test negation
```

The new alternate-cost condition reads the active player, not the priority holder.
It exiles another blue card from the caster's hand without paying life, and is
unavailable on the caster's turn. Normal {1}{U}{U} payment remains legal on that
turn. Noncreature spell targets exclude abilities and creature spells; a
successfully countered target moves to exile with a fresh object identity.
Countering Negation or removing its target does not refund the exiled payment or
exile the original spell. Costs and targeting failures remain transactional.

Five card tests separately check own-turn restriction, alternate payment at one
life, second-copy blue payment, self-payment rejection, red/colorless cards,
creature and ability target rejection, countered Negation and missing targets.
Three runner tests check all five replay fixtures, repeatability, legal alternate
cost selection by the policy and avoidance of mana generation against an
ineligible creature spell. The policy receives only actor observations/prompts.
Two Python tests bind receipts to input, adapter, log and result hashes, reject
corrupted evidence, and check all five shared projections.

Rules recordings now use schema 18. The engine/content changes invalidate earlier
recordings for current-binary verification, so all existing comparison recordings
and manifest links were regenerated. Older raw artifacts and executable-bound
campaigns remain historical evidence. See `artifacts/negation-replays/manifest.json`
and `artifacts/differential/negation-comparison.json` for current traces and receipts.

This is a controlled implementation, not whole-card validation. Uncounterable
spells, other replacement effects, spell copies, changing stack characteristics,
continuous color changes, general mana abilities during casting, additional costs
and full intermediate legal-choice comparisons remain required interaction work.
The other unsupported featured sideboard cards still prevent full-deck admission.

## Modal casting — Abrade, Pyroblast and Hydroblast

`fixtures/modals/` contains eleven project-owned cases executed through the pinned,
unmodified XMage and Forge engines. The adapters assert each input hash and use
the engines' original mode-selection callbacks. Comparisons cover the selected
printed mode and its actor, the state after the modal spell is cast, and the final
public state. They include both Abrade modes, Abrade losing its creature target
to Swords, successful blast counters and destruction, wrong-color spell targets,
a wrong-color creature spell that resolves, and colorless permanent targets.

```sh
python3 tools/run_reference_combat.py xmage --family modals
python3 tools/run_reference_combat.py forge --family modals
python3 tools/compare_damage_scenarios.py --family modals
cargo test -p mtg-cards --test modals
cargo test -p mtg-runner --test modals
```

`PriorityPrompt.modal_spells` offers payable modal spells with a legal mode.
`Game::modal_prompt` supplies the legal printed mode indices and effects.
`Game::mode_cast_prompt` supplies targets, the target count and payment for one
selected mode. `Action::CastMode` commits an ordinary one-target mode.
`Action::CastModeWithTargets` commits Prismari Charm's targetless or variable-target
mode through the same casting and payment path. The stack preserves the mode and
all announced targets. Choosing multiple or repeated modes and paying escalate
costs remain outside this path.

The pinned rules require choosing modes during casting (601.2b, 700.2a), and
choosing targets only for those modes (700.2c). A targeted mode requires enough
legal candidates. Pyroblast and Hydroblast's pinned Oracle text permits any spell for
the counter mode and any permanent for the destroy mode; color is a condition
on the effect at resolution. The engine therefore accepts wrong-color targets
and leaves them unaffected. Abrade targets a creature for damage or an artifact
for destruction. The selected mode cannot change after casting, and losing the
only target prevents the effect. Indestructible prevents destruction; lethal
Abrade damage is still marked on an indestructible creature.

Seven card tests additionally cover mode-specific targets, invalid mode/target/
payment rejection without mutation, ability exclusion from counter targets,
noncreature cast triggers on no-effect casts, static multicolored tokens and
token disappearance. Four runner tests cover exact replay/repetition, recorded
mode tampering, policy selection, hidden-hand noninterference, deterministic
budget exhaustion and actor validation. Hydroblast is also exercised as a blue
card paying Force of Negation's alternate cost. Two evidence tests reject
corrupted reference receipts and changed selected-mode projections.

The development policy chooses useful enemy targets from the actor's public
observation, selects among legal engine modes, and avoids generating mana merely
to cast a no-effect blast. This is a simple strategy; legal self-targeting and
no-effect casts remain available through the engine API. Rules recordings use
schema 18. Earlier recordings and worker campaigns remain bound to their original
engine, content and executable fingerprints.

All eleven shared projections agree. The complete target candidate sets are not
compared. Static colors come from supported mana costs or explicit token colors;
continuous color/type changes, color indicators, devoid, protection/hexproof,
replacement/prevention effects, regeneration, uncounterable spells, copies and
general cost modification remain outside this slice. See
`artifacts/modals-replays/manifest.json`,
`artifacts/differential/modals-comparison.json` and
`data/references/modals-fixtures.json`. These results do not certify whole cards,
the full featured sideboard, or any complete Legacy deck.

## Creature-entry suppression and Gilded Drake control exchange

`fixtures/control/` adds eleven shared cases: successful exchange, declining an
available target, no opposing creature, target death, source death, Stifle,
Torpor Orb controlled by either player, Orb removed before or after entry, and
Talent's noncreature entry under Orb. Input hashes bind the Java adapters' scripts.
Both adapters execute the original card and rule implementations, capture the
state after entry and targeting, and capture the final state. The comparison
includes permanent ownership separately from current control and the original
nonempty target request, its minimum count, candidates and optional choice.

```sh
python3 tools/run_reference_combat.py xmage --family control
python3 tools/run_reference_combat.py forge --family control
python3 tools/compare_damage_scenarios.py --family control
cargo test -p mtg-core --lib game::control
cargo test -p mtg-cards --test control
cargo test -p mtg-runner --test control
```

`CreatureAbilities.enter_triggers` describes supported self-entry instructions or
targeted effects. Creature spells and created tokens use the same entry detector.
An active `StaticAbility::SuppressCreatureEntryTriggers` prevents detection for a
creature entry; removing the Orb later does not create a missed trigger. It does
not suppress noncreature entry or cast triggers. Other-permanent entry watchers,
simultaneous entries and continuous type/ability changes remain unfinished.

`TriggerTargetPrompt.minimum` is zero for Drake and one for existing required
targets. `Action::ChooseTriggerTarget.target` is optional; `null` commits no target
when permitted. Required choices retain their existing JSON object encoding.
The chosen optional target stays on `SpellKind::TargetedTrigger`. Drake's effect
resolves even with an illegal or missing target and sacrifices its source when an
exchange cannot occur. Stifle can still counter the ability. No-target choices
remain explicit in Rust even if a reference engine can complete an empty candidate
set automatically; empty-candidate prompt timing is not compared.

Exchange is atomic and requires both original permanents on the battlefield under
different controllers. It changes control without changing identity, ownership,
tapped state, damage or attachments. Both objects lose continuous-control attack
readiness and are removed from combat. Gaining control back does not restore that
readiness. A failed exchange can sacrifice only a source still controlled by the
ability's controller; a source that left and returned has a new identity. These
rules follow the pinned CR 302.6, 506.4, 701.12a–b and 701.21a, together with Drake's
pinned Oracle instruction that the ability still resolves with an illegal target.

Four core tests cover identity/marks, combat and readiness, all-or-nothing exchange,
control regained in the same turn, sacrifice authority and a returning source.
Eight card tests cover the printed abilities and interactions, including
indestructible sacrifice, token entry, and a stolen Channeler using its new
controller's graveyard and cast triggers. Three runner tests cover canonical
replay, optional-target/controller tampering and policy choices/budget exhaustion.
Three Python tests validate evidence integrity, optional targets/ownership and the
retained upstream skip.

The original XMage `TorporOrbTest` and `ExchangeControlTest` were run separately:
13 passed and one was skipped by upstream `@Ignore`.
`testGildedDrakeCopyExchange` documents an unexpected control reversion after a
copied Drake leaves, referencing upstream issue 8742. The test source was not
modified, and the disabled case remains pending in the source-linked disposition
ledger. See `artifacts/reference-tests/xmage-control-baseline-result.json` and
`data/references/xmage/dispositions.json`.

All eleven new adapter cases pass without skips and their projections agree.
Rules recordings now use schema 18; the new control module is included in the
engine fingerprint. General control layers, copies, control restrictions,
protection/hexproof, replacement effects, death triggers and complete card/deck
qualification remain open. See `artifacts/control-replays/manifest.json`,
`artifacts/differential/control-comparison.json` and
`data/references/control-fixtures.json` for the controlled evidence.


## Price of Progress and targeted counter triggers

Price of Progress is a {1}{R} untargeted instant. The reusable
`DamageEachPlayerForNonbasicLands` instruction counts battlefield lands by their
current controller when the instruction resolves, then deals both damage amounts
before state-based actions or priority. `Definition::is_nonbasic_land` centralizes
the supported printed classification used by Price, Wasteland and the policy.
Having Island/Mountain or other basic land subtypes does not confer the Basic
supertype. See pinned CR 205.4c, 608.2f, 608.2h and 704.5a; simultaneous losses
produce a draw under 104.4a.

Nine shared fixtures in `fixtures/price` cover basics, typed duals, fetch/sacrifice/
triggered nonbasic lands, simultaneous lethal damage, either player losing,
Wasteland responding, countering Price, and casting on the opponent's turn.
Both original engines execute all nine without skipped cases. Seven final
projections match exactly. Two retain XMage's losing-player graveyard cleanup;
all cast projections, complete pre-loss projections, life totals and outcomes
agree. The original `TestPlayer.lost` callback captures XMage's state before its
cleanup. See `artifacts/differential/price-terminal-diagnosis.json`; discrepancies
are retained in the raw comparison. XMage's fixture adapter explicitly initializes
Thundering Falls untapped before the first priority action, matching the existing
permanent in `SetupObject`; this does not model an entry event.

Six card tests also check a Daze alternative returning a dual before Price resolves,
atomic rejection of invalid casts/payments, and creatures remaining undamaged.
One core test covers controller rather than owner counts and rollback after a
numeric overflow. Two runner tests verify deterministic schema-19 recordings,
checkpoint/input tamper rejection, and public-information policy selection.
The development policy avoids spending mana or casting Price when the opponent
has no nonbasic lands or the expected damage is lethal to itself. This is a simple
policy heuristic; the authoritative rules still allow those legal casts.

A separate pair of synthetic-fixture tests in `trigger_payment.rs` covers an
entry-triggered counter-unless-pay ability, including paying during resolution,
declining, rejecting the wrong actor/invalid payment atomically, and a target that
has left the stack. The previously unhandled targeted-trigger path now enters the
same resumable payment logic as spells and activated abilities instead of panicking.
These synthetic definitions do not enter the playable catalog.

The original XMage `SatyrFiredancerTest` suite passes all five tests. Its Price
scenario includes a third player and damage-triggered creature damage. Multiplayer
is outside the release scope, while the two-player damage-trigger interaction
remains pending; the disposition ledger preserves that distinction. Prevention,
replacement effects, source-dependent damage properties and continuous land
supertype/type changes are also unimplemented. Controlled Price coverage does not
certify the full card, featured sideboard or M1–M7 milestones.


## Pyrokinesis and divided creature damage

`Definition::DividedCreatureDamage` supplies timing, total damage, minimum target
count, mana cost and an optional alternate cost. Priority exposes payable spell
IDs in `divided_damage_spells`; `Game::divided_damage_prompt` then returns creature
candidates, target-count bounds and payment options. It does not enumerate target
subsets or integer partitions. `Action::CastDividedDamage` commits unique object
identities, positive integer `DamageAllocation`s and a `CastPayment`. Invalid
allocations and payments leave the game unchanged.

Pyrokinesis costs {4}{R}{R}, or exiles another red card from the caster's hand
without paying life, on either player's turn. Its "any number" of targets includes
zero (CR 107.1c). For a nonempty selection, each target receives at least one of
its four damage and all four points are assigned during casting (CR 601.2c–d).
Amounts stay on the stack through responses. Resolution affects only still-legal
original identities; damage assigned to an illegal target is not redistributed
(CR 608.2b). Both damage assignments and spell cleanup precede SBAs. Spell-specific
normal/alternate payment uses the same validated cost helper as existing targeted
spells. Zero-target casts still pay costs and generate cast triggers.

Nine card tests cover zero through four targets, normal and alternate payment,
wrong color/owner/zone and self-pitch rejection, invalid allocations, either-turn
casting at one life, friendly targets, indestructible, partial/all target loss,
counter-to-exile, Channeler triggers and actor privacy. Three runner tests check
all eleven fixtures, exact committed allocations, prompt/stack tampering, byte
repetition, bounded policy work and host routing. The development policy uses
public creature toughness/damage to allocate lethal damage to affordable enemy
targets, assigns any remainder to a selected target, and avoids friendly-only or
zero-target casts. This is a legal simple policy, not a search-quality claim.

Both pinned engines execute all eleven shared cases and agree on the complete
selected projection: cast/final state, exiled payment, candidate/amount requests
when candidates exist, and committed allocations. XMage drives its original
`TargetAmount` selection; Forge initializes the original divided value through
`clearTargets` before supplying scripted choices. Neither adapter substitutes
custom damage code. Empty-candidate callback timing is not compared.

The original multi-damage baseline records seven passing damage-trigger tests and
seven upstream `@Ignore` lifelink-interaction cases. All fourteen remain pending
Rust interaction translation; none are counted as Rust passes. Source-dependent
lifelink, prevention/replacement, damage triggers, protection/ward/hexproof/shroud,
changed targets and spell copies remain unimplemented or unqualified. These
controlled mechanics do not complete whole-card or full-deck qualification.


## Consign to Memory and targeted replicate (schema 21)

`Definition::ReplicateSpell` combines an ordinary targeted spell with a repeatable
mana additional cost. Consign costs {U}, has replicate {1}, and uses
`Effect::CounterTriggeredOrColorless`. A cast prompt supplies the base cost and
an optional replicate cost/maximum count using the current mana pool. Submit
`CastReplicate { spell, target, times, payment }` with the complete payment.
Ordinary `Cast` is also legal and means zero repetitions. Costs are validated
atomically, including all required colors and checked u16 capacity.

Positive repetitions queue a real triggered ability, independently targetable
by Stifle or another Consign. The original's target and paid count are captured;
countering or exiling it does not stop that trigger. As the trigger resolves,
`ResolutionPrompt::CopyTarget` exposes the committed original, number of copies
remaining and legal new targets. `ResolutionChoice::CopyTarget { target: None }`
retains the original target even when it is no longer legal. `Some(target)` must
be legal now. There is no priority between these choices. Copies retain paid
counts and original choices but are not cast and create no cast triggers.

An object's public `spell_copy` flag distinguishes a copy from both a card and a
token. Each copy has its own stack identity and controller/owner. Copies can be
countered, including by a counter-to-exile effect, and cease to exist outside the
stack at the next state-based-action check. They never become additional cards.
The current copy operation accepts the supported targeted replicate spell kind;
it is not a general permanent/card-copy implementation.

Resumable spells and abilities now stay on the stack until the last resolution
step, per CR 608.2n. This includes Daze during payment and cantrips during private
choices. New copies are placed above a resolving replicate trigger. A copy may
legally target that trigger; the trigger finishes and disappears before the copy
would resolve, making that target illegal. Replay schema 21 binds these stack
states, public copy identities and copy-target prompts and rejects older records.

`fixtures/replicate/` contains eight Rust cases covering zero payments, triggered
ability targets, retained and changed targets, two copies, an exiled original,
a countered copy and targeting the resolving trigger. The manifest is
`artifacts/replicate-replays/manifest.json`. Both pinned engines execute all eight.
Seven projections match across all three engines, and all eight match Forge.
The original raw-container adapter retains an extra XMage entry in the
exiled-original case: its copied card is still enumerated in exile while its
authoritative zone is STACK, then OUTSIDE.
`artifacts/differential/replicate-exile-diagnosis.json` pins that source/runtime
evidence. The original adapter, report and mismatch remain unchanged.

A versioned `authoritative-zones` projection corrects the project adapter: it
includes a raw exile entry only when XMage's zone map says EXILED. It does not
deduplicate names or discard all copies. The new adapter logs every raw entry with
UUID, owner, copy flag, native zone and inclusion decision. It asserts that any
stale entry is the diagnosed copy in STACK/OUTSIDE; unexpected anomalies fail the
native test. The physical original and the Hydroblast payment card remain in
exile. Pinned CR 707.10 places spell copies on the stack, and 704.5e makes a spell
copy cease to exist outside it. This is a projection correction, not a change to
Rust rules or the upstream container bookkeeping.

```sh
python3 tools/run_reference_combat.py xmage --family replicate --variant authoritative-zones
python3 tools/compare_damage_scenarios.py --family replicate --variant authoritative-zones
python3 tools/verify_desktop_replay.py --replicate-variant authoritative-zones --output artifacts/my-zone-audit
```

The new native suite runs all eight cases without failures/errors/skips. All eight
complete selected projections match Rust and the unchanged source-bound Forge
evidence. Only the two exile lists in `consignOriginalGone` change relative to the
original comparison; cast/copy targets, choices, paid counts and all other fields
are preserved. The new comparison exits 0 and writes
`artifacts/differential/replicate-authoritative-zones-comparison.json`.
`artifacts/differential/replicate-zone-resolution.json` binds the rules, native
source, original evidence, adapter diff and raw UUID/zone diagnostics. Tests reject
missing real exiled cards, extra stale copies, changed copy targets and tampered
execution evidence. Broader native effects querying the stale container are not
qualified by this fix. The six separate terminal-cleanup discrepancies remain
explicit; no blanket post-game normalization is applied.

Each checkpoint records actual `cast_prompts` for priority-eligible targeted
spells; replay checks these prompts rather than reconstructing target rules in
the comparator. The Consign adapter also captures original-engine copy-target
requests and optional retained targets.

Separate original XMage Replicate/Isochron Scepter baseline tests are preserved
with their skipped AI case;
they are not presented as equivalent Rust coverage. Card-copy casting, multiple
or granted replicate abilities, nonmana additional costs and continuous color
changes require further implementation and reference validation.


## Karakas, printed legendary status and legend choices (schema 22)

`Definitions` now stores printed legendary names separately from the mechanics
map. `mark_legendary(name)` accepts known permanent definitions; legendary
instant/sorcery casting restrictions are not implemented. Replacing/removing a
definition clears its legendary status. Both maps are serialized into the
content fingerprint. This is printed metadata, not a continuous-effects layer.

`Definition::ActivatedLand` supplies a mana ability, a targeted effect and
`LandActivationCost::{Tap, TapSacrifice}`. Karakas uses white mana and
`Effect::ReturnLegendaryCreature` with `Tap`; Wasteland uses `TapSacrifice`.
The ordinary `activation_prompt` and `ActivateLand` action remain the interface.
Karakas targets either player's legendary creatures; a legendary noncreature is
ineligible. It checks the target again at resolution and returns it to its owner,
not necessarily its current controller. Its ability survives the source leaving,
can be countered and does not draw a card.

`Game::legend_prompt` reports the next controller/name group, candidate object
identities and `previous_keeps` selected earlier in this SBA round. Controllers
choose in active-player/nonactive-player order with `KeepLegend { object }`.
No mana, casting, trigger or ordinary turn decision is accepted between choices.
No member moves until all groups choose; nonchosen members then go to their
owners' graveyards along with creatures dying to other supported simultaneous
SBAs. A selected creature can still die to lethal damage in that same round.
Legendary tokens subsequently cease outside the battlefield. The legend rule is
neither destruction nor sacrifice. SBAs repeat before entry triggers are stacked
and priority resumes, and wait until a resolving spell finishes.

The development runner routes legend choices before other prompts. Its policy
prefers an untapped candidate and uses only public observations and deterministic
work budgets. Rules recordings include `legend_prompt` and actual
`activation_prompts`, in addition to targeted cast prompts; all are checked during
re-execution. Schema 22 rejects schema 21 recordings.

Ten inputs in `fixtures/karakas` cover mana, either controller's bounce target,
source/target removal, Stifle, keeping either Karakas, one per controller and
casting a second Isamaru. `artifacts/karakas-replays/manifest.json` binds the
shared evidence: both pinned engines execute all ten cases and all compared
values agree. The adapters capture actual activation targets and native legend
choices, including older/newer identities, mana and pre-choice public state.
Original XMage ability-picker and legend-rule baselines passed separately; they
retain individual applicability and translation dispositions. Continuous
name/supertype changes, permanent copies, activation restrictions and protection/
shroud/hexproof interactions require further implementation and validation.


Reproduce this shared family with the original-engine runners and comparison:

```sh
python3 tools/run_reference_combat.py xmage --family karakas
python3 tools/run_reference_combat.py forge --family karakas
python3 tools/compare_damage_scenarios.py --family karakas
```

## Creature flash and entry suppression (rules recording schema 23)

`fixtures/flash` adds seven project-owned scenarios for Doorkeeper Thrull. Both
pinned native engines execute their existing card implementations. The scenarios
compare complete selected public projections after entry and at the end, including
Drake's original optional target callback, ownership/control, zones, damage and
stack size. Forge checks `spell.canPlay()` before casting; XMage schedules the
flash responses through its original priority/casting test framework.

```sh
python tools/run_reference_combat.py xmage --family flash
python tools/run_reference_combat.py forge --family flash
python tools/compare_damage_scenarios.py --family flash
cargo test -p mtg-runner --test flash
python tools/verify_flash_upgrade.py artifacts/flash-upgrade-new-run
```

Run the audit after Rust test/build jobs finish: it rebuilds the diagnostic binaries,
while gauntlet tests deliberately reject a worker executable changed during a run.
Use a fresh output directory. The audit validates the preserved schema-22 baseline,
re-executes all 127 prior shared cases, verifies each new recording and desktop frame,
and compares complete cases/checkpoints. Only the explicitly checked schema, source
and definition fingerprints may differ. The featured match comparison also preserves
all match decisions, configuration, results and nested game trajectories. Original
records are never rewritten to pass a new verifier.

The new cases establish a controlled rules slice, not whole-card certification.
Rust synthetic tests exercise actual artifact entry/draw and token self-suppression;
native artifact-entry comparisons and general watchers/simultaneous entry remain
unqualified. Printed flash currently applies to supported creature cards cast from
hand. Granted/removed abilities, non-hand permissions and general continuous layers
remain outside this slice. The earlier 23-family warm reference baseline remains
historical evidence for its original 127 workloads.

## Entry watchers and simultaneous tokens (rules recording schema 24)

`fixtures/entry` adds eleven controlled Essence Warden cases. The native adapters
execute the original cards and compare entry/final public state plus bottom-to-top
stack controller order. The two Warden triggers from Raise the Alarm receive an
explicit ordering choice in strict XMage mode and through Rust's existing prompt.
Their identical effects do not establish distinguishable-trigger order coverage;
the separate APNAP case verifies ordering across players.

`EntryWatcher` matches each entering permanent by printed type, current controller
and whether it is another object. Watchers are currently carried by creature/token
abilities. `Instruction::CreateTokens` inserts the entire token group before event
detection. Existing single-token creation and permanent resolution use the same
entry module. Detection queues abilities only; SBAs, ordering and resolution stay
at the existing priority boundary. `GainLife` applies to the trigger controller
captured at detection. Overflow rejects the whole action transactionally.

```sh
python tools/run_reference_combat.py xmage --family entry
python tools/run_reference_combat.py forge --family entry
python tools/compare_damage_scenarios.py --family entry
cargo test -p mtg-runner --test entry
python tools/verify_entry_upgrade.py artifacts/entry-upgrade-new-run
```

Finish Rust tests before running the audit, since the audit builds the executables.
The bounded upgrade check uses all 134 preserved schema-23 records and the complete
featured match. It regenerates and verifies each recording before comparing full
trajectories. It never rewrites old evidence or removes gameplay fields to force
agreement. The earlier schema-specific audit scripts remain historical tools.

Raise the Alarm/Soldier definitions are out-of-pool fixtures justified by the
original Soul Warden test; the selected 1,309-identity pool is unchanged. Complete
entry-trigger coverage still needs one-or-more conditions, intervening-if logic,
noncreature watcher definitions, replacement/continuous effects and relevant full
deck interactions. Native artifact-entry suppression comparisons remain pending.


## Up the Beanstalk and ordinary enchantments (rules schema 25)

`fixtures/beanstalk` contains eight shared entry/cast cases. Both original engines
execute their own card implementations. Exact frozen inputs, native receipts and
selected event/final states are indexed in `data/references/beanstalk-fixtures.json`.
The comparison checks life, hands, zones, battlefield ownership/control, library
sizes, stack sizes/controllers and outcome. It does not claim complete native
priority/prompt equivalence or distinct ordering semantics for identical draws.

`artifacts/beanstalk-reference-provenance.json` records the two original Forge
Wurm/Beanstalk tests and dispositions for their unsupported untap/end-turn chains,
as well as the pending AI sequencing scenario. Rust-only fixtures exercise fixed
cost boundaries and response/source lifetime without expanding the release roster.
The previous 145 shared trajectories and the featured match are independently
re-executed and compared by `tools/verify_beanstalk_upgrade.py`; only explicitly
checked schema/source/definition headers may differ. Earlier recordings remain
unchanged and old schema versions are rejected by the current loader.


## Immediate mana abilities (rules schema 26)

`fixtures/mana` and `data/references/mana-fixtures.json` bind eight native activation
and spending prefixes. `ManaPrompt` supplies the allowed colors, produced amount,
tap/sacrifice cost and damage to the controller. `Action::TapLand` is the retained
legacy spelling for a supported permanent's mana activation. During a resolving
payment, use `ResolutionChoice::TapMana`; ordinary priority actions remain rejected.
Both routes use the same validator and immediate effect implementation.

XMage observations are taken at actual priority callbacks, before a later step
clears mana. Pure-production fixtures end at the activation prefix; casting fixtures
also check the spent-mana result. Forge executes those same prefixes with its native
mana abilities. The projection includes both players' six mana quantities, zones,
life, ownership/control, stack size/controllers and outcome. General native prompt
or lethal-cleanup equivalence is not claimed. Replacement/prevention rules and mana
activation during the casting/activation cost-payment process remain unqualified.

Schema-25 evidence remains unchanged. `tools/verify_mana_upgrade.py` independently
re-executes and verifies 153 earlier trajectories and the featured match, accepting
only specifically checked schema/source/definition headers. Production, sacrifice
and damage metadata in resolving-payment prompts are protected by replay equality.


## Thoughtseize and public hand reveals (rules schema 27)

`fixtures/thoughtseize` contains eight frozen native scenarios. The comparison
checks cast/final state, public reveal contents, choosing/target players, actual
nonland candidates, required choice bounds, selected card and caster life before
selection. Empty and lands-only hands, self-targeting, several card types and a
countered spell are included. Native effects and callbacks remain unchanged.
The original-test inventory and untranslated interactions are retained in
`artifacts/thoughtseize-reference-provenance.json`.

`View::revealed_hand` makes the current reveal public to both players independently
of private inspection. `ResolutionPrompt::RevealHandDiscardNonland` belongs to the
caster. `ResolutionChoice::Discard` requires one eligible identity, or `None` to
acknowledge a lands-only reveal. Empty hands need no acknowledgment. This is a UI
acknowledgment without priority; general native prompt timing is not compared.
The discarded card receives a fresh graveyard identity, then the caster loses life.
SBAs run after resolution. Invalid choices and numeric/allocation failure roll back
the action. The reveal closes after the choice; recorded prior observations remain
available, but strategic retention of hand knowledge is not implemented in the bot.

Both human and bot decisions use the same engine interface. GUI tests exercise
single-card selection, lands-only acknowledgment, public visibility from either
perspective and inspection independence. Discard replacements/triggers, player
protection, continuous type changes, strategic target/card selection, complete deck
interactions and manual-client qualification remain open. No complete card is
certified. Schema-26 recordings and their evidence remain unchanged.


## Disruptor Flute and named-card restrictions (rules schema 28)

`fixtures/flute` freezes twelve scenarios: out-of-pool and split-face names,
entry under Torpor Orb and Doorkeeper Thrull, taxes paid by either player, stacked
taxes, insufficient mana, Force of Will's alternative cost plus mana, source
removal, Wasteland activation prohibition, and Lotus Petal's mana exemption.
Native adapters execute the original effects and capture actual naming callbacks,
every scripted cast/entry prefix, public chosen names, six-slot mana pools,
activation legality and final states. The comparison does not equate complete
priority timing or the engines' entire card-name catalogues.

The naming catalogue is generated by `tools/build_card_names.py` from the pinned
complete Oracle bulk snapshot. Names are independent of playable definitions and
Legacy legality. Individual face names are admitted; combined split display names,
token-only names and non-card inserts are excluded. Interchangeable-name
relationships and complete catalogue membership review remain open.

The engine requests `ResolutionChoice::NameCard` before the permanent enters.
The pending choice grants no priority and creates no triggered ability. Names are
public after entry and reset with zone identity. `NamedCardRestriction` observations
feed policy funding; engine payments revalidate against current battlefield sources.
`CastPayment::AlternativeAndMana` combines a nonmana alternative with the locked
mana increase. Mana value uses the printed cost. Mana abilities remain available,
including inside resolving payment requests, while matching nonmana activations
are excluded. Already-stacked spells and abilities retain their own lifetimes.

Initial battlefield setup and unsupported non-cast/simultaneous naming entry paths
fail closed. General cost reductions, continuous name/ability changes, cast-payment
mana windows, interchangeable names, native search strategy and full card/deck
qualification remain unfinished. Original-test dispositions and adapter diagnostics
are recorded in `artifacts/flute-reference-provenance.json`.


## Fatal Push and revolt (rules schema 29)

Eight shared fixtures in `fixtures/revolt` compare both native engines against
Rust. Comparisons include battlefield object target candidates, selected targets,
cast/resolution/final state, mana pools and public revolt history. Player target
candidates for the responding Bolt are outside this projection. A scripted target
in XMage bypasses its choice callback, so the adapter reads the actual cast ability
and queries a copy of its target with selected choices cleared. No native effect
is replaced. First-attempt evidence is preserved.

The current engine records successful battlefield departures by the permanent's
last controller and clears the flags only at the next turn. Fatal Push allows any
creature target and evaluates its mana-value threshold at resolution. Synthetic
Rust creatures test boundary values without granting Oracle support. Native cases
use existing definitions and cover pre-cast and responding sacrifices, opponent
history, own creatures and an intervening target death. Inspection-disabled
replay frames verify both player perspectives at all 100 checkpoints/views.

`python3 tools/verify_revolt_upgrade.py artifacts/revolt-upgrade-new` runs the
bounded schema-28 audit. It reexecutes every old input, derives history from full
state transitions, removes only the exact serialized State-history prefix, and
requires the resulting full snapshot hash to match its old checkpoint. All other
observations, prompts, cases and decisions remain exactly equal. Autonomous match
reexecution is independently compared to the audited game traces. This audit is
not a recording converter or a general compatibility bypass.

Zone-only recordings use engine identifier `zone-scenario-v3`; older identifiers
are rejected before playback. Face-down/copied characteristics, replacements,
regeneration and full policy/card/deck qualification remain open.


## Surgical Extraction (rules schema 30)

The nine fixtures in `fixtures/surgical` ran in Rust and both pinned native
engines. Three match both native projections exactly; five expose Forge's
compulsory graveyard exile and one records terminal cleanup differences in both.
`tools/compare_surgical_scenarios.py` retains the raw outputs and permits only the
exact reviewed discrepancy signatures. Removed, additional or changed differences
fail the check. Private search callbacks, visibility, payment and owner shuffle
counts are independently checked. The prior 189 scenarios retain their complete
trajectories under the bounded `tools/verify_surgical_upgrade.py` audit. Only
validated schema/source/content headers change. The content helper proves that
removing Surgical Extraction restores the prior turn catalogue hash.

| Fixture | Local behavior exercised |
| --- | --- |
| `surgicalZero` | Life payment; leave all copies, including both graveyard cards; shuffle owner library. |
| `surgicalPartial` | Exile only matching hand/library cards; leave both graveyard copies. |
| `surgicalAllBlack` | Pay black mana and select all four matching copies. |
| `surgicalSelf` | Target own graveyard, choose zero, shuffle own library. |
| `surgicalNonbasic` | A nonbasic land is a legal target; select matching copies across all three zones. |
| `surgicalSingleZero` | Leave the sole target; search and shuffle an empty library. |
| `surgicalLastLife` | Pay the last two life and lose with the spell still on the stack. |
| `surgicalTargetGone` | Response exiles the original target; the first spell neither follows another copy nor shuffles again. |
| `surgicalTax` | Flute names Surgical; pay three generic mana plus two life, then select the target. |

`tools/verify_surgical_local.py` saves fresh recordings and both ordinary desktop
perspectives at every checkpoint. The caster alone sees the complete searched
cards and selection prompt; the other perspective hides both the prompt and its
private decision. Public revealed-hand state remains empty. The actual GUI test
clicks zero and partial selections and feeds each submitted action to the engine.
The CLI evidence is not a manual playability acceptance claim.

Reference inspection is preserved in `artifacts/surgical-reference-inspection.json`
and checked by `tools/verify_surgical_reference.py`. The pinned Forge definition
compulsorily exiles the target and remaining graveyard copies, so three optionality
diagnostics intentionally fail with specific verified assertions. The shared native
adapters preserve actual output and explicitly classify all differences; no state
normalization hides compulsory graveyard exile or terminal cleanup. XMage records
native shuffle invocations and Forge records shuffle events, including empty
libraries. Native random shuffle outcomes and library order are not controlled or
compared; local random-tape, remaining-library and rollback tests are separate
evidence. Search names currently use supported single printed identities;
split/interchangeable names, full upstream translations and whole-card qualification
remain open. Provenance and test dispositions are indexed in
`artifacts/surgical-reference-provenance.json`.

## Permanent-counter prerequisite and Bowmasters reference probes

This checkpoint adds the shared state prerequisite, not a Bowmasters card
implementation. `State::add_permanent_counters` supports +1/+1 counters on
battlefield objects, adds them atomically within a bounded count, and leaves
state-based actions to the caller after the resolving effect completes.
Creature characteristics include those counters; lands with counters do not
become creatures. Counters persist through cleanup/control exchange and cease
to exist on zone changes. Both observation construction paths expose them.

`artifacts/counters-red-tests.log` preserves two behavioral failures before the
implementation: counter data was discarded on deserialization and did not affect
power/toughness. Six new Rust tests plus the expanded control-exchange test cover
the implemented behavior. They do not translate the upstream minus-counter,
counter-trigger or replacement-effect tests.

The selected original reference tests are indexed in
`artifacts/reference-tests/bowmasters-original-receipt.json` (20 passes).
`tools/adapters/xmage/MagicAiBowmastersBoundaryTest.java` adds nine reference-only
probes, including growing a lethally damaged Army before state-based actions and
choosing a protected Army without targeting it. The failed first adapter run is
archived separately; no native definition was patched. Verification and explicit
untranslated behaviors are recorded in
`artifacts/bowmasters-reference-inspection.json`.

`tools/verify_counters_upgrade.py` creates fresh recordings in an exclusive output
directory and compares all 198 complete prior trajectories and the three-game
match. Only the engine source fingerprint may change. Schema, content, full-state
hashes, player observations, prompts, decisions and results must remain identical.
Negative tests reject altered headers, fabricated counters, changed private
prompts and modified match events/results. This preserves existing native
comparisons without claiming a native test of the new counter API or complete
Bowmasters behavior. Counter-bearing gameplay recordings and human presentation
remain part of the upcoming card integration.

## Draw history and draw watchers

The draw event hook covers normal turn draws, resumable draw instructions and the
draw from controlled nonland bounce. Opening-hand generation and look/keep
selection are separate paths. `TurnView::draws_this_draw_step` exposes only public
counts; all-zero counts are omitted. Draw watchers on creatures and tokens can filter
the drawing player and exclude the first draw in that player's own draw step.
They capture their controller/source at each event and reuse ordinary trigger
ordering, targeting and resolution. No registered card uses the new watcher yet.

`crates/mtg-core/src/game/draws/tests.rs` exercises all draw call sites, the first
draw before a watcher enters, upkeep versus draw-step timing, foreign draw steps,
multi-card draws, private choices during resolution, source removal before/after
detection, controller changes, token APNAP ordering, failed draws and rollback.
The initial three behavioral failures and subsequent targeting failure are
preserved in the `artifacts/draws-*-tests.log` files. The targeting failure exposed
the old trigger enumerator's object-only restriction; it now uses shared spell
target enumeration with the existing owner/controller filters retained.

`crates/mtg-runner/tests/draws.rs` records and verifies two-seat damage-trigger
choices. Its red run caught the policy selecting itself as the first player
target. The corrected policy chooses the opponent, and replay rejects altered
target candidates. This is a synthetic watcher fixture, not a Bowmasters card
or strategy qualification.

`tools/verify_draw_upgrade.py` invokes
`crates/mtg-runner/examples/audit_draw_upgrade.rs` on all 198 old scenarios and
all three old match games. The auditor independently derives successful draws
from library changes, accounting for the unchanged catalogue's explicit non-draw
instructions. It removes only the added history bytes before checking each old
full-state hash, and compares every other checkpoint field exactly. New library
mechanics require extending that bounded audit. Negative tests reject forged
old state/headers and missing or fabricated new public history. The first Python
verification attempt is preserved; its test-selection and stale-schema
expectations were corrected without changing runtime behavior.

`tools/verify_draw_desktop.py` checks ordinary desktop replay perspectives with
inspection disabled, including both views of a draw step and the private Surgical
search. Current playback rejects incompatible earlier schemas; the upgrade audit
creates fresh recordings and never rewrites the preserved evidence.


## Dauthi Voidwalker translations and native comparisons (schema 38)

`fixtures/dauthi/` translates all three methods of the pinned XMage
`DauthiVoidwalkerTest`. `dauthiBattlefield` kills Balduvian Bears, chooses its
void-counter exile identity, and casts it under the choosing player's control.
`dauthiStack` counters the opponent's Lightning Bolt with Cancel, then chooses
and recasts Bolt in postcombat main. `dauthiWrongZone` keeps Dauthi in hand and
checks that the killed creature enters its owner's graveyard.

The original XMage methods executed successfully before implementation. These
Rust translations and all 88 ordinary replay perspectives are verified. All
three now match both pinned native engines at initial, cast, activation,
completed-resolution and final states. The projection explicitly compares void
counters, play permissions, ownership/control, life, mana, zones, library sizes,
and target/choice candidate sets. The combined inventory is 292 scenarios,
277 exact and 15 retained discrepancies. This does not certify whole cards.

The internal `permissions` module changes allowed origin and base mana payment,
while the existing cast/land paths enforce timing, targets, additional costs and
land limits. Permission binds player, turn and current exile object identity.
Cleanup clears permission, and zone movement removes it. Replacement metadata
adds a counter only for the selected effect after creating the new identity.
The shared sacrifice interface supports a source tap and source sacrifice;
private tap readiness tracks continuous control across both players' turns.
The recording hash includes the new module, and schema 37 is rejected for normal
playback. The separate bounded audit independently validates readiness before
removing only that new snapshot field to compare the old full-state hash.

Focused tests cover all supported casting families used by these scenarios,
ordinary and repeated cleanup, fresh identities, ownership/control, mandatory
selection, alternative/Phyrexian payments, named taxes, replicate, land timing,
readiness and haste, shadow plus flying/reach, overlapping replacements,
simultaneously departing Dauthi, opposing Dauthi, and Stifle. These additional
local boundaries still need native translations beyond the three scenarios.
Primary pinned sources and local design scope are preserved in
`artifacts/dauthi-design/implementation.json`.

The separate native chooser probe executes XMage's own TestPlayer.CHOICE_SKIP
command. With one eligible card, it accepts zero choices and grants no permission;
selecting the card grants permission. Forge's ordinary chooser callback has a
mandatory one-card range. The frozen Rust runner rejects a Pass during mandatory
selection without producing a recording. This additional finding is kept outside
the ordinary scenario counts. It does not claim native GUI validation or test
Forge by forcing a controller response that violates its chooser contract.
See `artifacts/dauthi-native-design/finding.json`,
`artifacts/dauthi-choice-probe/`, and `artifacts/dauthi-native-evidence.json`.


## Dauthi permission and resolution boundaries (schema 38)

`fixtures/dauthi-boundary/` contains four project-authored scenarios, rather than
additional translations of named upstream tests. All four match both pinned
native engines. The engine, catalogue and ordinary replay binaries remain
unchanged from the sealed Dauthi checkpoint; all 108 new player perspectives
verify with inspection disabled.

- `dauthiBoundaryExpires` chooses the exiled Bears without casting it. Permission
  remains through postcombat main and the end step, then disappears by the next
  upkeep. The same exile identity and its void counter remain.
- `dauthiBoundaryReexiled` casts the chosen Bears, then the opponent exiles it
  with Swords to Plowshares. The caster controls the creature, so that player
  gains two life. The card returns to its owner's exile without a void counter
  or the earlier play permission. Rust checks the fresh zone identity.
- `dauthiBoundaryStifled` counters Dauthi's activated ability. Sacrifice remains
  paid, the void-counter card stays exiled, and no card choice or permission is
  created.
- `dauthiBoundaryEmpty` activates with no eligible card. The source is sacrificed
  and the ability resolves without a selection or permission. Both native engines
  call their native chooser with an empty candidate set and accept no card.

Comparison includes initial/cast/activation/completed-resolution/final states,
phase anchors through cleanup, public zones, life, mana, ownership/control, void
counters, permissions, and target/choice candidates. The adapters retain the
native chooser range difference. This extends the inventory to 296 scenarios,
281 exact and 15 retained discrepancy scenarios; the separate XMage skip-choice
finding remains outside those counts. Competing replacements, simultaneous
source departure and tap-readiness/control-change boundaries still need native
translations. No whole-card, deck, native-AI or manual GUI qualification follows.

The first XMage attempt left Player B waiting for the earlier Bolt, preventing
Stifle from responding; the second uses a wait only for Player A. Forge's first
adapter incorrectly asserted that the native chooser selected one card from an
empty candidate set. The second accepts the actual empty native result and
verifies that callback. The failed attempts remain immutable. Native tracked
sources are unchanged. Evidence: `artifacts/dauthi-boundary-evidence.json`,
`artifacts/dauthi-boundary-comparison/first/comparison.json`, and
`data/references/dauthi-boundary-fixtures.json`.


## Dauthi competing replacements and departed sources (schema 38)

`fixtures/dauthi-replacement/` adds six project-authored fixtures. All six match
both pinned native engines at their stated checkpoints, and all 106 ordinary
player views verify. Eight views cover actual replacement prompts, visible only
to the affected player. These fixtures do not modify the runtime or catalogue.

Four scenarios pair Dauthi with Rest in Peace or Leyline of the Void. The affected
creature's controller chooses either source. The card is exiled in all four,
but only choosing Dauthi adds a void counter. Rest in Peace also exiles the
caster's Bolt without a void counter; the caster's own Leyline does not. Native
replacement callbacks compare actor, candidate set and selected source. Forge's
single-option callbacks are preserved explicitly alongside the shared choices.

`dauthiReplaceSourceExiled` uses opposing Dauthis. The opponent's replacement
exiles the caster's Bolt and later its sacrificed Dauthi, both with counters.
The activated ability still resolves, chooses the opponent-owned Bears and
allows casting it under the choosing player's control. The chooser excludes
the player's own void-counter cards.

`dauthiReplaceCombat` attacks and blocks with opposing Dauthis. The ordinary Rust
prompts and native legality checks admit the Shadow block. Both creatures deal
combat damage and leave together; each is exiled with a void counter by the
other departing source. XMage uses its normal attack/block scheduler; Forge's
normal phase-advance API executes declaration, damage and state-based actions.
The projection compares the initial and postcombat states for this case, rather
than claiming every combat-priority boundary is equivalent.

Both native adapters passed on their first attempts. The first focused Python
run assumed the optional replacement-prompt field always existed; the corrected
run uses its optional representation. Both logs remain preserved. Evidence:
`artifacts/dauthi-replacement-evidence.json`,
`artifacts/dauthi-replacement-comparison/first/comparison.json` and
`data/references/dauthi-replacement-fixtures.json`.

The inventory now has 302 scenarios, with 287 exact and 15 retained discrepancy
scenarios. The separate XMage skip-choice finding remains outside those counts.
Native tap-readiness, control-change and off-turn activation boundaries remain
open, as do whole-card/deck qualification and the full M1–M7 contract.


## Dauthi tap-readiness across turns (schema 38)

`fixtures/dauthi-readiness/` adds three project-authored scenarios that match both
pinned native engines. All 122 ordinary replay perspectives verify. The
projection compares initial/cast/activation/completed-resolution/final states,
relevant phase anchors and nine activation-availability observations made while
the creature's controller actually has priority with an empty stack.

- `dauthiReadyOffTurn`: an established Dauthi controlled by Two activates during
  One's main phase, pays tap/sacrifice costs and resolves with no eligible card.
- `dauthiReadyNew`: One casts Dauthi for BB. It cannot activate that turn or during
  Two's turn, including after Two's untap. It becomes activatable during One's
  turn-three upkeep and then pays its costs normally. The fixture builder also
  rejects premature activation without state mutation.
- `dauthiReadyTapped`: an established Dauthi can activate before combat. It
  attacks unblocked for three, remains tapped, and cannot pay its tap cost in
  postcombat main.

Rust availability comes from the ordinary typed activation prompts, without
reading private readiness bookkeeping. XMage queries the actual activated ability
on a game copy; Forge queries a copied native spell ability for the controller.
Both native engines process normal turns and untaps. The tapped case compares
initial/postcombat state and availability, not every combat-priority boundary.
Both adapters passed their first attempts. The runtime and catalogue are unchanged.

The native inventory is now 305 scenarios: 290 exact and 15 retained discrepancy
scenarios, with the separate XMage skip-choice finding still outside the counts.
Haste grants and control changes retain local unit coverage only; these three
fixtures do not qualify them. Evidence: `artifacts/dauthi-readiness-evidence.json`,
`artifacts/dauthi-readiness-comparison/first/comparison.json` and
`data/references/dauthi-readiness-fixtures.json`. Whole-card/deck certification
and the full M1–M7 acceptance contract remain open.
