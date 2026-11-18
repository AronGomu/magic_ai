# M04 source-aware targeting and Equipment

## Aura and Fortification attachment validation

Continuation from `55a920d3`. Aura definitions specify one permanent card type,
with an optional “you control” requirement. They use the ordinary targeted
cast, payment and ward paths. The engine checks enchant legality during
announcement and again on resolution. A legal Aura enters attached under
the spell controller, with a fresh battlefield identity and its attachment
in place before entry observers run. An illegal target sends the spell to its
owner's graveyard through the existing zone-move path.

Fortifications are artifact permanents. Fortify uses the same sorcery-speed
activation lifecycle as Equip, with land targets the activating player
controls. Losing that control before resolution prevents attachment. Losing
it after attachment is legal. The Aura's own “you control” condition continues
to apply after entry. The protocol exposes Fortify through the normal
priority prompt, staged query and action. The controlled policy and desktop
form use the same prompt.

The attachment validator uses current source and recipient characteristics.
Color and card-type protection apply both when attaching and during
state-based actions. Shroud, hexproof and ward apply to targeting. During
the shared state-based loop, an illegal or unattached Aura moves to its owner's
graveyard. An illegal Equipment or Fortification detaches on the battlefield.
The existing optional Equipment attachment still uses the untargeted path.

Project-original fixtures cover both seats, exact Aura and Fortify targets,
protection before Aura resolution, land type loss before Fortify resolution,
protection gained after both attachments, ward, shroud gained after attachment,
and recipient control changes. Session exercises both seats through a seeded
match, compares both views with the direct engine, and checks stale, wrong-seat
and illegal submissions. Rules recordings use schema 53 and bind Fortify
prompts, Aura and Fortification definitions, and public attachment state.
Schema 52 evidence remains pinned to its historical engine. Scenario input
stays at schema 5.

This slice covers ordinary Aura spells targeting permanents. Aura entry
outside spell resolution, copying or transforming into an Aura on entry,
Aura entry replacements that change controller, copy or face, player
attachments, multiple enchant restrictions, moving or exchanging Auras,
bestow, Roles, attachment exceptions to protection, reconfigure, and
ability variants such as multiple Fortify costs remain open. Fortification
copy templates and Siege back faces remain outside the tested entry slice. Equipment's
prior activation boundary and the prior targeting, ward and layer-6 gaps
remain open. Additional Aura and Fortification card abilities and catalogue
registration are separate work. Native XMage/Forge target comparisons,
original card translations, whole-card and deck qualification, and graphical
and manual acceptance remain pending. See the [attachment receipt](attachments-receipt.json)
for the serial headless evidence and rule and Oracle pins.

## Card-type protection and fixed ward payments

Continuation from `32095e6f`. Protection can match any supported card type.
Spell and ability targeting, Equipment attachment and detachment, blocking,
and the affected player's damage replacement decision use the same predicate.
The predicate reads current characteristics, including type changes and copies.
Departing battlefield sources retain their last-known colors and types for
pending abilities. The ability's controller still governs hexproof and ward.

Ward can request fixed colored or colorless mana alongside generic mana, or a
fixed amount of life. Mana uses the existing `PayMana` prompt and exact payment
validator. The policy chooses mana that satisfies a missing fixed requirement
before spending sources on generic mana. Life uses a shared `PayLife` prompt
with affordability reported by the engine. The engine accepts payment down to
zero life and applies state-based actions when ward finishes resolving. The
policy declines a lethal life payment. Declining either cost uses the existing
counter path, and a missing stack identity skips the payment request.

The project-authored tests exercise exact replay target sets and both payer
seats for generic mana, colorless mana and life. Core checks cover mixed mana,
unaffordable and exact-life payment, type protection against a departed
source, damage replacement ordering, blocker pairs, and Equipment. The
Session checks compare both observations against the direct engine and reject
stale, wrong-seat and invalid payments. Rules recordings use schema 52 and
reject schema 51. Scenario input remains schema 5.

Other protection qualities, Aura and Fortification, attachment exceptions,
printed player abilities, generalized target changes, and the prior layer-6
and Equip boundaries remain open. Ward with variable amounts, hybrid or
Phyrexian symbols, discard, sacrifice or other payment requirements remains
open. Native XMage/Forge comparisons, original translations, whole-card and
deck qualification, and graphical and manual acceptance remain pending.
The [continuation receipt](source-qualities-receipt.json) records the headless
checks, source and content hashes, local rules and Oracle pins, and BUILD
release. Earlier evidence follows below.

