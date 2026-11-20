# Force of Negation and Adventure cast permission

Foulmire Knight is a black 1/1 Zombie Knight with deathtouch and a {B} cost.
Profane Insight is its {2}{B} black Instant — Adventure. The same physical
card appears as a creature in the hand and exile and as an instant with
mana value 3 while cast as the Adventure. Force can target Profane Insight.
The creature spell has mana value 1 and is outside Force's target set.
[Shared fixture](../../../../fixtures/card11-adventure/windows.json)
· [Pinned rules, CR 716.3–4](../../../../data/rules/MagicCompRules-20261106.txt)

| Profane Insight outcome | Exile and subsequent play |
| --- | --- |
| Resolves | Its controller draws an Island and loses 1 life. The card is exiled as Foulmire Knight with permission for that controller to cast it. The controller pays {B} and it resolves as a 1/1 with deathtouch. |
| Force of Negation counters it | Force pitches Ponder and pays zero mana. Force goes to its owner's graveyard and the Knight goes to its owner's exile. Both players stay at 20 life and Island stays in the library. The Knight and Profane Insight are unavailable from that exile identity. |

The two windows leave three untapped Swamps after the Adventure is cast.
This makes a missing cast choice distinguishable from a mana shortage for
either form. Profane Insight is also unavailable through its own resolution
permission. Both ordinary Session seat orders check that a zero payment fails
for the enabled Knight cast and that the wrong player and stale identities
cannot use the permission. The attempted cast after Force includes a Swamp in
the funding action and leaves that Swamp untapped. Rejected decisions preserve
the snapshot, both observations, the Session revision and the decision log.

## Rules scope

Registration pairs a creature with an untargeted `Definition::Spell`.
The existing CreatureCast and SpellCast decisions offer the normal and
Adventure casts at their respective timing. SpellCast announces the Adventure
characteristics before locking mana costs. The stack identity uses the
Adventure's name, printed mana cost, types, color and instructions. A zone
change restores the normal definition on the physical card. The existing
Siege back-face path and Adventure casts share type-sensitive cost projection.
[Registration](../../../../crates/mtg-core/src/game/definitions.rs)
· [Casting and resolution](../../../../crates/mtg-core/src/game/resolution.rs)

Only successful Adventure resolution establishes the Adventure permission
under CR 716.3d. It belongs to the resolving controller and lasts while
that exile identity exists. Countering uses the ordinary counter destination
and confers no permission. A separate Rust rules test covers the Adventure
cast of an opponent-owned card through Dauthi-style permission, ordinary
mana cost on the follow-up, copy cessation, persistence across cleanup and
expiry on a fresh exile identity. Adventure permission and temporary
free-play permission have separate lifetimes and costs.
[Permission checks](../../../../crates/mtg-core/src/game/permissions.rs)
· [Rules tests](../../../../crates/mtg-core/src/game/permissions/tests.rs)

The companion is opt-in for these scenarios. Targeted, modal, X-cost and
multiple-Adventure spells, general casting from other zones, other permanent
types, broader alternate-characteristic interactions and graphical acceptance
remain outside this slice. M03D's Belenon and Gideon originals and the remaining
CARD11 gates retain their existing dispositions. Whole-card, roster and campaign
qualification remain open. Earlier evidence packets retain their original
source and verifier fingerprints. [Counterspell ledger](../COUNTERS.md)
· [Face identity receipt](../../../m03d/FACE_IDENTITY.md)

## Reproduction

```sh
out=$(mktemp -d)
tools/card11-adventure/run.sh rust "$out/rust"
tools/card11-adventure/run.sh forge "$out/forge"
tools/card11-adventure/run.sh xmage "$out/xmage"
python3 tools/card11-adventure/compare.py "$out/rust" "$out/forge" "$out/xmage" "$out/evidence"
```

The runners hold the exclusive Git-common `magic-ai-serial-build.lock` and
use isolated offline trees. They unset desktop display and session sockets.
Java uses headless AWT and in-process decisions. Desktop UI compilation is
headless. Validation uses no graphical workspace, host input or focus change.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)
