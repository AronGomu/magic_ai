# M04 — Complete source-aware targeting and attachment restrictions

## What to build

Partial primitive: `game.rs::effect_target_legal` has effect-specific structural target checks; bounded modal/control/Equipment reviews explicitly leave general protection/hexproof/ward and attachment restrictions open. M01 is only color-based player restrictions.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

The [M04 report](../../docs/m04/REPORT.md) records the color and card-type protection batches, generic and fixed ward payments, the bounded Aura and Fortification attachment slice, headless validation and remaining qualification work.

## Acceptance criteria

- [ ] Reuse M01 for color-based restrictions; handle shroud, hexproof, protection, ward and source/controller distinctions for permanent/player/spell targets and Equip attachments.
- [ ] Validate at announcement and resolution, including optional up-to-one Drake target, Drake illegal-target exception, partial divided damage and costs/ward transactions.
- [ ] Cover attached Cutter after Drake exchange and protected creature, illegal/stale decisions and replay/native target-set comparisons; do not assume absent mirror producers waive whole-card scope.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [M01 — color-based targeting restrictions](m01-enforce-color-based-targeting-restrictions-through-decisions-and-resolution.md)

## Blocks

[CARD01](card01-qualify-abrade-for-the-featured-izzet-matchup.md), [CARD03](card03-qualify-boomerang-basics-for-the-featured-izzet-matchup.md), [CARD05](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md), [CARD06](card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md), [CARD13](card13-qualify-gilded-drake-for-the-featured-izzet-matchup.md), [CARD14](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md), [CARD16](card16-qualify-karakas-for-the-featured-izzet-matchup.md), [CARD17](card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md), [CARD18](card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup.md), [CARD24](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md), [CARD25](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md), [CARD27](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md), [CARD30](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md), [CARD32](card32-qualify-wasteland-for-the-featured-izzet-matchup.md).
