# M07 — Complete mana payment and compound cost transactions

## What to build

Partial primitive: `game/casting.rs` has alternate/compound payment and `daze` covers resolution-time mana, but reviews retain general in-cast mana abilities, modifiers and cost events. P03 owns shared decision contracts, not this mechanic implementation.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

## Acceptance criteria

- [ ] Permit mana abilities at rule-allowed casting/activation/resolution payment windows; apply additional costs/increases/reductions once with alternatives (not alternative plus mana).
- [ ] Keep tap/life/sacrifice/exile/return transactions atomic; life restriction/last-life outcomes, owner/controller and same-card exclusion; retain Cost-vs-Effect event identity.
- [ ] Exercise normal and alternate Force/Daze/Pyrokinesis, replicate repetitions, equip/Class costs and intrinsic land colors; compare private funding choices/replay, not just final mana totals.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Staged payment implementation

The [M07 report](../../docs/m07/STAGED_MANA_PAYMENT.md) records the supported
casting, activation and resolution windows and the remaining branches. The
[validation receipt](../../docs/m07/receipt.json) binds the project-original
tests and focused regressions to the tested source and pinned inputs.

The [fixed generic spell cost continuation](../../docs/m07/GENERIC_COST_MODIFIERS.md)
extends the locked cost calculation and records the remaining modifier scope.

The [funding replacement continuation](../../docs/m07/FUNDING_REPLACEMENTS.md)
uses the shared journal for multiple sacrifice choices and mandatory damage
replacement during funding. It includes direct resolution payments and paid
cast offers before further instructions, with headless action, Session and
replay evidence.

The [targeted desktop continuation](../../docs/m07/TARGETED_DESKTOP_FUNDING.md)
uses the shared payment flow from ordinary targeted, modal, divided-damage
and replicate spell forms. It links the revision and actor checks and
app-local evidence for preserving each announcement through funding.

The [targeted bot continuation](../../docs/m07/TARGETED_BOT_FUNDING.md)
extends bounded Generalist funding to the same four cast forms. It binds
the actor-visible choices, exact transaction, fallback and replay to
project-original headless evidence.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD01](card01-qualify-abrade-for-the-featured-izzet-matchup.md), [CARD02](card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md), [CARD05](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md), [CARD07](card07-qualify-daze-for-the-featured-izzet-matchup.md), [CARD09](card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md), [CARD11](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md), [CARD12](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md), [CARD14](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md), [CARD15](card15-qualify-island-for-the-featured-izzet-matchup.md), [CARD19](card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md), [CARD20](card20-qualify-mountain-for-the-featured-izzet-matchup.md), [CARD21](card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md), [CARD24](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md), [CARD25](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md), [CARD26](card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md), [CARD28](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md), [CARD31](card31-qualify-volcanic-island-for-the-featured-izzet-matchup.md), [CARD32](card32-qualify-wasteland-for-the-featured-izzet-matchup.md).
