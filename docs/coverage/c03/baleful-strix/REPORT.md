# Baleful Strix validation

Baleful Strix adds the 157th of 745 selected definitions from base
`3c773af7`. Two frozen Dimir Tempo variants use it in the main deck.
The list with one Strix still needs Snapcaster Mage. The list with two
still needs Hurkyl’s Recall. The total remains **343 of 1,595 frozen
variants with complete definitions**. [Frozen roster audit](identity-a01.json)

## Frozen definition and rules

The printed face is a blue and black 1/1 Artifact Creature — Bird with
mana cost `{U}{B}`, mana value 2, flying, and deathtouch. It uses the regular
creature form and mana payment path during the caster’s main phase,
with priority and an empty stack. The paired Session cases verify staged
payment, payment from the mana pool, and the generalist bot’s staged
payment. Wrong actors, stale revisions, wrong timing, insufficient or
wrong-colored mana, and reuse of a mana source leave the game and both
frames unchanged. [Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-37688720-03de-4eca-a82d-a0afe8d58adc.md) ·
[Registration](../../../../crates/mtg-cards/src/combat_family.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/baleful_strix_tests.rs)

| Printed clause | Evidence |
| --- | --- |
| Flying and deathtouch | Grizzly Bears is illegal as a blocker. Gilded Drake can block, and both creatures die when Strix assigns 1 damage and the Drake assigns 3. Neither player takes combat damage. Unable to Scream retains both card types, adds Toy and changes the body to 0/2 while removing both abilities. |
| When this creature enters, draw a card | The spell and permanent have separate zone identities. A single mandatory untargeted trigger goes onto the stack under the permanent’s controller before the draw. Counterspell prevents entry, Torpor Orb suppresses the trigger, Stifle counters the trigger, and Disenchant can remove the artifact while the controller’s trigger remains. The shared draw path gives the draw to the opponent under Notion Thief and handles a loss if the controller attempts an unreplaced draw from an empty library. |

Both printed clauses use zero targets, alternate costs, resolution choices,
searches, counters, tokens, and linked or delayed abilities. The blocking
case exercises flying against a plain ground creature and another flyer.
The shared mechanic owners retain broader combinations such as reach,
damage prevention, regeneration or indestructibility, simultaneous or copied
entries, and control changes during trigger handling. The applicable rules
for spell timing, zone identity, layered characteristics, blocking, lethal
damage, trigger ownership and draw replacement are pinned by paragraph.
[Frozen Oracle and rule hashes](identity-a01.json)

## Pinned native comparisons

Forge and XMage each matched **14 authored comparisons** across both
seats. The unchanged printed cards supplied all casts and effects. Both
adapters checked the paid spell, the entry and pending trigger (when
applicable), the resolution of a response, and each seat’s resulting hand,
library count, life, and graveyard. The combat window checked blocker
eligibility and the two deaths. [Comparison](comparison.json) ·
[Window inputs](../../../../fixtures/baleful-strix/windows.json)

| Original cases | Disposition |
| --- | --- |
| Forge `BasicBlockTests#noBlockingVsDeathtouch` | Passed. The AI blocking preference is a shared policy case with a different creature. The authored Strix case compares legal blocks and damage. |
| XMage `DeathtouchTest#simpleDeathtouchDuringCombat` and `TorporOrbTest#testWallOfOmens` | Passed. The original setups use Typhoid Rats and Wall of Omens. Their Strix counterparts compare the lethal trade and suppression of a self-entry draw. |
| XMage `SpotterThopterTest`, `AlibouAncientWitnessTest`, `SianiEyeOfTheStormTest`, `TheScarabGodTest`, `GravenLoreTest`, `OathOfJaceTest`, and `BrainInAJarTest` | All eight methods passed. Strix appears as library input for scry and related card effects. Those consumer effects have separate owners. |

The authored cases supply the native evidence for Strix’s printed abilities.
The archive
retains the original discovery and XML, the engine source and build hashes,
and the first-run diagnostic logs. The Rust adapter needed explicit combat damage
assignments after blockers. The Forge adapter needed to check the distinct
native card instance on the stack because Forge preserves its timestamp
during that move. The passing runs use those corrected checkpoints. The first C03 check in the
linked worktree needed the two historical A01 audit links made available
from the primary checkout.
[Raw evidence](raw.tar.gz)

## Replay and integration

Two Rust runs produced byte-identical recordings and projections. Both
strict readers verified 24 recordings. The desktop reader checked 344
permitted views across 172 checkpoints, including the actor’s action and
the newly drawn private card. Both readers rejected an illegal payment
and a modified opponent observation in each seat.
[Strict replay summary](replays.json)

A synthetic Strix deck reached a human choice in headless development mode.
Each exact frozen deck was tried in both slots. The preflight rejected
each entry with its remaining missing definition.
[Development results](receipt.json)

Workspace library tests (796), offscreen desktop tests (79),
cards, policy and replay integration tests (273), and targeted
runner integration tests (24) passed. Clippy passed for all workspace
targets and features. The coverage and freeze suite passed 35 tests.
The C03 generator verified all 846 files. Historical verification checked
94 archived source bindings. The frozen inputs, generated owner tickets,
and prior evidence match the base bytes.
[Preservation checks](receipt.json)

All Rust and JVM builds used the Git-common
`magic-ai-serial-build.lock`. Session, replay CLI, development worker and
native reference checks ran in headless processes with private runtime
directories and host display and activation channels cleared. Offscreen
desktop tests used application-local events in an in-memory egui context.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Build receipt](receipt.json)

## Open qualification

- C03 still needs independent whole-card and integration review. The
  underlying mechanic and R01 tickets retain their own broader obligations.
  [C03 owner ticket](../../../../tickets/parallel-implementation/selected/card-37688720-03de-4eca-a82d-a0afe8d58adc.md)
- P03 needs live human acceptance. The Session, replay and desktop checks
  in this receipt ran headlessly or offscreen.
  [P03 gate](../../../../tickets/parallel-implementation/p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- A01 and B02 still need the two remaining definitions for the affected lists,
  production deck admission, and complete paired campaigns with sideboarding,
  worker-count parity and resume equivalence.
  [A01 gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
  [B02 gate](../../../../tickets/parallel-implementation/b02-recover-featured-match-campaigns-with-qualified-deck-admission.md)

## Reproduce

Use the project and engine commits in the receipt. The native scripts use
the pinned clones and Maven cache in the primary checkout’s `.tmp` by
default. The historical guard reads archived inputs from the primary
checkout’s `artifacts/` and `.tmp/references/xmage`. Where the linked
worktree has a separate `artifacts/`, the live generator also resolves the
A01 links under `a01-registry-gap-0vPRbn/` and
`a01-registry-current-iP65lO/` using read-only links to the original audits.

```bash
run=$(mktemp -d /var/tmp/baleful-strix-validation.XXXXXX)
tools/baleful-strix/run-rust.sh "$run/rust"
tools/baleful-strix/run-native.sh forge "$run/forge"
tools/baleful-strix/run-native.sh xmage "$run/xmage"
python3 tools/baleful-strix/validate.py compare \
  "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
