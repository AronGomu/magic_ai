# VEIL opponent-original harness adjudication

Status: **proposed parent acceptance in the pinned supported model**. The remaining
opponent case is a narrowly adjudicated test-harness trajectory, not a missing
valid-play behavior. Its exact translation credit remains **zero**. The two genuine
exact originals retain their credit. No production Rust, original method, native
adapter, compiled binary or raw trace changed in this follow-up.

The disposition is:

> original assertion passes but scripted illegal announcement is not a valid legal-play translation

## Pinned bypass and required rules behavior

At XMage `688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`, the unchanged
`HexproofPlayerTest.veilOfSummerOpponentCantTargetTest` scripts Liliana's +1 at
protected player One after Veil. The original final assertion only requires One's
graveyard to contain Veil alone; both retained trajectories satisfy it.

The exact injection path is pinned by full source hashes, excerpt hashes and nine
retained compiled-class hashes in
[data/references/veil-opponent-harness-disposition.json](../data/references/veil-opponent-harness-disposition.json):

1. `CardTestPlayerAPIImpl.activateAbility(..., Player target)` (2172–2176) encodes
   `$targetPlayer=` in the scheduled command.
2. `TestPlayer.priority` (636–665) installs its target-handling groups and activates
   the copied ability. `AbilityImpl` (394–404) calls `controller.addTargets` in test mode.
3. `TestPlayer.addTargets` / `handlePlayerTarget` (348–398) resolve the named player
   and directly call `Target.addTarget`, without checking `canTarget`.
4. `TargetImpl.addTarget` (348–374) inserts that target and marks it chosen.
   `isChosen` (258–275) checks target cardinality; `Targets.makeChoice` (89–142)
   skips an already-selected target and returns that chosen status.
5. `PlayerImpl.playAbility` (1602–1631) uses the normal provisional stack path;
   `AbilityImpl` proceeds to cost payment (426–470). `PayLoyaltyCost.pay` adds the
   loyalty counter. The independent legal path in `TargetPlayer.canTarget`
   (81–97) still calls `player.canBeTargetedBy` and excludes One.

These extra helper class hashes are read-only pins of retained build files,
**not retroactively claimed JVM-loaded-class observations**. The existing executed
observer/engine loaded-class, archive, source, binary, log and JUnit gates remain
mandatory and unchanged.

Frozen rules `MagicCompRules-20261106.txt`, SHA-256
`524f5195a1e5f54bb13c735edf399ac717a4458e2713f398d1a3e6877186b829`,
require legal target choice and legality checking before cost completion
(601.2c/e, applied to abilities by 602.2b). Player/quality hexproof prohibits this
target (702.11c/d). An illegal attempt is reversed, including payments, and the
player retains priority (601.2, 734.1–2). Loyalty timing/cost rules 606.3–4 also
remain pinned. Rust's atomic `Error::Target` is the required announcement failure;
resolving/fizzling an already-paid illegal announcement is not a legal-play substitute.

## Exact retained difference and fail-closed gate

Native and Rust normalized stages 0–15 agree completely. At turn2 postcombat main,
both candidate lists are exactly `[Two]`: protected One is rejected. The actual
Rust priority prompt includes +1 at Two and excludes +1 at One.

Native extra stages16/17 show the helper-injected +1 at One, loyalty5→6, then an
empty stack without discard. Native stage18 and Rust stage16 agree except for
that retained loyalty6 versus5. Rust rejection leaves the entire state hash
unchanged at `704e439aa9eca652af1db0fd78b95975ff8922c48b299d767edd5e6118feb843`,
also bound to actual ordinary recording checkpoint33.

The checker retains all before/after projections, the extra native stages,
aligned difference paths and the unchanged atomic rejection. It requires the
exact frozen helper/rules/class signature and full projection digests, legal
candidate agreement, original final assertion agreement, and this precise
injection/cost/fizzle delta. Any new target, state, cost, timing, source, stage or
rejection difference fails and requires re-adjudication. It never marks this
method exact or awards a third translation credit.

Eighteen focused Python tests pass, including five adjudication-specific tests.
Focused negative regressions mutate legal candidates, the injected target,
hands/graveyards, extra stages, rejection error/hash/action, helper source/class
pins and frozen rules. Independent semantic checks also reject an attempted
signature refresh hiding new legality/final-state differences.

## Evidence, scope and handoff

The current read-only receipts are indexed by
[veil-harness-adjudication-receipt.json](veil-harness-adjudication-receipt.json).
Original raw evidence remains under `artifacts/veil/exact-originals-01/runs/third/`
and `artifacts/veil/exact-rust-05/`; prior mismatch reports and failures remain.
The initial negative-test attempt included a mutation that left an already-true
field unchanged; that synthetic-test failure is retained, and the corrected test
flips the field. A separate broad Veil-tool discovery hit absent checkout-local
historical receipts; that failed attempt is preserved, and the relevant three
focused modules then passed all18 tests. No native rebuild, Rust execution or
full suite ran here. BUILD
belongs to **M03B**. Only read-only provenance checks and focused Python tests ran;
no graphical input or host focus/workspace changes occurred.

The proposal covers Veil in the pinned two-player schema42 printed-cost/static-color
model, with the retained twelve native cases and ordinary host/replay evidence.
Continuous color changes, color indicators/devoid and multiplayer remain outside
that engine model. Unexercised Liliana -8 and Matter Reshaper death behavior are
not companion whole-card claims; M03 B/C/D extensions retain their existing scope.
This ruling changes none of those genuine limits and makes no broader card/deck
or release claim. Parent acceptance remains pending. The illegal scripted trace
receives an explicit applicability/harness disposition; no valid rules behavior
is waived.
