# M04 source-aware targeting and Equipment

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

## Remaining M04 scope

- Color is the supported protection quality. Other qualities, printed player abilities, Aura and Fortification attachment and protection exceptions, and generalized target-changing effects remain open.
- Ward costs support generic mana. Other mana requirements and nonmana costs remain open. Ward is modeled on battlefield permanents. Temporary grants use M01's fixed-object cleanup model. Layer-6 ordering between temporary grants and later ability-removal effects remains open.
- Equip retains the existing requirement for an attach-capable source at announcement. Equip variants with additional target restrictions and complete characteristic/attachment interaction coverage remain open.
- The new evidence is the authored Rust/replay/Session batch. Fresh M04 XMage/Forge target-set and transaction comparisons, card originals, and whole-card/deck qualification remain open. No acceptance status or historical receipt was revised.
- All processes ran with display variables unset and desktop GUI features disabled. The [focus policy](../TEST_FOCUS_POLICY.md) governed the run. GUI and manual acceptance remain pending.

Exact commands, counts, content and source hashes, and the preserved host test failure are in the [validation receipt](receipt.json).
