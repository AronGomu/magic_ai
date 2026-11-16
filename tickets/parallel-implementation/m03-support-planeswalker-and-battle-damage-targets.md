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
