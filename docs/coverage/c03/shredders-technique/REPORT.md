# Shredder's Technique validation

Shredder's Technique supplies the final missing definition for one frozen
Hogaak Tempo variant from base `83116a8c`, raising the number of variants
with complete definitions from 340 to 341 of 1,595. That variant uses two
sideboard copies. Two other Hogaak Tempo variants use one sideboard copy
apiece and still need the separately assigned End of the Hunt.
The compiled catalogue covers 155 of 745 selected identities. The
completed variant passed headless development preflight in both deck slots.
[Compiled catalogue and variant IDs](identity-a01.json) · [Validation receipt](receipt.json)

## Frozen definition

The printed spell is a black sorcery with mana cost `{2}{B}` and mana
value 3. Its Sneak alternative costs `{B}` and returns an unblocked
attacker the caster controls to its owner's hand. The caster can announce
it with priority after blockers have been declared on their turn,
including with a spell already on the stack. A blocked attacker stays
blocked after its last blocker leaves combat. The printed mana value
remains 3 when the alternative is paid.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-d92714c0-4e22-47f9-a4d4-405894e734d0.md) · [Oracle and rule hashes](identity-a01.json)

The staged form collects a target and a separate attacker choice, then
funds the locked cost through the normal mana prompt. The attacker moves
before the spell resolves and gets a new zone identity. A counter or a
target that becomes illegal leaves the cost paid. This also applies when
the attacker returned as the cost was the chosen target. Wrong actors,
revisions, mana allocations, targets and return choices leave the game
and both Session frames unchanged.
[Shared casting machinery](../../../../crates/mtg-core/src/game/casting.rs) · [Session cases](../../../../crates/mtg-runner/src/session/shredders_technique_tests.rs)

The shared destruction path checks the target's current types and
applies the life loss after a successful destruction. If Rest in Peace
redirects the enchantment to exile, the caster still loses 2 life.
Indestructibility and regeneration prevent the loss. This sorcery
resolves only the destruction and conditional life loss. Sneak's tapped
and attacking entry and defender tracking apply to permanent spells.
[Shared resolution](../../../../crates/mtg-core/src/game.rs) · [Destruction tests](../../../../crates/mtg-core/src/game/destruction/tests.rs)

## Native cases

Forge and XMage each matched all 20 authored comparisons across both
seats. The adapters compared target candidates, the paid spell, and
resolution. XMage also passed all nine unchanged original Sneak tests.

| Authored windows | Checkpoints compared |
| --- | --- |
| Printed cost against a creature, enchantment, or indestructible creature | Legal targets, paid spell, destination and caster's life |
| Rest in Peace | Both exiles and the life loss |
| Sneak targeting a creature or enchantment | Cost paid in the declare blockers step, returned attacker and resolution |
| Damping Sphere after Lotus Petal | Added generic mana on the alternative cost and printed mana value 3 |
| Counterspell and Disenchant responses | Spell and target destinations, retained return cost, and no life loss |
| The spell targets the attacker returned to pay Sneak | Battlefield target at announcement, fresh hand identity and failed resolution |

The native comparisons for this exact card are newly authored. The search
at both engine pins also located XMage's original Sneak suite.

| Original methods | Applicability |
| --- | --- |
| `test_Sneak_AttackSamePlayer`, `test_Sneak_AttackSamePlaneswalker`, `test_SneakAndPlaneswalkerLeft_NotAttacking` | Ordinary return costs and the declare blockers window are shared. Permanent entry and defender tracking qualify with their respective permanent spells. |
| `test_SneakAndCopy_DoubleMajor` | A permanent spell copy enters attacking using the original spell's cost choice. That entry interaction belongs to the permanent spell owner. |
| `test_SneakFromGraveyard_NinjaTeen`, `test_SneakFromGraveyardAndModalDoubleFaced_NinjaTeen`, `test_SneakFromGraveyardAndTransformingDoubleFaced_NinjaTeen` | These cases exercise the Sneak and graveyard permission granted by Ninja Teen's third level. |
| `test_SneakAndEntersTrigger_TurncoatKunoichi`, `test_SneakAndTokensAttackChosenDefenders_TheLastRoninsTechnique` | These cases use the payment choice in an entry trigger and in token creation. Each qualifies with the respective card. |

[Window inputs](../../../../fixtures/shredders-technique/windows.json) · [Native projections and original methods](comparison.json) · [Raw results](raw.tar.gz)

## Replay and isolation

Two Rust runs produced byte-identical recordings and projections. Both
strict readers verified 30 recordings. The desktop reader checked 632
permitted views across 316 checkpoints, including which seat could see each
action and the returned attacker's fresh hand identity. Both readers rejected
an illegal return choice and a modified opponent hand view in both seats.
[Replay summary](replays.json) · [Session cases](../../../../crates/mtg-runner/src/session/shredders_technique_tests.rs)

All builds used the Git-common `magic-ai-serial-build.lock`. The development
and replay readers ran headlessly, and Forge and XMage used headless JVMs.
The 67 desktop form tests used an in-memory egui context and application-local
AccessKit events. Each run used a private runtime directory with host
display and activation channels unset.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

Workspace library tests, the cards and replay integration suites, and
all-feature Clippy passed. The coverage checks verified 846 generated C03
files and 94 archived source bindings. The frozen data, generated owner
tickets and prior receipts match the source bytes from the base commit.
The raw archive retains the failing adapter builds and the rejected
damage-only unit-test setup alongside the passing runs.
[Preservation checks](receipt.json)

The expanded runner regression job found one baseline failure in
`decline_and_target_loss_leave_no_copy_or_cast_permission`. On both
`83116a8c` and this branch, the stale cast returns `IllegalObject` and
the assertion expects `Object`. The archive retains both failing logs
and the passing rerun of the selected mechanics and atomic Session tests.
It also retains the partial log from a broader match run that was stopped
while several cases were still running. Campaign qualification remains open.
[Regression logs and disposition](receipt.json)

## Remaining qualification

- C03 still needs independent whole-card and integration review. Broader
  Sneak support for permanent entry, granted abilities and their applicable
  upstream consumer translations remains with the shared mechanics owners.
- P03 still needs live human acceptance. The automated checks exercised
  the Session, stock replay readers and application-local desktop form.
- A01 and B02 still need production admission and complete paired
  campaigns, including sideboarding, worker-count parity and resume
  equivalence.

[C03 owner ticket](../../../../tickets/parallel-implementation/selected/card-d92714c0-4e22-47f9-a4d4-405894e734d0.md) · [A01 gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the source and engine commits in the receipt. The native harnesses
use the pinned repositories and Maven cache beneath the primary
checkout's `.tmp` by default. The historical guard uses the original
`artifacts/` and `.tmp/references/xmage` data as read-only inputs.

```bash
run=$(mktemp -d /var/tmp/shredder-validation.XXXXXX)
tools/shredders-technique/run-rust.sh "$run/rust"
tools/shredders-technique/run-native.sh forge "$run/forge"
tools/shredders-technique/run-native.sh xmage "$run/xmage"
python3 tools/shredders-technique/validate.py compare \
  "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
