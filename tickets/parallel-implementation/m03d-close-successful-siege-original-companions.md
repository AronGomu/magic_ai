# M03D — Close successful Siege original companions and face characteristics

Status: proposed; explicit unimplemented full-M03 evidence blocker. Owner: M03,
with M06 for characteristic/static effects and P03 for casting decisions.

Pinned originals: XMage revision `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`,
`BattleDuelTest::testDefeated` and `GideonTest::testGideonJuraNoPrevention`.
Native Belenon execution/checkpoints are preserved in M03A receipts; there is no
passing full Rust translation of that original. Do not substitute a non-Siege,
an empty enchantment or a fake creature/artifact planeswalker.

## Exact dependencies and acceptance

- Invasion of Belenon must use its real Knight entry token (2/2 white/blue,
  vigilance), real Siege defense/protector/trigger and its Belenon War Anthem
  back face: white color indicator, enchantment type and +1/+1 to creatures its
  controller controls. Reproduce original normal costs/timing and Explosive
  Impact. Compare entry, defense zero while trigger lives, exile/transformed
  cast, and final 3/3 Knight, targets and both observations/replay.
- Generic DFC identity/face characteristics must preserve the original card,
  owner, front characteristics outside supported face-up stack/battlefield
  contexts, indicators, mana value, back-face costs/restrictions and zone reset.
  Current M03A supports only simple permanent back-face definitions and rejects
  land/spell/naming-choice backs at setup; expand this via real casting contracts,
  not empty instructions. Its private front-ID map is a bounded seam, not a
  general DFC/copy characteristic implementation.
- Gideon Jura original requires real loyalty activation, animation into a
  planeswalker creature and Leyline of Punishment's prevention bypass. Compare
  both marked creature damage and removed loyalty; do not count a vanilla
  planeswalker primitive as this original. VEIL's activation metadata can be
  reused; do not duplicate M03's planeswalker state/cost primitive.
- Add original applicability/companion dispositions and native traces for the
  successful branches. Keep all historical discrepancies and failures. Parent
  review is required; no whole-card qualification follows from the primitive.

## Blocked by

- [M03A](m03a-validate-spell-damage-target-state-domain.md)
- [M03B](m03b-route-siege-casts-through-shared-host-decisions.md)
- [M06](m06-complete-characteristic-and-control-layer-dependencies.md)
- [M05](m05-complete-replacement-prevention-and-zone-event-routing.md)

## Blocks

- [M03](m03-support-planeswalker-and-battle-damage-targets.md)

## M06 companion seam handoff

The bounded M06 [implementation report](../../docs/m06/REPORT.md) documents the
indicator/controller-anthem registration APIs and explicit multi-layer animation
evaluator. Its final Belenon companion comparison is not an exact Rust
translation of `testDefeated`; Gideon activation, expiry, prevention and damage
routing remain pending. This link changes no M03D acceptance or historical seal.

## Installed M06 runtime boundary

The [M06 integration report](../../docs/m06-integration/REPORT.md) now documents
an installed `Instruction::ContinuousEffect` lifecycle. A real loyalty ability
can use `Selection::Source`, additive Creature/Human/Soldier characteristics,
base 6/6 and `Duration::UntilCleanup`; current types feed creature and loyalty
damage consumers. Source identities, clocks, duration and both observations are
persisted/recorded under rules schema 43. This provides an executable companion
API, not an exact Gideon or Belenon original translation. The prevention bypass,
complete real card definitions, DFC/MV and original intermediate comparisons
remain this ticket's explicit obligations.

## Supported face identity and mana value handoff

The [face identity report](../../docs/m03d/FACE_IDENTITY.md) records the
object-aware implementation and validation for registered nonmodal permanent
faces, including transformed casts, copies and off-zone resets. This increments
the generic face acceptance within the supported model. The original companion
comparisons, qualification and unsupported face branches retain their prior
dispositions.

## Adventure casting handoff

The [printed Adventure comparison](../../docs/coverage/q02/card11-adventure/REPORT.md)
exercises alternative spell characteristics on the stack and restores the
normal card on departure. It uses the same cost projection as the supported
Siege transformed cast and grants exile permission through Adventure
resolution. The Belenon and Gideon originals and unsupported double-faced
card branches remain open.
