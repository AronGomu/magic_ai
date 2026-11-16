# C03 frozen selected-card dependency backlog

745 playable Oracle identities: 33 existing owners reused by exact ID and 712 new card tickets. 67 nonplayable object tickets, eight residual mechanic tickets, and 20 full-variant deck qualification tickets cover all 1,595 frozen variants. No implementation or qualification promotion.

## Readiness and priority

Next matchup remains [Q02 featured Izzet mirror](../../../tickets/parallel-implementation/q02-qualify-the-first-complete-deterministic-featured-matchup.md). Q01 preserves its 32-card audit, off-mirror obligations and native gaps. New card counts cannot override that review. Finish its M01–M09/P03 blockers first; prepare high-fan-out residual families in the order below, then qualify the representative graveyard/permanent/combo decks before A01/F02. Family tickets contain exact clause uses and reuse M owners; they are not promises that broad primitives already pass.

Definition-only object tickets avoid semantic self/meld cycles. All 96 original semantic edges, symbolic domains, inline token constructors and exclusions remain separately bound. Consuming card tickets wait for transitive object definitions; complete consumer acceptance still covers their interactions.

Existing CARD/Veil authored content and acceptance remain byte-for-byte outside additive identity/dependency blocks. Q01/M01–M09/P03 and runtime ownership are unchanged. Publication removes no blockers and marks no runtime work ready.

## Expansion boundary

The 1,111 unresolved observations remain outside the frozen release subset. The undersized published list remains excluded. Read the pinned dispositions for source-specific membership/platform/corrected-payload prerequisites; no provisional name is silently promoted into this backlog. Resolving evidence requires a new S02 freeze and regenerated closure before release membership changes.

## Mechanic fan-out (identity prerequisites, not implementation coverage)

- [definitions-and-characteristics](../../../tickets/parallel-implementation/selected/mechanic-definitions-and-characteristics.md): 812 identities.
- [zones-library-and-decisions](../../../tickets/parallel-implementation/selected/mechanic-zones-library-and-decisions.md): 585 identities.
- [triggers-activation-and-linkage](../../../tickets/parallel-implementation/selected/mechanic-triggers-activation-and-linkage.md): 534 identities.
- [costs-permissions-and-mana](../../../tickets/parallel-implementation/selected/mechanic-costs-permissions-and-mana.md): 525 identities.
- [combat-life-damage-and-counters](../../../tickets/parallel-implementation/selected/mechanic-combat-life-damage-and-counters.md): 424 identities.
- [continuous-replacement-and-prohibition](../../../tickets/parallel-implementation/selected/mechanic-continuous-replacement-and-prohibition.md): 367 identities.
- [turn-control-random-and-game-end](../../../tickets/parallel-implementation/selected/mechanic-turn-control-random-and-game-end.md): 180 identities.
- [generated-copy-faces-and-outside](../../../tickets/parallel-implementation/selected/mechanic-generated-copy-faces-and-outside.md): 132 identities.

## Deck qualification gates

- [Aluren](../../../tickets/parallel-implementation/selected/deck-01.md): 109 variants, 93 identities.
- [Azorius Tempo](../../../tickets/parallel-implementation/selected/deck-02.md): 27 variants, 61 identities.
- [Beanstalk Control (Non-Yorion)](../../../tickets/parallel-implementation/selected/deck-03.md): 91 variants, 142 identities.
- [Boros Energy](../../../tickets/parallel-implementation/selected/deck-04.md): 108 variants, 106 identities.
- [Death and Taxes (Yorion) - Black/White](../../../tickets/parallel-implementation/selected/deck-05.md): 69 variants, 79 identities.
- [Dimir Tempo](../../../tickets/parallel-implementation/selected/deck-06.md): 99 variants, 96 identities.
- [Doomsday](../../../tickets/parallel-implementation/selected/deck-07.md): 148 variants, 147 identities.
- [Eldrazi](../../../tickets/parallel-implementation/selected/deck-08.md): 63 variants, 68 identities.
- [Elves](../../../tickets/parallel-implementation/selected/deck-09.md): 64 variants, 86 identities.
- [Hogaak Tempo](../../../tickets/parallel-implementation/selected/deck-10.md): 139 variants, 78 identities.
- [Izzet Delver](../../../tickets/parallel-implementation/selected/deck-11.md): 130 variants, 87 identities.
- [Jeskai Control](../../../tickets/parallel-implementation/selected/deck-12.md): 37 variants, 104 identities.
- [Lands](../../../tickets/parallel-implementation/selected/deck-13.md): 127 variants, 113 identities.
- [Mardu Energy](../../../tickets/parallel-implementation/selected/deck-14.md): 30 variants, 71 identities.
- [Mystic Forge Combo](../../../tickets/parallel-implementation/selected/deck-15.md): 69 variants, 102 identities.
- [Rakdos Reanimator](../../../tickets/parallel-implementation/selected/deck-16.md): 42 variants, 67 identities.
- [Sewer-Cam Combo](../../../tickets/parallel-implementation/selected/deck-17.md): 77 variants, 130 identities.
- [Sneak and Show](../../../tickets/parallel-implementation/selected/deck-18.md): 96 variants, 112 identities.
- [The EPIC Storm](../../../tickets/parallel-implementation/selected/deck-19.md): 27 variants, 59 identities.
- [Tron](../../../tickets/parallel-implementation/selected/deck-20.md): 43 variants, 99 identities.

## Reproduce

```sh
python3 tools/generate_c03_backlog.py --output /absolute/fresh-c03-run
python3 tools/generate_c03_backlog.py --verify
PYTHONPATH=tools python3 -m unittest test_c03_backlog
```

The output is a repo-relative patch tree; review and copy its files into this checkout. Existing run directories are refused, including failed partial runs. Verification compares all generated bytes and additive sections. Native BUILD remains M01-owned. Parent independent review/integration is required.