## Color protection and generic ward

Base `ffb1b87c`. This advances the [M04 ticket](../../tickets/parallel-implementation/m04-complete-source-aware-targeting-and-attachment-restrictions.md) through a bounded color-protection and generic-mana ward batch. The new fixture definitions belong to the project.

| Area | Behavior at this revision |
| --- | --- |
| M01 targeting | Shroud, hexproof and color hexproof already used the effect's target domain, source colors and stack ability controller at selection and resolution. Stack spell and ability filters stay independent of their source permanent's restrictions. The existing target path now also checks color protection for either controller. The preselected sole-opponent phase target is checked when its ability is stacked. |
| Equipment | Equip candidates and submissions share the same validator. Resolution and optional untargeted attachment use the same attachment check as state-based detachment. The check uses the Equipment's current colors and the recipient's active protection. An exchange preserves an otherwise legal attachment across controllers. Shroud affects Equip targeting and permits an existing attachment. |
| Damage and combat | Color protection excludes matching blockers and supplies prevention to M05's affected-player replacement journal. The journal handles competing effects and unpreventable damage through its existing rules. Divided damage retains committed allocations and skips each illegal portion. |
| Ward | Capture each applicable permanent's ward instances, controller and payer at target selection, before costs. Casts, modes, divided spells, replicate casts/copies, targeted land and loyalty abilities, and selected trigger targets feed ordinary trigger stacking. Equip selects only the activating player's creatures and the supported artifact activation targets a player. Ward arising during trigger target selection waits for the next APNAP batch. |
| Ward payment | The controller captured when the spell or ability targeted the permanent sees the same `PayMana` prompt used by existing tax effects, including in-resolution mana abilities. Declining uses the shared counter path for spells or abilities. Costs already paid stay paid, absent stack identities skip payment, and uncounterability still applies. Session revisions and Game's transaction handling reject stale or illegal responses. |
| Evidence compatibility | Rules recording schema 51 binds ward instructions and deferred trigger batches. It explicitly rejects schema 50. The source/content hashes and both observer views are verified by ordinary replay. Scenario input schema stays 5. |

The new replay test covers two seats crossed with pay and decline. It checks exact cast candidates for the two fixture permanents, a payment prompt with one untapped source, both public projections and final damage/mana. It also tests rejection of a missing payment prompt, mutated restrictions in each observer, and schema 50. The Session test drives both payer seats through real match startup and targeted cast queries, compares both observations with the direct engine after each accepted action, and submits the policy's response after checking wrong-actor, invalid-payment and stale-revision rejection. Existing M01 replay, Session and Worker tests retain their own accepted expectations.

The local rules pin is CR 601.2, 603.3, 605.3a, 608.2b, 615–616, 701.3, 702.11, 702.16, 702.18, 702.21, 704.5n and 707.10c. The pinned Oracle archive provides reference rows for Gilded Drake's optional target and illegal-target exception, Cori-Steel Cutter's optional attachment and Equip, Pyrokinesis's division, Waterfall Aerialist's ward and White Knight's color protection. The receipt identifies the exact archive and rows.

### Remaining scope at the color-protection and generic-ward revision

- Color is the supported protection quality. Other qualities, printed player abilities, Aura and Fortification attachment and protection exceptions, and generalized target-changing effects remain open.
- Ward costs support generic mana. Other mana requirements and nonmana costs remain open. Ward is modeled on battlefield permanents. Temporary grants use M01's fixed-object cleanup model. Layer-6 ordering between temporary grants and later ability-removal effects remains open.
- Equip retains the existing requirement for an attach-capable source at announcement. Equip variants with additional target restrictions and complete characteristic/attachment interaction coverage remain open.
- The new evidence is the authored Rust/replay/Session batch. Fresh M04 XMage/Forge target-set and transaction comparisons, card originals, and whole-card/deck qualification remain open. No acceptance status or historical receipt was revised.
- All processes ran with display variables unset and desktop GUI features disabled. The [focus policy](../TEST_FOCUS_POLICY.md) governed the run. GUI and manual acceptance remain pending.

Exact commands, counts, content and source hashes, and the preserved host test failure are in the [validation receipt](receipt.json).
