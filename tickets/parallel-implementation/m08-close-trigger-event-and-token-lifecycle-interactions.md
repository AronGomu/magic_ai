# M08 — Close trigger event and token lifecycle interactions

## What to build

Partial primitive: `game/triggers.rs`, `entries`, `classes` and `equipment` cover bounded triggers/tokens; reviews explicitly leave event observers, suppression/multiplication and simultaneous events open.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

Engine slice on `1ba707ce` adds noncreature entry and successful-draw watcher
sources through the existing trigger queues. The [watcher report and validation
receipt](../../docs/m08/BATTLEFIELD_WATCHERS.md) record project-original fixtures,
both observations, and replay comparisons against the base engine. Token
creation replacement, trigger multiplication, extra/skipped turns and upkeeps,
native acceptance, and whole-card qualification remain open.

The [entry multiplicity slice](../../docs/m08/ENTRY_MULTIPLICITY.md) continues
from `ad99915f` with additive modifiers for permanent-entry triggers. It
verifies simultaneous and journaled entry, suppression, APNAP ordering, and
separately targetable and counterable trigger identities with project-original
fixtures. The [token creation slice](../../docs/m08/TOKEN_CREATION.md) adds
bounded creation replacements through the shared journal, before simultaneous
entry and its trigger detection. Broader creation replacements and multiplicity
for other event families remain open.

The [turn scheduling slice](../../docs/m08/TURN_SCHEDULE.md) continues from
`35fd4014`. It covers bounded extra and skipped turns and upkeeps, including
when delayed next-turn upkeep triggers fire and their APNAP ordering.
Project-original actions and replay cover both seats. Advanced scheduling,
desktop acceptance, and whole-card qualification remain open.

The [CARD18/M08 scheduling comparison](../../docs/card18-m08/VALIDATION.md)
records extra and skipped turns and upkeeps on the pinned native engines and
the supported Rust timing branches. The comparison retains the native timing
differences and the scope of the test-local Rust scheduling definitions.

[Registered Time Walk and Meditate](../../docs/card18-m08/TURN_SPELLS.md)
exercises controller-relative extra and skipped turns, including four
separate draw events before a turn skip and ordering with a copied extra-turn spell.

## Acceptance criteria

- [ ] Preserve APNAP and controller ordering across Channeler/prowess/flurry/Class triggers, and independent targeted/optional trigger identities Consign can counter.
- [ ] Generalize Torpor Orb creature-entry suppression across source types and simultaneous entries; do not suppress Talent/Falls entry or cast triggers; stacked triggers persist after Orb change.
- [ ] Cover token creation replacement, attachment opportunity and cessation, Bauble delayed next-turn upkeep (extra/skipped turns) and draw/event observers; verify ordinary decisions/observations/native checkpoints.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD02](card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md), [CARD05](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md), [CARD06](card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md), [CARD08](card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup.md), [CARD09](card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md), [CARD13](card13-qualify-gilded-drake-for-the-featured-izzet-matchup.md), [CARD16](card16-qualify-karakas-for-the-featured-izzet-matchup.md), [CARD18](card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup.md), [CARD19](card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md), [CARD21](card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md), [CARD23](card23-qualify-price-of-progress-for-the-featured-izzet-matchup.md), [CARD26](card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md), [CARD27](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md), [CARD28](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md), [CARD29](card29-qualify-torpor-orb-for-the-featured-izzet-matchup.md), [CARD30](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md), [CARD32](card32-qualify-wasteland-for-the-featured-izzet-matchup.md).
