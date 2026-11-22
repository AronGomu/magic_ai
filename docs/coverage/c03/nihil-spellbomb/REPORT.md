# Nihil Spellbomb A01 and C03 validation

## Frozen definition

Nihil Spellbomb is a colorless artifact with mana cost {1}, mana value 1,
and black color identity. The implementation uses the two Oracle clauses
bound to `b713e49f-1b13-42d1-91f2-cc7a579e7614`. The frozen row has one
face, zero keyword bindings, and zero generated object dependencies.
[Card owner](../../../../tickets/parallel-implementation/selected/card-b713e49f-1b13-42d1-91f2-cc7a579e7614.md) ·
[Oracle and rules bindings](identity-a01.json)

| Oracle clause | Verified behavior |
| --- | --- |
| Tap and sacrifice to exile target player's graveyard | The shared artifact activation checks control, priority, tap readiness, ability restrictions, and the player target before committing the cost. Either player can be targeted, including one with an empty graveyard. Resolution checks target legality again and moves the cards currently in that graveyard. |
| When this artifact goes from the battlefield to a graveyard, the controller may pay {B} to draw | The shared zone batch uses the actual destination and pre-event controller and abilities. The trigger queues above the sacrifice activation and survives the source moving again. The resolving controller can stage mana abilities, pay black mana, or decline. Payment runs the ordinary draw instruction. |

Ordinary Session cases cover the {1} cast, new zone identities, an off-turn
bot activation and payment, Stifle on either stack object, a target gaining
hexproof, and funding with Lotus Petal after the source has left the
graveyard. A control transfer under Null Rod shows that the new controller
receives the trigger while the owner's card goes to their graveyard.
Simultaneous Meltdown destruction stacks both triggers in APNAP order.
Notion Thief and an empty library exercise ordinary draw routing and loss.
[Definition](../../../../crates/mtg-cards/src/graveyard_lands_family.rs) ·
[Zone triggers](../../../../crates/mtg-core/src/game/deaths.rs) ·
[Resolution payment](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/nihil_spellbomb_tests.rs)

## Pinned comparisons

All 20 native comparisons match Rust across five windows, both seats and
both pinned engines. Projections compare stack order, graveyards, exile,
hand and library counts, and the tapped payment land before the event,
after stacking the abilities, after the payment decision, and at the end.
The adapters also check tap and sacrifice, native zone identity, target
selection, and who receives the payment decision.
[Shared windows](../../../../fixtures/nihil-spellbomb/windows.json) ·
[Comparison](comparison.json) ·
[Engine pins](../../../../data/reference-engines.json)

| Window | Result |
| --- | --- |
| Activate and pay | The black payment draws before the opposing graveyard is exiled. |
| Activate and decline | The available Swamp stays untapped. The self-targeted sweep exiles Spellbomb along with its owner's other graveyard card. |
| Empty graveyard and no black source | The target remains legal and the draw is declined. |
| Leyline of the Void | The sacrificed card goes straight to exile and the stack contains only the exile activation. |
| Disenchant | Destruction queues the optional draw, which resolves after the controller pays. |

The pinned native test census found four Forge mentions in deck inventories
and zero XMage test references to the card. The authored cases supply the
printed-ability comparisons. The archive retains two draft XMage failures.
The first adapter used APIs from a later Java release. The second sampled
the stack before XMage placed the pending trigger at its next priority
boundary. The corrected adapter passed with the pinned engine sources.
[Native census, JUnit reports and logs](raw.tar.gz)

## Replay and roster

Both Session observers see the public stack and zone changes. Only the
decision actor receives the payment prompt, and the draw stays private to
its recipient. Illegal or stale submissions preserve the state and Session
revision. Repeated runs produced 28 byte-identical strict recordings and
10 byte-identical projections. The runner verified all 294 checkpoints.
The headless desktop reader matched 108 seat perspectives. Both readers
rejected underpayment, a wrong payer, an altered second-seat observation,
and a missing optional-effect prompt flag. The in-memory desktop form
exercised pay and decline in both seats. Validation used headless processes
or in-memory form input. Rust and native builds used the common Git build
lock.
[Raw recordings and build logs](raw.tar.gz)

The workspace library suite passed 655 tests with eight ignored. The
card and replay suites passed 258 tests, and the shared-session regressions
passed 16. The desktop replay suite passed 11 tests and the in-memory
forms passed 47. Formatting and workspace Clippy with all targets, all
features and warnings denied passed. The S02 freeze, 846 generated C03
files, and archived coverage inputs verified against their pinned bytes.
[Validation counts, source tree and artifacts](receipt.json)

At `fdd69a93`, Spellbomb adds one selected definition, raising the count
from 127 to 128 of 745. Its 142 copies occur in 99 variants. Four Dimir
Tempo variants become definition-complete, bringing the roster from 131
to 135 of 1,595. Another 24 Dimir Tempo variants now need only Snuff Out.
With Snuff Out, 162 definition-complete variants are projected, including
three that already lacked only Snuff Out at the base.
[Frozen roster delta](identity-a01.json) ·
[Dimir Tempo owner](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[Snuff Out owner](../../../../tickets/parallel-implementation/selected/card-324824cb-f938-401c-b9b5-d8908b431ef0.md)

## Remaining qualification

A merge preview with Snuff Out at `7912965b` found one conflict in the
live coverage guard. Integration must pin both cards in the scanner
membership and update the compiled catalogue count to 175. The joint
tree still needs validation.
[Live coverage guard](../../../../tools/test_coverage_index.py) ·
[Compiled catalogue guard](../../../../crates/mtg-cards/tests/family_registration.rs) ·
[Merge preview](raw.tar.gz)

Whole-card qualification requires independent review and live manual
desktop acceptance. Production admission for affected variants requires
the frozen deck gates, including paired full matches, sideboarding,
worker-count parity and resumed-trace equivalence. Any additional
Spellbomb interactions exercised by those matches need their own evidence.
[A01 acceptance criteria](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
[Test focus policy](../../../TEST_FOCUS_POLICY.md)
