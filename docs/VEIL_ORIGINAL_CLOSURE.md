# Veil original-method closure contract

No original translation is credited by authored Veil traces. This document replaces
“companions pending” as an unspecified task with concrete requirements and bounded
applicability decisions. Every source/method and disposition is bound in
`data/references/veil-implementation-dispositions.json`. Qualification stays open.

## Required exact translations

`HexproofPlayerTest.veilOfSummerOpponentCantTargetTest` and
`veilOfSummerControllerCanTargetThemselfTest` directly cast Veil. Both are required
for original-method closure, not waived. Translate their actual setups, turn/phase,
Forest payment, Liliana Vess +1 activation/loyalty/targeting and Memnite discard
behavior. The opponent case must preserve the original turn-two timeline and
leave Memnite in hand; the own-source case must permit self-targeting and discard
Memnite. Native script rejection/absence of the illegal +1 must be distinguished
from a resolving ability countered by the rules. Compare loyalty, hands, graveyard,
the actual source/controller identity and target decisions, not just counts.

`HexproofTest.test_AI_MustTargetOnlyValid_2` directly casts Veil during upkeep.
Its complete assertions require no discard, Liliana loyalty **3**, and actual
native AI selection of **-2**, despite its comment saying “no activated abilities.”
Keep that discrepancy visible: the assertions, source and resulting actions are
authoritative. The fixture contains Balduvian Bears, Matter Reshaper, Swamp,
Mountain and Forest. Matter Reshaper's death trigger and Bears' combat text are
not exercised (both remain in hand); exact characteristics/hidden-hand choices
are still required. Implementing their unused death/combat abilities is not a
prerequisite for this method's bounded translation, and does not qualify them.
Native AI scoring internals are engine-specific; a local bot must be tested for
legal, useful decisions separately. That distinction does **not** waive this
original's -2 action, no-discard or loyalty assertions. Until a translation can
execute those operations with the real companions, this required method is open.

## Smallest legitimate companion seam

The current engine has a Planeswalker card-type tag and damage target TODO, but no
planeswalker definition, loyalty objects/costs, loyalty activation decisions or
unrestricted target-player discard. Giving an artifact the name Liliana, using
Bauble's look ability, or directly changing loyalty/hand contents would be a
substitution. None is admitted as an exact translation here.

Implement these reusable pieces in order, with corresponding ordinary Session,
Worker, replay, observation and source identity checks. This is a concrete next
implementation boundary, not an approved waiver or whole-engine rewrite:

1. A `Definition::Planeswalker` with real {3}{B}{B}, Legendary/Liliana metadata,
   starting loyalty 5 and a typed list of loyalty abilities. Add a genuine
   `Loyalty` permanent counter kind. Entering/resetting objects applies starting
   loyalty; zero-loyalty SBAs, damage and actual counter observations use the
   shared state/zone paths. Initial battlefield fixtures get the same starting
   loyalty. Do not implement it as an extra creature/artifact type.
2. A loyalty activation action/prompt whose source is an exact battlefield ID.
   Enforce actor=current controller, active-player sorcery timing, empty stack,
   one loyalty activation per permanent per turn, signed loyalty costs and
   atomic validation before cost. Save ability controller and source-card colors
   in the existing targeted stack ability. Keep use-once history on the object,
   reset at the true turn boundary and clear on zone identity changes.
3. `TargetPlayerDiscard {count:1}` as a real targeted effect. Target enumeration
   and resolution must use M01, so opposing black Liliana cannot select a Veil
   player and own black Liliana can. The targeted player chooses from their own
   complete hand, including lands; never reuse Thoughtseize's nonland-only,
   source-controller choice. Expose the choice only to its actor, move through
   normal zones, and test empty hands and target becoming illegal in response.
4. Liliana -2 is an untargeted controller instruction: privately search any card
   in their library, then shuffle with the shared random tape, then put the chosen
   card on top. Do not reorder the shuffle or reveal private library contents to
   the opponent. It costs two real loyalty and consumes the same per-turn use.
   No search is available to the other seat. Native AI original results must bind
   this actual action and resulting loyalty, not a “pass” with invented counters.
5. Register a test-only **bounded** Liliana companion definition containing the
   exercised +1/-2 clauses, with an explicit incomplete-card label and fail-closed
   unimplemented -8 selection; do not register it for normal play as whole-card
   support. Alternatively implement -8 before normal registration. Register real
   Memnite {0}, 1/1 Artifact Creature, and inert in-hand Matter Reshaper printed
   characteristics with explicit unused-text disposition. Translate the three
   original methods by name with exact native comparisons; only executed receipts
   can change `rust_translation`/`shared_native_comparison` statuses.

These changes are **not yet implemented**. They require a broader shared
planeswalker/loyalty boundary than Veil's card/history work. The feature-gated
qualification transition helpers implemented in this branch are for authored
native fixtures only; they intentionally cannot activate loyalty, discard a card
or manufacture original-method results. Original closure is not slot-ready and
the VEIL ticket cannot be marked complete on the basis of the new authored passes.

## Related and unrelated methods

The other twelve originals do not cast Veil. Each has an explicit method-level
entry describing whether it contributes a related M01 targeting regression,
M02 static-countering work, or unrelated card/AI behavior. Exact translations of
those other cards stay with their owners; “not required for Veil original closure”
is a scope decision about this ticket, not acceptance/translation credit elsewhere.
In particular Ranger's Guile/Into the Void multitarget resolution is relevant
shared regression evidence, but does not translate itself into a Veil test;
Peace Talks' attack prohibition, spells/activated-only distinction and next-turn
duration are outside Veil's text. Loxodon Smiter's printed static prohibition is
not Veil's resolving player rule. The three-Bolt AI log method has no hexproof or
Veil effect at all. The table retains their original pending statuses separately.
