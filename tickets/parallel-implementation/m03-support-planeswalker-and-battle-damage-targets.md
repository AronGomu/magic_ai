# M03 — Support planeswalker and battle damage targets

## What to build

Proven missing branch: `game.rs::legal_target` admits players/creatures only; `effect_target_legal` routes `DamageToCreatureOrPlaneswalker` through creature stats. Enum/card-type declarations do not implement loyalty/defense damage.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

## Acceptance criteria

- [ ] Implement legal planeswalker targets for Heat and planeswalker/battle targets for Bolt, with loyalty/defense damage and SBAs, no redirection fiction.
- [ ] Reject player/battle targets for Heat; validate new zone identity, invalid target atomicity and lethal outcomes.
- [ ] Add pinned original and authored native comparisons with intermediate legal target sets, replay and both observations. Synthetic tests cannot alone qualify real cards.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD03](card03-qualify-boomerang-basics-for-the-featured-izzet-matchup.md), [CARD17](card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md), [CARD30](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md).

## Implementation handoff — 2026-11-17

Status: domain implemented on accepted M01/M02 base `449a527d`; submitted for
parent review, **not accepted/qualified**. See [M03 receipt](../../docs/M03.md) and
[source/check inventory](../../docs/m03-validation.json).

Real planeswalker and non-Siege battle definitions, entry counters, Bolt/Heat
legal targets, counter damage, zero-counter SBAs and VEIL's signed loyalty-cost
primitive are implemented. Authored core/card/replay fixtures are added; executable
checks remain pending U02's exclusive BUILD grant. No Cargo/rustc/Maven/Qt build or
graphical execution occurred. Rustfmt parsing, diff whitespace and three replay
source-manifest Python tests passed.

Acceptance boxes above intentionally remain open: pinned native originals have
not been translated/executed; Siege defeat/protector/back-face machinery remains
an exact scope dependency (see receipt). A non-Siege battle cannot substitute for
Invasion of Belenon/Kaladesh originals. VEIL owns real Liliana Vess activations
and search using M03's real loyalty state/cost seam; no fake companion or card
qualification is claimed. Historical evidence and discrepancies remain untouched.

## Parent-review continuation and blocking batches

The initial non-Siege increment did not meet full M03 acceptance. The continuation
adds actual Siege lifecycle code and executable/native comparisons; it does not
close host/combat/remaining-original obligations. `NonSiegeBattle` is now an
explicitly named untyped-battle variant, never a substitute for a real Siege.

Full M03 is blocked on all of the following, each with a reciprocal backlink:

- [M03A — spell-damage/state domain; parent acceptance pending](m03a-validate-spell-damage-target-state-domain.md)
- [M03B — shared Siege cast host decisions](m03b-route-siege-casts-through-shared-host-decisions.md)
- [M03C — permanent combat destinations/protector routing](m03c-support-battle-and-planeswalker-combat-destinations.md)
- [M03D — real successful-original companions and DFC characteristics](m03d-close-successful-siege-original-companions.md)

Acceptance checkboxes remain open. This split requires parent review and is not
an acceptance reduction. CARD03/CARD17/CARD30 remain blocked on full M03; no card
or deck status was promoted. Current evidence/readiness is in `docs/M03.md`.
