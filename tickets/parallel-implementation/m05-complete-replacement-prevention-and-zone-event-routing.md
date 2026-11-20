# M05 — Complete replacement prevention and zone event routing

## What to build

Partial primitive: `game/resolution.rs` explicitly leaves source-dependent damage prevention/replacement unsupported; damage, cantrip, fetch and bounce reviews leave further replacements open. Existing graveyard/mill machinery must be reused.

Status: proposed; missing or partial reusable behavior, not a claim that every branch is absent. Q01 is an audit, not a new runtime failure reproduction. Whole-card acceptance retains these gaps even where the featured mirror has no producer. No card catalogue or decision-contract ownership transfers here.

## Acceptance criteria

- [ ] Route Bolt/Heat/Pyrokinesis/Price damage through source-aware prevention/replacement; handle simultaneous damage, indestructible/regeneration on destruction and resulting SBAs.
- [ ] Extend reusable event paths for draws and library/hand/battlefield/exile changes; preserve optional failure-to-find, mandatory shuffle and tapped-entry replacement. Flow State puts cards into hand, not draws.
- [ ] Test affected-player ordering, replacement choices, costs vs effects, redirected/replaced events and loss timing with original-source/native evidence. Preserve existing discrepancies; avoid rewriting unrelated completed machinery.
- [ ] Publish fresh ticket-local source/build/rules/Oracle-pinned evidence; preserve failed attempts, historical seals and all prior discrepancies. Do not promote cards from primitive tests alone.

## Blocked by

- [Q01 — qualification audit](q01-audit-qualification-gaps-in-the-featured-izzet-matchup.md)
- [P03 — shared decision contracts](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Blocks

[CARD01](card01-qualify-abrade-for-the-featured-izzet-matchup.md), [CARD02](card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md), [CARD03](card03-qualify-boomerang-basics-for-the-featured-izzet-matchup.md), [CARD04](card04-qualify-brainstorm-for-the-featured-izzet-matchup.md), [CARD07](card07-qualify-daze-for-the-featured-izzet-matchup.md), [CARD09](card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md), [CARD10](card10-qualify-flow-state-for-the-featured-izzet-matchup.md), [CARD11](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md), [CARD12](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md), [CARD14](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md), [CARD17](card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md), [CARD18](card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup.md), [CARD19](card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md), [CARD21](card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md), [CARD22](card22-qualify-ponder-for-the-featured-izzet-matchup.md), [CARD23](card23-qualify-price-of-progress-for-the-featured-izzet-matchup.md), [CARD24](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md), [CARD25](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md), [CARD26](card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md), [CARD27](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md), [CARD28](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md), [CARD30](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md), [CARD32](card32-qualify-wasteland-for-the-featured-izzet-matchup.md).

## Bounded implementation handoff

A source-aware prevention batch from accepted main `fda13feb` is documented in
[the M05 report](../../docs/m05/REPORT.md), including an explicit remaining matrix.
It installs ordinary runtime prevention, real Gideon-zero/Leyline-bypass seams,
combat damage-result routing and schema-44 replay integration. General replacement
ordering, draw/zone replacements and regeneration remain open. No acceptance box,
whole-card/deck qualification, historical seal or original translation credit is
promoted by this bounded batch. Parent review remains required.

## Event mechanics continuation

The [continuation report](../../docs/m05/EVENT_MECHANICS.md) records the shared
affected-player journal, regeneration, draw replacement and additional zone
routing from accepted main `94402ba7`. Its synthetic fixtures and current-source
host checks give scoped engine evidence. The full acceptance boxes and dependent
qualification gates remain open.

## Finite damage shields and redirection continuation

The [finite-damage report](../../docs/m05/FINITE_DAMAGE.md) records finite shields,
allocation across simultaneous damage, redirection, and final damage results. It
includes the headless validation and remaining engine and qualification gaps.

## Battlefield entry and draw routing continuation

The [entry and zone report](../../docs/m05/ENTRY_ZONE.md) records control-first
entry replacement ordering, pre-entry tapped and devour handling, additional
zone interception, and chained draw routing. The shared journal covers
synthetic entry, fetch, and draw decisions. Full acceptance and qualification
remain open.

## Optional replacements and damage attribution continuation

The [optional replacement report](../../docs/m05/OPTIONAL_REPLACEMENTS.md)
records shared consent, including legal decline and competing draw effects,
plus battlefield damage-source attribution and source-specific unpreventability.
The headless runner and desktop worker exercise the shared response. Entry-copy
and DFC priority, general event coverage, native evidence, and card
qualification remain open.

## Transferred fetch search

The [native transfer report](../../docs/featured-fetch/search-transfer-native/REPORT.md)
records authored top-four search cases for the five featured fetches. It
compares the private chooser, original library and destination, decline,
and whole-library shuffle under the pinned engines. Broader transferred
search consumers and full M05 acceptance remain open.
