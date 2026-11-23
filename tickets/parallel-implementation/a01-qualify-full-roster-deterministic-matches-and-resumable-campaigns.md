# A01 — Qualify full-roster deterministic matches and resumable campaigns

## What to build

Demonstrate release-wide legal play using all selected registered main/sideboard cards and simple archetype plans.

Execution lane: Integration. Status: proposed; implementation and qualification must be checked against the active checkpoint.

## Acceptance criteria

- [ ] Attach every required selected card, mechanic, deck-plan and matchup ticket as a blocking dependency before starting final qualification.
- [ ] All selected cards and applicable upstream cases meet their reviewed acceptance matrix.
- [ ] Full-roster campaigns cover paired seats, complete matches, sideboarding, worker counts and resume with complete trace equivalence.
- [ ] No required rule discrepancy or unexplained disabled/failing case remains; all jobs and technical incidents are accounted for.

## Blocked by

- [S02 — Freeze the selected card pool and its legality dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md)
- [C03 — Publish the full selected-card dependency backlog](c03-publish-the-full-selected-card-dependency-backlog.md)
- [R01 — Resolve retained cross-engine rule disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [R02 — Verify controlled choices and intermediate states for a complete Izzet interaction](r02-verify-controlled-choices-and-intermediate-states-for-a-complete-izzet-interaction.md)
- [B02 — Recover featured-match campaigns with qualified deck admission](b02-recover-featured-match-campaigns-with-qualified-deck-admission.md)

## Validation receipts

At `5bdbe31a`, compiled deck definitions cover 240 of 745 selected
identities. All 361 definition-complete variants passed development
preflight in both seats with their entire registered main decks and
sideboards. The local receipt at
`artifacts/frozen-roster-preflight-ttfs3i/receipt.json` binds each
configuration to its result and records the runner digest.

One exact frozen Hogaak Tempo list and one exact frozen Izzet Delver list
then played at seed 1 in both seat orders. Hogaak Tempo won 2–1 in each
order. The standalone verifier accepted both saved replays, and each
recording contains the planned submissions by both seats before games
two and three. The local receipts are
`artifacts/frozen-cross-match-XZoPWW/receipt.json` and
`artifacts/frozen-cross-match-reversed-bpva4o/receipt.json`.

The same frozen matchup also completed both starting-player chooser
assignments in a two-worker development campaign. Each recording matched
its standalone reference byte for byte. A one-worker resume verified and
reused both completed jobs, preserving all recording and receipt hashes.
The local parity receipt and resume summary are under
`artifacts/frozen-cross-campaign-NkSQbi/`.

At `4c3dfaa8`, all 361 frozen configurations passed preflight again
with startup validation of bot sideboard rules. Both current-source
campaign jobs completed with zero technical failures. Each recording
matches its earlier counterpart after excluding the match source
fingerprint. The runner library suite passed 469 tests. Local evidence
is under `artifacts/frozen-campaign-sideboard-preflight-tuMa7R/`.

A fresh one-worker campaign using the same executable and inputs
produced byte-identical recordings for both chooser assignments and an
identical summary. Attempt records confirm one worker in the fresh run
and two in the comparison run. The local recording digests and summary
are under `artifacts/frozen-campaign-single-worker-cQYRMS/`.

Revision `5bdbe31a` passed two campaign regressions covering invalid
registered-pool rejection, standalone recording parity, worker counts,
and cancellation and resume with a test catalogue. The local log is
`artifacts/frozen-campaign-admission-xObYo7/test.log`. Production
admission, whole-card review, and full-roster campaign qualification
remain open.

Hurkyl's Recall supplies the final definition for one frozen Dimir Tempo
variant from base `15ee48e8`. The roster has 346 of 1,595 variants with
complete definitions. Staged Session play and strict replay passed in both
seats. Native comparisons, whole-card review, live desktop acceptance,
production admission, and campaign qualification remain open.
[Hurkyl's Recall validation](../../docs/coverage/c03/hurkyls-recall/REPORT.md)

Snapcaster Mage supplies the final sideboard definition for one frozen Dimir
Tempo variant from base `3c773af7`. The compiled catalogue covers 157 of 745
selected identities and brings the roster to 344 of 1,595 variants with
complete main-deck and sideboard definitions. A second Dimir Tempo variant
still needs the separately assigned Baleful Strix. The completed variant
passed development preflight in both deck slots. Whole-card review,
production admission, and campaign qualification remain open.
[Snapcaster Mage validation](../../docs/coverage/c03/snapcaster-mage/REPORT.md)

Once Upon a Time supplies the last definition for two frozen Hogaak Tempo
variants on base `631a1715`. Three more now need only Plague Engineer. The
compiled catalogue covers 152 of 745 selected identities and brings the roster
to 336 of 1,595 variants with complete definitions. Whole-card review,
production admission, and campaign qualification remain open.
[Once Upon a Time validation](../../docs/coverage/c03/once-upon-a-time/REPORT.md)

Consider supplies the final missing definition for one frozen Hogaak Tempo
variant from base `ef090b3d`, bringing the roster to 337 of 1,595 variants
with complete definitions. The variant passed headless development preflight
in both slots. Whole-card review, production admission, and campaign
qualification remain open.
[Consider validation](../../docs/coverage/c03/consider/REPORT.md)

Shredder's Technique supplies the last definition for one frozen Hogaak
Tempo variant on base `83116a8c`, bringing the roster to 341 of 1,595
variants with complete definitions. Two more Hogaak Tempo variants still
need the separately assigned End of the Hunt. Whole-card review,
production admission, and campaign qualification remain open.
[Shredder's Technique validation](../../docs/coverage/c03/shredders-technique/REPORT.md)

Duress supplies the last sideboard definition for one Hogaak Tempo
variant and one Dimir Tempo variant from base `eabe9115`. The compiled
catalogue covers 150 of 745 selected identities and brings the
definition-complete roster to 332 of 1,595 variants. Production admission
and campaign qualification remain open.
[Duress validation](../../docs/coverage/c03/duress/REPORT.md)

Flare of Malice supplies the last definition for two frozen Hogaak Tempo
variants from base `eabe9115`. The compiled catalogue covers 150 of 745
selected identities and brings the definition-complete roster to 332 of
1,595 variants. Whole-card review, production admission, and campaign
qualification remain open.
[Flare of Malice validation](../../docs/coverage/c03/flare-of-malice/REPORT.md)

Dread of Night supplies the last definition for two Hogaak Tempo variants
and one Dimir Tempo variant from base `4add8a76`. The compiled catalogue
covers 148 of 745 selected identities and brings the definition-complete
roster to 328 of 1,595 variants. Whole-card review, production admission,
and campaign qualification remain open.
[Dread of Night validation](../../docs/coverage/c03/dread-of-night/REPORT.md)

Silent Gravestone supplies the last definition for three frozen Hogaak Tempo
variants from base `b754cd49`. The compiled catalogue covers 146 of 745
selected identities and brings the definition-complete roster to 321 of 1,595
variants. Whole-card review, production admission, and campaign qualification
remain open.
[Silent Gravestone validation](../../docs/coverage/c03/silent-gravestone/REPORT.md)

Powder Keg supplies the last definition for four frozen Hogaak Tempo
variants from base `b754cd49`. The compiled catalogue covers 146 of 745
selected identities and brings the definition-complete roster to 322 of
1,595 variants. Whole-card qualification, production admission, and
campaign qualification remain open.
[Powder Keg validation](../../docs/coverage/c03/powder-keg/REPORT.md)

Drown in the Loch supplies the last definition for two frozen Hogaak Tempo
main decks from base `4add8a76`. The compiled catalogue covers 148 of 745
selected identities and brings the definition-complete roster to 327 of
1,595 variants. Whole-card review, production admission, and campaign
qualification remain open.
[Drown in the Loch validation](../../docs/coverage/c03/drown-in-the-loch/REPORT.md)

Reverent Silence supplies the last definition for eleven frozen Hogaak Tempo
variants from base `9ffe615f`. The compiled catalogue covers 145 of 745
selected identities and brings the definition-complete roster to 318 of 1,595
variants. Whole-card qualification, production admission, and campaign
qualification remain open.
[Reverent Silence validation](../../docs/coverage/c03/reverent-silence/REPORT.md)

Cabal Therapy supplies the last definition for 14 frozen Hogaak Tempo variants
on base `5420fe08`. The registry covers 142 of 745 selected identities, with
every main-deck and sideboard definition present for 291 of 1,595 variants.
Production admission and campaign qualification remain open.
[Cabal Therapy validation](../../docs/coverage/c03/cabal-therapy/REPORT.md)

The [CARD11 Adventure comparison](../../docs/coverage/q02/card11-adventure/REPORT.md)
adds evidence for one upstream interaction in both Session seat orders.
Roster and campaign acceptance remain open.

Unable to Scream closes one sideboard definition gap at the `0055c589`
base. The [card validation receipt](../../docs/coverage/c03/unable-to-scream/REPORT.md)
records the paired-seat Aura and layer evidence and the face-down prerequisite.

Red Elemental Blast supplies the last registry definition for one frozen
Izzet Delver variant with a sideboard copy.
[Red Elemental Blast validation receipt](../../docs/coverage/c03/red-elemental-blast/REPORT.md)

At the `d7a255fb` base, Murktide Regent raises registry coverage to 89 of
745 selected identities and brings 12 frozen Izzet Delver variants to
within two definitions. Twenty-three of 1,595 variants have complete main
and sideboard definitions. Deck admission and campaign qualification remain open.
[Murktide Regent validation receipt](../../docs/coverage/c03/murktide-regent/REPORT.md)

Tamiyo, Inquisitive Student // Tamiyo, Seasoned Scholar adds one selected
identity at the `d7a255fb` checkpoint. The definition audit rises to 89 of
745 selected identities across 23 of 1,595 definition-complete variants.
[Tamiyo validation receipt](../../docs/coverage/c03/tamiyo/REPORT.md)

At the `44f8a100` checkpoint, Rough // Tumble adds one controlled
definition across 63 frozen sideboards. The source audit rises from 90
to 91 of 745 selected identities, with 23 of 1,595 variants still
definition-complete. Both halves agree with pinned Forge and XMage in
paired-seat play. Whole-card qualification and campaign acceptance remain open.
[Rough // Tumble validation receipt](../../docs/coverage/c03/rough-tumble/REPORT.md)

At the `3f57a9f3` checkpoint, Preordain adds the 93rd of 745 selected
definitions and leaves 42 of 1,595 variants definition-complete. Seventeen
of the 54 main-deck variants using it now lack one definition.
[Preordain validation receipt](../../docs/coverage/c03/preordain/REPORT.md)

Blue Elemental Blast closes the final registry gap for one frozen Izzet
Delver variant with two sideboard copies. From `18383241`, registry coverage
rises from 93 to 94 of 745 selected identities and from 42 to 43 of 1,595
definition-complete variants. Whole-card review, production admission, and
campaign qualification remain open.
[Blue Elemental Blast validation receipt](../../docs/coverage/c03/blue-elemental-blast/REPORT.md)

Delver of Secrets // Insectile Aberration supplies the final registry
definition for 27 frozen variants. From `fc924b77`, the source audit
adds the 95th of 745 selected definitions and brings 70 of 1,595 variants
to complete main-deck and sideboard definitions. Whole-card review,
production deck admission, and campaign qualification remain open.
[Delver validation receipt](../../docs/coverage/c03/delver/REPORT.md)

Brazen Borrower // Petty Theft supplies the final registry definition for
11 frozen variants at `c31a67e6`. The definition audit rises to 96 of 745
selected identities and 81 of 1,595 variants with complete main-deck and
sideboard definitions. Production admission and campaign qualification
remain open.
[Brazen Borrower validation receipt](../../docs/coverage/c03/brazen-borrower/REPORT.md)

Null Rod supplies the final registry definition for nine frozen variants at
`159fcc54`. Each has one sideboard copy. The source audit finds 97 of 745
selected identities and 90 of 1,595 variants with every main-deck and sideboard
definition present. Independent card review, production deck admission, and
campaign qualification remain open.
[Null Rod validation receipt](../../docs/coverage/c03/null-rod/REPORT.md)

Chain Lightning supplies the final registry definition for seven frozen variants
at `86b5fa4d`. The controlled registry now covers 98 of 745 selected identities
and 97 of 1,595 variants have all main-deck and sideboard definitions.
[Chain Lightning validation receipt](../../docs/coverage/c03/chain-lightning/REPORT.md)

Pithing Needle supplies the final registry definition for five frozen variants
at `ca0db981`. Each has one sideboard copy. The audit finds 99 of 745 selected
identities and 102 of 1,595 variants with complete main and sideboard definitions.
Production deck admission and campaign qualification remain open.
[Pithing Needle validation receipt](../../docs/coverage/c03/pithing-needle/REPORT.md)

Sink into Stupor // Soporific Springs supplies the final registry definition
for six frozen variants at `15ebcc04`. Each has a single main-deck copy.
The audit finds 100 of 745 selected identities and 108 of 1,595 variants
with complete main and sideboard definitions. The paired Blood Moon windows
retain a pinned XMage rules discrepancy for R01. Production admission and
campaign qualification remain open.
[Sink into Stupor validation receipt](../../docs/coverage/c03/sink-into-stupor/REPORT.md)

Counterbalance supplies the final registry definition for two frozen Izzet
Delver variants at `77eda227`. The audit finds 101 of 745 selected identities
and 110 of 1,595 variants with complete main and sideboard definitions.
The paired validation retains Forge and XMage rules differences for R01.
Production admission and campaign qualification remain open.
[Counterbalance validation receipt](../../docs/coverage/c03/counterbalance/REPORT.md)

Damping Sphere supplies the final registry definition for two frozen Izzet
Delver variants at `189766bb`. Each has one sideboard copy. The controlled
registry now covers 102 of 745 identities and 112 of 1,595 frozen variants
have all main and sideboard definitions. Production admission and campaign
qualification remain open.
[Damping Sphere validation receipt](../../docs/coverage/c03/damping-sphere/REPORT.md)

Spell Pierce supplies the final registry definition for one frozen Izzet
Delver variant with one sideboard copy. From `871d34d1`, the registry rises
to 104 of 745 selected identities and 115 of 1,595 variants with complete
main and sideboard definitions. Production admission and campaign
qualification remain open.
[Spell Pierce validation receipt](../../docs/coverage/c03/spell-pierce/REPORT.md)

Into the Flood Maw supplies the final registry definition for one frozen
Izzet Delver variant with a sideboard copy. From `50309586`, the registry
covers 105 of 745 selected identities and 116 of 1,595 variants have every
main-deck and sideboard definition. Deck admission and campaign qualification
remain open.
[Into the Flood Maw validation receipt](../../docs/coverage/c03/into-the-flood-maw/REPORT.md)

Mystic Sanctuary supplies the final registry definition for one frozen
Izzet Delver variant with a main-deck copy. From `1de1d411`, the registry
covers 106 of 745 selected identities and 117 of 1,595 frozen variants have
complete main-deck and sideboard definitions. Deck admission and campaign
qualification remain open.
[Mystic Sanctuary validation receipt](../../docs/coverage/c03/mystic-sanctuary/REPORT.md)

Brotherhood's End supplies the final registry definition for one frozen
Izzet Delver variant with a sideboard copy. From `4f667d9b`, the registry
covers 107 of 745 selected identities and 118 of 1,595 frozen variants
have complete main-deck and sideboard definitions. Deck admission and
campaign qualification remain open.
[Brotherhood's End validation receipt](../../docs/coverage/c03/brotherhoods-end/REPORT.md)

Hexing Squelcher supplies the final registry definition for one frozen
Izzet Delver variant with a main-deck copy. From `b8089c8f`, the registry
covers 108 of 745 selected identities and 119 of 1,595 frozen variants have
complete main-deck and sideboard definitions. Deck admission and campaign
qualification remain open.
[Hexing Squelcher validation receipt](../../docs/coverage/c03/hexing-squelcher/REPORT.md)

Ghost Vacuum supplies the final registry definition for one frozen Izzet
Delver variant with a sideboard copy. The registry covers 109 of 745 selected
identities, and 120 of 1,595 frozen variants have complete main-deck and
sideboard definitions. Deck admission and campaign qualification remain open.
[Ghost Vacuum validation receipt](../../docs/coverage/c03/ghost-vacuum/REPORT.md)

Mockingbird supplies the final registry definition for one frozen Izzet
Delver variant with one main-deck copy and two sideboard copies. From
`6b161bff`, the registry covers 110 of 745 selected identities, and 121 of
1,595 variants have complete main-deck and sideboard definitions.
[Mockingbird validation receipt](../../docs/coverage/c03/mockingbird/REPORT.md)

Cursed Totem raises registry coverage from 117 to 118 of 745 selected
identities at the `cd185eb2` checkpoint. It appears in 24 frozen sideboards.
The roster has 127 of 1,595 variants with every definition present, and
one of the affected variants is now one definition away.
[Cursed Totem validation receipt](../../docs/coverage/c03/cursed-totem/REPORT.md)

Moonshadow adds the 121st of 745 selected definitions at `7616e125`. Its
807 copies are in 202 frozen main decks. The roster remains at 129 of 1,595
definition-complete variants. The closest three affected variants each lack
three definitions. Production admission and campaign qualification remain open.
[Moonshadow validation receipt](../../docs/coverage/c03/moonshadow/REPORT.md)

At `ce7ebc5c`, Barrowgoyf raises compiled coverage from 123 to 124 of
745 selected identities. One Dimir Tempo variant needs both Barrowgoyf
and Shoot the Sheriff. With both definitions it would become the 130th
of 1,595 definition-complete variants. Production admission and campaign
qualification remain open.
[Barrowgoyf validation receipt](../../docs/coverage/c03/barrowgoyf/REPORT.md)

At `c93762ec`, Nethergoyf raises compiled coverage from 124 to 125 of
745 selected identities. One frozen Dimir Tempo variant needs four
Nethergoyf and two Kaito, Bane of Nightmares in its main deck. With
both definitions it would become the 130th of 1,595 definition-complete
variants at that checkpoint. Production admission and campaign
qualification remain open.
[Nethergoyf validation receipt](../../docs/coverage/c03/nethergoyf/REPORT.md)

End of the Hunt adds the 155th of 745 frozen definitions from base
`83116a8c`. Two Hogaak Tempo variants now need only Shredder's Technique,
with 340 of 1,595 variants currently definition-complete. Production
admission and campaign qualification remain open.
[End of the Hunt validation](../../docs/coverage/c03/end-of-the-hunt/REPORT.md)

## Registry coverage checkpoint

A source audit at `c85608c2` found definitions for 75 of the 745 frozen
playable identities. Six of 1,595 variants had all of their main-deck and
sideboard identities present. Nine variants were missing one identity.
Tormod's Crypt, Grafdigger's Cage and Meltdown each account for two of those
nine. Urza's Bauble, Fire Magic and Snow-Covered Mountain account for one each.

The audit matches Oracle IDs against the source registry and measures
definition presence. Production admission and replay qualification require
the acceptance criteria above. The [per-variant gap audit](../../artifacts/a01-registry-gap-0vPRbn/gaps.json)
retains the source revision and missing identities.

The Boseiju implementation has its own evidence and outstanding gates.
[Boseiju validation receipt](../../docs/coverage/c03/boseiju/REPORT.md)

The controlled registry includes Tormod's Crypt with both-seat Session replay
and pinned Forge and XMage comparisons. Whole-card and campaign gates remain
open. [Tormod's Crypt validation receipt](../../docs/coverage/c03/tormods-crypt/REPORT.md)

The controlled registry includes Meltdown with staged X selection, both-seat
Session replay, and matching pinned Forge and XMage checkpoints. Independent
qualification remains open. [Meltdown validation receipt](../../docs/coverage/c03/meltdown/REPORT.md)

The controlled registry includes Grafdigger's Cage with shared casting and
battlefield entry restrictions. Its prepared Session and pinned native
results are recorded in the [Cage validation receipt](../../docs/coverage/c03/grafdiggers-cage/REPORT.md).

Urza's Bauble now has a controlled definition with private random hand
looks and next-turn upkeep draws. The paired-seat replay and native
information differences are recorded in the [Urza's Bauble validation receipt](../../docs/coverage/c03/urzas-bauble/REPORT.md).

The controlled registry includes Fire Magic with staged tier selection,
simultaneous creature damage, paired-seat replay, and pinned Forge and
XMage comparisons. [Fire Magic validation receipt](../../docs/coverage/c03/fire-magic/REPORT.md)

At `75f3501e`, the same Oracle-ID source audit found definitions for 81 of
745 selected identities. Of the 1,595 registered variants, 15 had every main
and sideboard identity present. Six were one definition away. Submerge
accounts for two, and Pyroclasm, Snow-Covered Island, Snow-Covered Mountain,
and Unable to Scream account for one each. A further variant lacks both
Pyroclasm and Volatile Stormdrake. The [per-variant audit for that revision](../../artifacts/a01-registry-current-iP65lO/gaps.json)
records each missing identity. This is a definition-presence check. Production
admission and campaign qualification remain open.

The controlled registry includes Snow-Covered Mountain with Basic and Snow
supertypes, intrinsic red mana, and paired-seat play and fetch replay. The
source audit now finds 82 of 745 selected identities and 16 of 1,595
variants with complete registry definitions. Five variants lack one definition.
Whole-card and deck admission gates remain open.
[Snow-Covered Mountain validation receipt](../../docs/coverage/c03/snow-covered-mountain/REPORT.md)

The Snow-Covered Island checkpoint adds intrinsic blue mana, Island fetch
eligibility, and Daze's alternative cost in both seat orders. The source
audit finds 83 of 745 selected definitions and 17 of 1,595 variants with
all registry definitions at this checkpoint. Snow-source mana provenance,
deck admission, and campaign qualification remain open.
[Snow-Covered Island validation receipt](../../docs/coverage/c03/snow-covered-island/REPORT.md)

The controlled registry includes Pyroclasm with ordinary staged payment,
spell copying, and simultaneous creature damage in both seat orders.
The source audit now finds definitions for 84 of 745 selected identities
and complete main and sideboard definitions for 18 of 1,595 variants.
One Izzet Delver variant gained its last definition. The other variant
that lacked Pyroclasm and Volatile Stormdrake now lacks only Volatile
Stormdrake. Five variants lack one definition. Independent whole-card
review, deck admission, and campaign qualification remain open.
[Pyroclasm validation receipt](../../docs/coverage/c03/pyroclasm/REPORT.md)

Submerge closes the sole registry gap for two variants. This checkpoint has
definitions for 85 selected identities and complete registry definitions
for 20 of 1,595 variants. 3 variants are one definition away. Whole-card
qualification and production admission remain open.
[Submerge validation receipt](../../docs/coverage/c03/submerge/REPORT.md)

At `0055c589`, all 20 variants with complete registry definitions pass
frozen scope checks. None is admitted for play. Their combined main decks and
sideboards use 43 Oracle identities, and the coverage audit certifies none
of those identities for whole-card or deck play. The
[admission checkpoint](../../docs/coverage/c03/definition-complete-admission.json)
lists each variant, its card identities, and its frozen rejection reasons.

Volatile Stormdrake closes the sole registry gap for one Izzet Delver
variant with a single sideboard copy. At the Submerge checkpoint plus
Stormdrake, 86 of 745 selected identities have definitions and 21 of
1,595 variants have complete registry definitions. Two variants are one
definition away. Whole-card qualification, deck admission, and campaign
validation remain open.
[Volatile Stormdrake validation receipt](../../docs/coverage/c03/volatile-stormdrake/REPORT.md)

With Volatile Stormdrake and Unable to Scream integrated, the source audit
finds definitions for 87 of 745 selected identities and complete main-deck
and sideboard definitions for 22 of 1,595 frozen variants. This checkpoint
leaves card qualification and production admission open.

After integrating Red Elemental Blast, the source audit finds definitions
for 88 of 745 selected identities and complete main-deck and sideboard
definitions for 23 of 1,595 frozen variants.

With Murktide Regent and both Tamiyo faces integrated, 90 of 745
selected identities have registry definitions. 23 of 1,595 frozen variants
have complete main-deck and sideboard definitions.

Prismari Charm closes the final registry gap in six frozen variants.
The merged registry covers 91 of 745 selected identities and all
main-deck and sideboard definitions in 29 of 1,595 variants. Production
admission and qualification remain open.
[Prismari Charm validation receipt](../../docs/coverage/c03/prismari-charm/REPORT.md)

After integrating Rough // Tumble and Prismari Charm, the source audit
finds 92 of 745 selected identities defined and 42 of 1,595 frozen
variants with every main-deck and sideboard identity defined.

With Damping Sphere and Flusterstorm integrated, 103 of 745
selected card identities and all cards in 114 of 1,595 frozen variants
have definitions. Production admission and qualification remain open.
[Damping Sphere validation](../../docs/coverage/c03/damping-sphere/REPORT.md)

On local base `dcc083ca`, Dark Matter Manipulator supplies the last registry
definition for one Dimir Tempo variant. The compiled registry covers 139 of
745 selected identities and all cards in 206 of 1,595 frozen variants.
Seventy-one Hogaak Tempo variants still need both Dryad Arbor and Hogaak,
Arisen Necropolis. Card qualification, production admission, and campaign
validation remain open.
[Dark Matter Manipulator validation](../../docs/coverage/c03/dark-matter-manipulator/REPORT.md)

On base `631a1715`, Plague Engineer raises compiled coverage to 152 of 745
selected identities. The total with complete definitions is 334 of 1,595
variants. Three Hogaak Tempo variants now need only Once Upon a Time.
Production admission and campaign qualification remain open.
[Plague Engineer validation](../../docs/coverage/c03/plague-engineer/REPORT.md)

Baleful Strix adds the 157th of 745 selected definitions from base
`3c773af7`. The frozen Dimir Tempo list with one main-deck copy still
needs Snapcaster Mage. The list with two still needs Hurkyl's Recall. Both
gaps were confirmed in each development deck slot. The count remains
343 of 1,595 variants with complete definitions. Whole-card review,
production admission, and campaign qualification remain open.
[Baleful Strix validation](../../docs/coverage/c03/baleful-strix/REPORT.md)

<!-- C03 generated dependencies: begin -->
## C03 discovered release prerequisites

All 745 card owners, 67 nonplayable object definitions, eight residual mechanic gates and 20 full-variant deck/plan qualifications block release execution. These are pending prerequisites, never certification.

## Blocked by

- [b02-recover-featured-match-campaigns-with-qualified-deck-admission](b02-recover-featured-match-campaigns-with-qualified-deck-admission.md)
- [c03-publish-the-full-selected-card-dependency-backlog](c03-publish-the-full-selected-card-dependency-backlog.md)
- [card01-qualify-abrade-for-the-featured-izzet-matchup](card01-qualify-abrade-for-the-featured-izzet-matchup.md)
- [card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup](card02-qualify-bloodstained-mire-for-the-featured-izzet-matchup.md)
- [card03-qualify-boomerang-basics-for-the-featured-izzet-matchup](card03-qualify-boomerang-basics-for-the-featured-izzet-matchup.md)
- [card04-qualify-brainstorm-for-the-featured-izzet-matchup](card04-qualify-brainstorm-for-the-featured-izzet-matchup.md)
- [card05-qualify-consign-to-memory-for-the-featured-izzet-matchup](card05-qualify-consign-to-memory-for-the-featured-izzet-matchup.md)
- [card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup](card06-qualify-cori-steel-cutter-for-the-featured-izzet-matchup.md)
- [card07-qualify-daze-for-the-featured-izzet-matchup](card07-qualify-daze-for-the-featured-izzet-matchup.md)
- [card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup](card08-qualify-dragon-s-rage-channeler-for-the-featured-izzet-matchup.md)
- [card09-qualify-flooded-strand-for-the-featured-izzet-matchup](card09-qualify-flooded-strand-for-the-featured-izzet-matchup.md)
- [card10-qualify-flow-state-for-the-featured-izzet-matchup](card10-qualify-flow-state-for-the-featured-izzet-matchup.md)
- [card11-qualify-force-of-negation-for-the-featured-izzet-matchup](card11-qualify-force-of-negation-for-the-featured-izzet-matchup.md)
- [card12-qualify-force-of-will-for-the-featured-izzet-matchup](card12-qualify-force-of-will-for-the-featured-izzet-matchup.md)
- [card13-qualify-gilded-drake-for-the-featured-izzet-matchup](card13-qualify-gilded-drake-for-the-featured-izzet-matchup.md)
- [card14-qualify-hydroblast-for-the-featured-izzet-matchup](card14-qualify-hydroblast-for-the-featured-izzet-matchup.md)
- [card15-qualify-island-for-the-featured-izzet-matchup](card15-qualify-island-for-the-featured-izzet-matchup.md)
- [card16-qualify-karakas-for-the-featured-izzet-matchup](card16-qualify-karakas-for-the-featured-izzet-matchup.md)
- [card17-qualify-lightning-bolt-for-the-featured-izzet-matchup](card17-qualify-lightning-bolt-for-the-featured-izzet-matchup.md)
- [card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup](card18-qualify-mishra-s-bauble-for-the-featured-izzet-matchup.md)
- [card19-qualify-misty-rainforest-for-the-featured-izzet-matchup](card19-qualify-misty-rainforest-for-the-featured-izzet-matchup.md)
- [card20-qualify-mountain-for-the-featured-izzet-matchup](card20-qualify-mountain-for-the-featured-izzet-matchup.md)
- [card21-qualify-polluted-delta-for-the-featured-izzet-matchup](card21-qualify-polluted-delta-for-the-featured-izzet-matchup.md)
- [card22-qualify-ponder-for-the-featured-izzet-matchup](card22-qualify-ponder-for-the-featured-izzet-matchup.md)
- [card23-qualify-price-of-progress-for-the-featured-izzet-matchup](card23-qualify-price-of-progress-for-the-featured-izzet-matchup.md)
- [card24-qualify-pyroblast-for-the-featured-izzet-matchup](card24-qualify-pyroblast-for-the-featured-izzet-matchup.md)
- [card25-qualify-pyrokinesis-for-the-featured-izzet-matchup](card25-qualify-pyrokinesis-for-the-featured-izzet-matchup.md)
- [card26-qualify-scalding-tarn-for-the-featured-izzet-matchup](card26-qualify-scalding-tarn-for-the-featured-izzet-matchup.md)
- [card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup](card27-qualify-stormchaser-s-talent-for-the-featured-izzet-matchup.md)
- [card28-qualify-thundering-falls-for-the-featured-izzet-matchup](card28-qualify-thundering-falls-for-the-featured-izzet-matchup.md)
- [card29-qualify-torpor-orb-for-the-featured-izzet-matchup](card29-qualify-torpor-orb-for-the-featured-izzet-matchup.md)
- [card30-qualify-unholy-heat-for-the-featured-izzet-matchup](card30-qualify-unholy-heat-for-the-featured-izzet-matchup.md)
- [card31-qualify-volcanic-island-for-the-featured-izzet-matchup](card31-qualify-volcanic-island-for-the-featured-izzet-matchup.md)
- [card32-qualify-wasteland-for-the-featured-izzet-matchup](card32-qualify-wasteland-for-the-featured-izzet-matchup.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](r01-resolve-retained-cross-engine-rule-disagreements.md)
- [r02-verify-controlled-choices-and-intermediate-states-for-a-complete-izzet-interaction](r02-verify-controlled-choices-and-intermediate-states-for-a-complete-izzet-interaction.md)
- [s02-freeze-the-selected-card-pool-and-its-legality-dependencies](s02-freeze-the-selected-card-pool-and-its-legality-dependencies.md)
- [card-0089acfe-da66-4dd7-b1e5-4d7407f58257](selected/card-0089acfe-da66-4dd7-b1e5-4d7407f58257.md)
- [card-01160cb5-6d83-4317-9522-74083b3a83bb](selected/card-01160cb5-6d83-4317-9522-74083b3a83bb.md)
- [card-011da9c5-aa8a-4fa0-b1f2-62b9f3760476](selected/card-011da9c5-aa8a-4fa0-b1f2-62b9f3760476.md)
- [card-0127c13f-7b0f-44c3-8b35-97f306c5f239](selected/card-0127c13f-7b0f-44c3-8b35-97f306c5f239.md)
- [card-017aa9b3-a8ea-4588-9c50-e914a7d8e4ee](selected/card-017aa9b3-a8ea-4588-9c50-e914a7d8e4ee.md)
- [card-018107d1-ebf7-4657-bc91-c8374af55cc5](selected/card-018107d1-ebf7-4657-bc91-c8374af55cc5.md)
- [card-02070488-9203-4304-9392-a111d20218c5](selected/card-02070488-9203-4304-9392-a111d20218c5.md)
- [card-022b42a6-ee0f-4080-b973-c1b68938c3be](selected/card-022b42a6-ee0f-4080-b973-c1b68938c3be.md)
- [card-0230de18-8d15-4cfa-9d42-7ccddd9f9570](selected/card-0230de18-8d15-4cfa-9d42-7ccddd9f9570.md)
- [card-02418479-9455-417f-a6a1-004356faff37](selected/card-02418479-9455-417f-a6a1-004356faff37.md)
- [card-026f4a4b-eedd-44e1-9d37-ca4fb8d6db98](selected/card-026f4a4b-eedd-44e1-9d37-ca4fb8d6db98.md)
- [card-030b5408-f216-43e4-8593-f78d22821876](selected/card-030b5408-f216-43e4-8593-f78d22821876.md)
- [card-032b8a0d-491a-4a12-ab9f-689010054d5b](selected/card-032b8a0d-491a-4a12-ab9f-689010054d5b.md)
- [card-032ec6e2-6cc3-4a97-9cc7-3233f5e11904](selected/card-032ec6e2-6cc3-4a97-9cc7-3233f5e11904.md)
- [card-0355249a-8e4e-41db-9cea-1b901faffbe6](selected/card-0355249a-8e4e-41db-9cea-1b901faffbe6.md)
- [card-03bf7a90-78c1-4e83-8553-e22d85e49876](selected/card-03bf7a90-78c1-4e83-8553-e22d85e49876.md)
- [card-040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9](selected/card-040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9.md)
- [card-04b7362d-0490-4cb0-b5d7-2a7732f659ce](selected/card-04b7362d-0490-4cb0-b5d7-2a7732f659ce.md)
- [card-04e5e84f-8fd4-43ab-8f9d-5b24646f7ae5](selected/card-04e5e84f-8fd4-43ab-8f9d-5b24646f7ae5.md)
- [card-050f5733-7c0b-4991-9a6c-7ea12ccf0ca9](selected/card-050f5733-7c0b-4991-9a6c-7ea12ccf0ca9.md)
- [card-0540eaca-0e03-4831-955a-192ae2b87d35](selected/card-0540eaca-0e03-4831-955a-192ae2b87d35.md)
- [card-057fa60b-10b0-4612-be0d-157076c82241](selected/card-057fa60b-10b0-4612-be0d-157076c82241.md)
- [card-05878e49-93ad-4144-9c50-a0bb86126c2e](selected/card-05878e49-93ad-4144-9c50-a0bb86126c2e.md)
- [card-05c2dec2-d2f7-4036-b91f-4fccba10a8bb](selected/card-05c2dec2-d2f7-4036-b91f-4fccba10a8bb.md)
- [card-05d24b0c-904a-46b6-b42a-96a4d91a0dd4](selected/card-05d24b0c-904a-46b6-b42a-96a4d91a0dd4.md)
- [card-060209fa-4b7d-4e08-bf8b-8759bba5641b](selected/card-060209fa-4b7d-4e08-bf8b-8759bba5641b.md)
- [card-072db429-3838-42ba-89b6-e26cbce22af9](selected/card-072db429-3838-42ba-89b6-e26cbce22af9.md)
- [card-087f9ad7-e74f-40e2-8102-1ed2925d0418](selected/card-087f9ad7-e74f-40e2-8102-1ed2925d0418.md)
- [card-088dfd02-c0e0-41d1-9923-efe023fb2ad1](selected/card-088dfd02-c0e0-41d1-9923-efe023fb2ad1.md)
- [card-08aaafc7-5fc0-4c28-a361-2a22536ec080](selected/card-08aaafc7-5fc0-4c28-a361-2a22536ec080.md)
- [card-08cb8a30-9cb4-4517-bee5-8848aa60d1a2](selected/card-08cb8a30-9cb4-4517-bee5-8848aa60d1a2.md)
- [card-08d64b16-9221-4532-890c-d5cdbf181e28](selected/card-08d64b16-9221-4532-890c-d5cdbf181e28.md)
- [card-08d80efc-9542-4ba2-824c-c8615d8d07f2](selected/card-08d80efc-9542-4ba2-824c-c8615d8d07f2.md)
- [card-09496421-74e4-466a-9546-56f2a0c8eef4](selected/card-09496421-74e4-466a-9546-56f2a0c8eef4.md)
- [card-09aeea91-b1dc-443f-a509-4758f052c0a7](selected/card-09aeea91-b1dc-443f-a509-4758f052c0a7.md)
- [card-09c96077-3804-4f12-a613-5bebc5e0413f](selected/card-09c96077-3804-4f12-a613-5bebc5e0413f.md)
- [card-09ef446c-a13d-49d9-a94c-cd5f5a2d440b](selected/card-09ef446c-a13d-49d9-a94c-cd5f5a2d440b.md)
- [card-0a7d0d1f-a5ac-4db9-860c-9fcbe3fd9e71](selected/card-0a7d0d1f-a5ac-4db9-860c-9fcbe3fd9e71.md)
- [card-0b7f9c71-6f3c-4056-9bed-04b9f2296f3b](selected/card-0b7f9c71-6f3c-4056-9bed-04b9f2296f3b.md)
- [card-0c2841bb-038c-4fbf-8360-bc0a1522b58d](selected/card-0c2841bb-038c-4fbf-8360-bc0a1522b58d.md)
- [card-0c2abd2a-ca98-45d2-8dd1-984d2c0c266a](selected/card-0c2abd2a-ca98-45d2-8dd1-984d2c0c266a.md)
- [card-0c4bc9ea-a5fd-4f44-96a1-5448eee228c4](selected/card-0c4bc9ea-a5fd-4f44-96a1-5448eee228c4.md)
- [card-0c4e2c90-c17b-42cc-b4d7-cf75970fbe90](selected/card-0c4e2c90-c17b-42cc-b4d7-cf75970fbe90.md)
- [card-0c6c5336-9233-4ab1-9d55-79f20be7ea57](selected/card-0c6c5336-9233-4ab1-9d55-79f20be7ea57.md)
- [card-0c7f18d5-36cb-4bc6-a358-443b97666215](selected/card-0c7f18d5-36cb-4bc6-a358-443b97666215.md)
- [card-0c828f10-4775-492f-9224-1e2814ad2cad](selected/card-0c828f10-4775-492f-9224-1e2814ad2cad.md)
- [card-0ca233f4-1b7f-4807-ab6e-2b1f5439b3db](selected/card-0ca233f4-1b7f-4807-ab6e-2b1f5439b3db.md)
- [card-0d2fa39a-9cac-4a1f-bb1e-b6162e6d5169](selected/card-0d2fa39a-9cac-4a1f-bb1e-b6162e6d5169.md)
- [card-0d49187a-1c37-4c3a-afc2-fac2bbc6b29a](selected/card-0d49187a-1c37-4c3a-afc2-fac2bbc6b29a.md)
- [card-0d60c095-4c6c-4618-8ef3-508f3d454efa](selected/card-0d60c095-4c6c-4618-8ef3-508f3d454efa.md)
- [card-0d96b60b-a060-48ee-bb83-93f1c4a10669](selected/card-0d96b60b-a060-48ee-bb83-93f1c4a10669.md)
- [card-0eaea4fd-a377-4541-9bdd-14921034a975](selected/card-0eaea4fd-a377-4541-9bdd-14921034a975.md)
- [card-0eb11b2d-a397-48da-a0f3-9f0f83f42282](selected/card-0eb11b2d-a397-48da-a0f3-9f0f83f42282.md)
- [card-0efb0d7e-dea0-4817-a243-15066e9ef333](selected/card-0efb0d7e-dea0-4817-a243-15066e9ef333.md)
- [card-0f264e5b-264e-4e97-9a8d-8ae1d6a286ce](selected/card-0f264e5b-264e-4e97-9a8d-8ae1d6a286ce.md)
- [card-0f2d038e-6dab-4352-9ba7-ed9e063bb304](selected/card-0f2d038e-6dab-4352-9ba7-ed9e063bb304.md)
- [card-0fcd476f-4db8-4293-9388-1678a0043c9e](selected/card-0fcd476f-4db8-4293-9388-1678a0043c9e.md)
- [card-0fe16212-66c3-4e45-a641-7391e9b2e304](selected/card-0fe16212-66c3-4e45-a641-7391e9b2e304.md)
- [card-0ffce5e0-6b1d-4d1a-9318-1a1a219df532](selected/card-0ffce5e0-6b1d-4d1a-9318-1a1a219df532.md)
- [card-106e9c0d-67a2-4db7-97d9-03e1ea1b40b5](selected/card-106e9c0d-67a2-4db7-97d9-03e1ea1b40b5.md)
- [card-109cdefd-e8cc-4ac7-b6ba-2cfdef8d780f](selected/card-109cdefd-e8cc-4ac7-b6ba-2cfdef8d780f.md)
- [card-10d13ff6-c4d0-4753-8939-a8a90f0e92bb](selected/card-10d13ff6-c4d0-4753-8939-a8a90f0e92bb.md)
- [card-112322ad-8f66-4cd4-98a1-f425d61a69ce](selected/card-112322ad-8f66-4cd4-98a1-f425d61a69ce.md)
- [card-1149e5ac-554a-41b1-84ae-bac42579c1aa](selected/card-1149e5ac-554a-41b1-84ae-bac42579c1aa.md)
- [card-12c63a45-7eb2-4262-b571-3358182f5610](selected/card-12c63a45-7eb2-4262-b571-3358182f5610.md)
- [card-134dfb35-0c32-4143-aa63-7701f406b59e](selected/card-134dfb35-0c32-4143-aa63-7701f406b59e.md)
- [card-13a884b5-8970-4d71-9082-a8b6c8db9a01](selected/card-13a884b5-8970-4d71-9082-a8b6c8db9a01.md)
- [card-13ff3222-91cb-4796-a34e-899ed817694c](selected/card-13ff3222-91cb-4796-a34e-899ed817694c.md)
- [card-14693689-d087-43b6-9c3f-63ab0648fc20](selected/card-14693689-d087-43b6-9c3f-63ab0648fc20.md)
- [card-1573f7f9-672c-421a-b1ac-3d0d8aea59ca](selected/card-1573f7f9-672c-421a-b1ac-3d0d8aea59ca.md)
- [card-162421d2-8761-437f-bed9-578b61c96f1f](selected/card-162421d2-8761-437f-bed9-578b61c96f1f.md)
- [card-162572f2-1757-42e9-bd97-e6bd9a762c0e](selected/card-162572f2-1757-42e9-bd97-e6bd9a762c0e.md)
- [card-16437a83-be52-44cd-a768-a767c9347eb2](selected/card-16437a83-be52-44cd-a768-a767c9347eb2.md)
- [card-16cadebf-c484-41f8-9e38-5c2c528f5b54](selected/card-16cadebf-c484-41f8-9e38-5c2c528f5b54.md)
- [card-17039058-822d-409f-938c-b727a366ba63](selected/card-17039058-822d-409f-938c-b727a366ba63.md)
- [card-176f5ba8-6e7b-4234-a298-b6164f51656f](selected/card-176f5ba8-6e7b-4234-a298-b6164f51656f.md)
- [card-17975a20-2c13-4325-be1e-0bcda5063a2d](selected/card-17975a20-2c13-4325-be1e-0bcda5063a2d.md)
- [card-17b60106-a4c7-410a-8ac3-ec8e74e29a7c](selected/card-17b60106-a4c7-410a-8ac3-ec8e74e29a7c.md)
- [card-17c651c7-da4e-45e9-9a64-fad3e873123d](selected/card-17c651c7-da4e-45e9-9a64-fad3e873123d.md)
- [card-17dbbca3-ac1c-4d4e-9618-3e66ac3ccd24](selected/card-17dbbca3-ac1c-4d4e-9618-3e66ac3ccd24.md)
- [card-181965fb-e685-4b1f-9bd6-3a33bed933b2](selected/card-181965fb-e685-4b1f-9bd6-3a33bed933b2.md)
- [card-1890ef1b-38e5-432d-b040-f33cea7814e7](selected/card-1890ef1b-38e5-432d-b040-f33cea7814e7.md)
- [card-18bdc181-9592-4147-81fb-7f83ce137f70](selected/card-18bdc181-9592-4147-81fb-7f83ce137f70.md)
- [card-1a3a274d-41da-47db-ad41-5720f36a7963](selected/card-1a3a274d-41da-47db-ad41-5720f36a7963.md)
- [card-1b5e6560-ff2e-4475-96cb-63f64c8a86db](selected/card-1b5e6560-ff2e-4475-96cb-63f64c8a86db.md)
- [card-1c747fe2-289e-492a-a846-aa77707e2dc3](selected/card-1c747fe2-289e-492a-a846-aa77707e2dc3.md)
- [card-1c995c80-3301-409b-822b-9297aa260823](selected/card-1c995c80-3301-409b-822b-9297aa260823.md)
- [card-1cdac498-3c94-48d6-b94c-1d98697370ea](selected/card-1cdac498-3c94-48d6-b94c-1d98697370ea.md)
- [card-1de1b591-a73f-4974-b507-8c63e07a0868](selected/card-1de1b591-a73f-4974-b507-8c63e07a0868.md)
- [card-1ebf2142-f171-40cd-8143-15f50084b707](selected/card-1ebf2142-f171-40cd-8143-15f50084b707.md)
- [card-1ed9e351-0000-4b75-8ecb-d15bd88df68a](selected/card-1ed9e351-0000-4b75-8ecb-d15bd88df68a.md)
- [card-1f438b8f-fe23-4f3b-ab2e-f6c33676c462](selected/card-1f438b8f-fe23-4f3b-ab2e-f6c33676c462.md)
- [card-1f47c869-f4a9-43b0-aec0-8da4e3a3fec5](selected/card-1f47c869-f4a9-43b0-aec0-8da4e3a3fec5.md)
- [card-20283c4a-f1f0-42f0-bc08-6da87474426b](selected/card-20283c4a-f1f0-42f0-bc08-6da87474426b.md)
- [card-2038138e-2e52-41e4-90fc-443fa054c5c0](selected/card-2038138e-2e52-41e4-90fc-443fa054c5c0.md)
- [card-2068185c-1b50-47d0-aa3f-bf505d199428](selected/card-2068185c-1b50-47d0-aa3f-bf505d199428.md)
- [card-210940f1-3c11-4877-bbfc-2429c03f98ee](selected/card-210940f1-3c11-4877-bbfc-2429c03f98ee.md)
- [card-2167ac25-d042-4b48-b770-8b94acc1a965](selected/card-2167ac25-d042-4b48-b770-8b94acc1a965.md)
- [card-216a2a92-9ca3-4ca3-8af7-686c13b04290](selected/card-216a2a92-9ca3-4ca3-8af7-686c13b04290.md)
- [card-217062f5-96f1-454c-9507-17f34ef37070](selected/card-217062f5-96f1-454c-9507-17f34ef37070.md)
- [card-21efa6f2-3e7c-4576-b5a3-0b75b2843442](selected/card-21efa6f2-3e7c-4576-b5a3-0b75b2843442.md)
- [card-21fa2442-6eac-4dce-a9cc-76f0053fdb8f](selected/card-21fa2442-6eac-4dce-a9cc-76f0053fdb8f.md)
- [card-2251e34e-4ce8-4452-9dc6-d8cce8583996](selected/card-2251e34e-4ce8-4452-9dc6-d8cce8583996.md)
- [card-229d6627-1292-4ae1-8849-b0f956fa6540](selected/card-229d6627-1292-4ae1-8849-b0f956fa6540.md)
- [card-22a78443-db21-4656-b38a-e3e3186fd94b](selected/card-22a78443-db21-4656-b38a-e3e3186fd94b.md)
- [card-22ba474e-f6e6-450d-a4cf-0739f0b51079](selected/card-22ba474e-f6e6-450d-a4cf-0739f0b51079.md)
- [card-22e3cf1d-3559-4ce1-954c-8dc815342979](selected/card-22e3cf1d-3559-4ce1-954c-8dc815342979.md)
- [card-23467047-6dba-4498-b783-1ebc4f74b8c2](selected/card-23467047-6dba-4498-b783-1ebc4f74b8c2.md)
- [card-23a79523-4be0-4d17-80aa-5ea024cb3463](selected/card-23a79523-4be0-4d17-80aa-5ea024cb3463.md)
- [card-23b11fdc-61b5-4f5e-ad80-f81b729fc91d](selected/card-23b11fdc-61b5-4f5e-ad80-f81b729fc91d.md)
- [card-23d3e5fe-3f82-44cf-91a1-6646a12a0255](selected/card-23d3e5fe-3f82-44cf-91a1-6646a12a0255.md)
- [card-244d4807-0802-41bc-9460-55ac38a28a72](selected/card-244d4807-0802-41bc-9460-55ac38a28a72.md)
- [card-245d0ccf-87b6-460a-8b99-9e2079f2d375](selected/card-245d0ccf-87b6-460a-8b99-9e2079f2d375.md)
- [card-24a29be4-5bc2-469b-b2ce-2fb305c3facb](selected/card-24a29be4-5bc2-469b-b2ce-2fb305c3facb.md)
- [card-2550c2ae-834d-46e7-9ab4-d7bf7bfa6a78](selected/card-2550c2ae-834d-46e7-9ab4-d7bf7bfa6a78.md)
- [card-255d752a-8251-4e4c-99d6-4a1648de1474](selected/card-255d752a-8251-4e4c-99d6-4a1648de1474.md)
- [card-2588f348-d7a3-46c8-9ace-dca53ed5ef99](selected/card-2588f348-d7a3-46c8-9ace-dca53ed5ef99.md)
- [card-25c83d45-581f-48ba-b6bb-feb66e8a65c7](selected/card-25c83d45-581f-48ba-b6bb-feb66e8a65c7.md)
- [card-26005003-afcb-4c32-a760-be950246ff0f](selected/card-26005003-afcb-4c32-a760-be950246ff0f.md)
- [card-262a5d83-506c-4781-9bc9-1a2b5d83955c](selected/card-262a5d83-506c-4781-9bc9-1a2b5d83955c.md)
- [card-26d3a818-7faf-443a-a6bd-9773edaedf17](selected/card-26d3a818-7faf-443a-a6bd-9773edaedf17.md)
- [card-270a21c1-4c44-46ef-8c4f-e08484f360e1](selected/card-270a21c1-4c44-46ef-8c4f-e08484f360e1.md)
- [card-28b46183-c62f-47b1-9fee-3ba148202cab](selected/card-28b46183-c62f-47b1-9fee-3ba148202cab.md)
- [card-29737a60-3ebd-40d9-b935-c4f54b90d45d](selected/card-29737a60-3ebd-40d9-b935-c4f54b90d45d.md)
- [card-2993dc7d-723d-4a9b-94bd-4bb02a9f7243](selected/card-2993dc7d-723d-4a9b-94bd-4bb02a9f7243.md)
- [card-2ab88c99-aaa0-4a91-9225-0bbfba04b6bc](selected/card-2ab88c99-aaa0-4a91-9225-0bbfba04b6bc.md)
- [card-2b0afb89-0944-4861-b9c3-e909e2ac215e](selected/card-2b0afb89-0944-4861-b9c3-e909e2ac215e.md)
- [card-2bb2eda7-3b38-4c56-870f-c3218a1056f5](selected/card-2bb2eda7-3b38-4c56-870f-c3218a1056f5.md)
- [card-2bf65e7d-6d31-4ad6-93cd-623612d3175d](selected/card-2bf65e7d-6d31-4ad6-93cd-623612d3175d.md)
- [card-2c10cae2-951a-4f4f-94e4-8713b58d07dd](selected/card-2c10cae2-951a-4f4f-94e4-8713b58d07dd.md)
- [card-2c49d24a-98a4-43c2-bb59-1ef13d4214c2](selected/card-2c49d24a-98a4-43c2-bb59-1ef13d4214c2.md)
- [card-2cb98ca9-d7bb-416b-a17e-ee5f8e4d78f2](selected/card-2cb98ca9-d7bb-416b-a17e-ee5f8e4d78f2.md)
- [card-2d1bbeda-2e81-4aaa-9494-094ec3dd6c3b](selected/card-2d1bbeda-2e81-4aaa-9494-094ec3dd6c3b.md)
- [card-2d7e00b6-12f0-4b03-82a6-50e3d1b5395e](selected/card-2d7e00b6-12f0-4b03-82a6-50e3d1b5395e.md)
- [card-2e467fab-e808-44d3-99bf-e3621baeb7cb](selected/card-2e467fab-e808-44d3-99bf-e3621baeb7cb.md)
- [card-2ec4288e-34c6-4831-a2c0-ba1ca1d9d1dc](selected/card-2ec4288e-34c6-4831-a2c0-ba1ca1d9d1dc.md)
- [card-2f2c549d-0293-4b9d-b9a8-ff392800f3a5](selected/card-2f2c549d-0293-4b9d-b9a8-ff392800f3a5.md)
- [card-2f533667-e29b-4bec-897a-e7a9eee08314](selected/card-2f533667-e29b-4bec-897a-e7a9eee08314.md)
- [card-2f83ca86-e23d-40f7-8085-6928d8cfef9b](selected/card-2f83ca86-e23d-40f7-8085-6928d8cfef9b.md)
- [card-2ffc6372-f63b-4f32-8dd0-2d7938aeb412](selected/card-2ffc6372-f63b-4f32-8dd0-2d7938aeb412.md)
- [card-31b4e85d-89fc-4712-8f05-7ec097b1d3b6](selected/card-31b4e85d-89fc-4712-8f05-7ec097b1d3b6.md)
- [card-324824cb-f938-401c-b9b5-d8908b431ef0](selected/card-324824cb-f938-401c-b9b5-d8908b431ef0.md)
- [card-32e5339e-9e4f-46f8-b305-f9d6d3ba8bb5](selected/card-32e5339e-9e4f-46f8-b305-f9d6d3ba8bb5.md)
- [card-32fbb638-ab14-4e8b-a07a-d4c44e3496f2](selected/card-32fbb638-ab14-4e8b-a07a-d4c44e3496f2.md)
- [card-332b6ed7-90de-46c0-85ad-1ad708b2c1e1](selected/card-332b6ed7-90de-46c0-85ad-1ad708b2c1e1.md)
- [card-339f5334-b65a-445a-a016-20e997e0b4bb](selected/card-339f5334-b65a-445a-a016-20e997e0b4bb.md)
- [card-33a90122-7280-4481-9b97-5879194cae40](selected/card-33a90122-7280-4481-9b97-5879194cae40.md)
- [card-33c722cf-b4bf-431f-aefd-ee96241a7fbf](selected/card-33c722cf-b4bf-431f-aefd-ee96241a7fbf.md)
- [card-33d405ea-7a9a-4970-b70f-9c05d90dd6f0](selected/card-33d405ea-7a9a-4970-b70f-9c05d90dd6f0.md)
- [card-33e85a8a-86df-4cdc-a9cc-8cbabe92c3c0](selected/card-33e85a8a-86df-4cdc-a9cc-8cbabe92c3c0.md)
- [card-33fa949c-f29e-4a98-9381-ecfa9e5c3f6d](selected/card-33fa949c-f29e-4a98-9381-ecfa9e5c3f6d.md)
- [card-3407eb6e-b74d-4159-a801-d7163937953c](selected/card-3407eb6e-b74d-4159-a801-d7163937953c.md)
- [card-340bbe8b-e987-4c3e-ab4e-9dee63e57d4f](selected/card-340bbe8b-e987-4c3e-ab4e-9dee63e57d4f.md)
- [card-34493cf5-7586-48ef-806d-57273b2ab034](selected/card-34493cf5-7586-48ef-806d-57273b2ab034.md)
- [card-34994475-b914-44f6-8ca1-c2747b6d5956](selected/card-34994475-b914-44f6-8ca1-c2747b6d5956.md)
- [card-34d34f2c-06ff-4acf-8f2f-ff867774b777](selected/card-34d34f2c-06ff-4acf-8f2f-ff867774b777.md)
- [card-34f34409-326d-4994-a0ea-1a69aa278f03](selected/card-34f34409-326d-4994-a0ea-1a69aa278f03.md)
- [card-35428c77-9731-4d4d-8f75-e939a491cf86](selected/card-35428c77-9731-4d4d-8f75-e939a491cf86.md)
- [card-35807c14-4647-482f-9ba1-6d640fd5e8d8](selected/card-35807c14-4647-482f-9ba1-6d640fd5e8d8.md)
- [card-358789f9-7d87-411d-919e-d597da665cbd](selected/card-358789f9-7d87-411d-919e-d597da665cbd.md)
- [card-36937483-30cb-449a-8028-75017a124922](selected/card-36937483-30cb-449a-8028-75017a124922.md)
- [card-36cb3d18-019c-464d-b591-8c87e1b81f31](selected/card-36cb3d18-019c-464d-b591-8c87e1b81f31.md)
- [card-370c37f7-2484-40e8-8fd9-c10cf6f5d5f2](selected/card-370c37f7-2484-40e8-8fd9-c10cf6f5d5f2.md)
- [card-37688720-03de-4eca-a82d-a0afe8d58adc](selected/card-37688720-03de-4eca-a82d-a0afe8d58adc.md)
- [card-376fa374-ead1-4728-ab8b-aca230b72031](selected/card-376fa374-ead1-4728-ab8b-aca230b72031.md)
- [card-377179d5-ac83-4d34-b5b1-f3d8caa60f79](selected/card-377179d5-ac83-4d34-b5b1-f3d8caa60f79.md)
- [card-37a5ab64-12e4-4aad-9a09-46a26fe9953b](selected/card-37a5ab64-12e4-4aad-9a09-46a26fe9953b.md)
- [card-37c06f89-db36-4937-9404-2b07cd22e1a6](selected/card-37c06f89-db36-4937-9404-2b07cd22e1a6.md)
- [card-382d18a2-438e-4ae7-a83f-1658ef1f9b07](selected/card-382d18a2-438e-4ae7-a83f-1658ef1f9b07.md)
- [card-38347ab3-ae43-4d10-b665-8520ace0eb76](selected/card-38347ab3-ae43-4d10-b665-8520ace0eb76.md)
- [card-383e9005-5869-4d1d-917d-30e5f214fbd9](selected/card-383e9005-5869-4d1d-917d-30e5f214fbd9.md)
- [card-38538aff-b6f9-4c30-992e-7fd78da3c44a](selected/card-38538aff-b6f9-4c30-992e-7fd78da3c44a.md)
- [card-38877c68-b69b-4ee1-8e8f-5137a184a8f7](selected/card-38877c68-b69b-4ee1-8e8f-5137a184a8f7.md)
- [card-38a12bd7-4394-44a8-91a0-6a4ff7fa4f71](selected/card-38a12bd7-4394-44a8-91a0-6a4ff7fa4f71.md)
- [card-393a254f-be31-431a-9341-a51286f8cbce](selected/card-393a254f-be31-431a-9341-a51286f8cbce.md)
- [card-39451b4d-cd7a-40da-b457-cb51b609173f](selected/card-39451b4d-cd7a-40da-b457-cb51b609173f.md)
- [card-395611fa-aec2-4c9e-92c3-70cf95cc00f4](selected/card-395611fa-aec2-4c9e-92c3-70cf95cc00f4.md)
- [card-3979067a-9c68-443d-a85f-d9f07be880b9](selected/card-3979067a-9c68-443d-a85f-d9f07be880b9.md)
- [card-3a024389-91a1-460c-b4e8-3f212d2b8400](selected/card-3a024389-91a1-460c-b4e8-3f212d2b8400.md)
- [card-3a091f7b-efc9-4aaa-9da8-157ef8099a36](selected/card-3a091f7b-efc9-4aaa-9da8-157ef8099a36.md)
- [card-3a310554-3f69-4158-bb94-9d6965c7125a](selected/card-3a310554-3f69-4158-bb94-9d6965c7125a.md)
- [card-3a59c882-8bb8-49ba-862f-125020dd5bec](selected/card-3a59c882-8bb8-49ba-862f-125020dd5bec.md)
- [card-3aa83ed2-f48b-4ce6-a614-2c54ddf50538](selected/card-3aa83ed2-f48b-4ce6-a614-2c54ddf50538.md)
- [card-3b1c6c1e-e298-4f45-8ab7-e0bb5358e11f](selected/card-3b1c6c1e-e298-4f45-8ab7-e0bb5358e11f.md)
- [card-3bc8a406-3ae7-4f56-a33c-b4a2c115b917](selected/card-3bc8a406-3ae7-4f56-a33c-b4a2c115b917.md)
- [card-3bfa088c-9a47-4123-aee5-4de44e355bef](selected/card-3bfa088c-9a47-4123-aee5-4de44e355bef.md)
- [card-3c43efd6-b1a8-452c-ae20-9a936c3340ab](selected/card-3c43efd6-b1a8-452c-ae20-9a936c3340ab.md)
- [card-3c8cbf0f-0288-4b5e-bd4f-0f208670b6b5](selected/card-3c8cbf0f-0288-4b5e-bd4f-0f208670b6b5.md)
- [card-3c9faba7-f2d3-4978-be94-020dc8003dc0](selected/card-3c9faba7-f2d3-4978-be94-020dc8003dc0.md)
- [card-3cc6475d-aae9-4592-a26b-0fbb4269759d](selected/card-3cc6475d-aae9-4592-a26b-0fbb4269759d.md)
- [card-3ceee5c2-321c-49ec-ba49-1fac7f6ee2cc](selected/card-3ceee5c2-321c-49ec-ba49-1fac7f6ee2cc.md)
- [card-3d240726-5214-4493-8537-29bf65db1e4b](selected/card-3d240726-5214-4493-8537-29bf65db1e4b.md)
- [card-3d6fa57a-aa53-4b5c-b8af-a7612c823117](selected/card-3d6fa57a-aa53-4b5c-b8af-a7612c823117.md)
- [card-3dcc35f3-74dc-46a8-8aa9-3411189f0547](selected/card-3dcc35f3-74dc-46a8-8aa9-3411189f0547.md)
- [card-3dd196b6-a85a-4e3e-bb57-ec34241f8117](selected/card-3dd196b6-a85a-4e3e-bb57-ec34241f8117.md)
- [card-3dfbf95e-a91b-429c-96e2-95ac777e7027](selected/card-3dfbf95e-a91b-429c-96e2-95ac777e7027.md)
- [card-3e229329-65e4-4240-959a-b97b26908c0e](selected/card-3e229329-65e4-4240-959a-b97b26908c0e.md)
- [card-3ea3c681-f0ad-45a2-bc25-2813efd8d560](selected/card-3ea3c681-f0ad-45a2-bc25-2813efd8d560.md)
- [card-3ecaefc8-ead2-47a3-a7ea-b030faab65a7](selected/card-3ecaefc8-ead2-47a3-a7ea-b030faab65a7.md)
- [card-3ed14ea7-ee62-4604-af3b-deafb00108c3](selected/card-3ed14ea7-ee62-4604-af3b-deafb00108c3.md)
- [card-3f3b2c10-21f8-4e13-be83-4ef3fa36e123](selected/card-3f3b2c10-21f8-4e13-be83-4ef3fa36e123.md)
- [card-3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97](selected/card-3f8e7a45-4c6e-4ee6-93d0-b7de9715ec97.md)
- [card-41785f7b-3d02-4b7f-86ff-b381f626142e](selected/card-41785f7b-3d02-4b7f-86ff-b381f626142e.md)
- [card-4236851b-5366-43a1-bde4-f525b4fbcbce](selected/card-4236851b-5366-43a1-bde4-f525b4fbcbce.md)
- [card-4245ee98-2d4c-49d1-8d07-80760cae2bf9](selected/card-4245ee98-2d4c-49d1-8d07-80760cae2bf9.md)
- [card-4262a726-d1da-4bdc-ab14-73212aa83f9c](selected/card-4262a726-d1da-4bdc-ab14-73212aa83f9c.md)
- [card-42d86827-6459-42fc-86b6-6eb055604c36](selected/card-42d86827-6459-42fc-86b6-6eb055604c36.md)
- [card-4304035c-c3e4-4a19-aa1f-92a83d8aed1f](selected/card-4304035c-c3e4-4a19-aa1f-92a83d8aed1f.md)
- [card-4306a9e5-6845-4fd4-96ad-8888147612aa](selected/card-4306a9e5-6845-4fd4-96ad-8888147612aa.md)
- [card-4372205f-45e6-49c7-b1fd-13a41e20d4de](selected/card-4372205f-45e6-49c7-b1fd-13a41e20d4de.md)
- [card-4386ae4e-560a-4251-942c-0f84ba7448fa](selected/card-4386ae4e-560a-4251-942c-0f84ba7448fa.md)
- [card-43985bbc-a0f6-4812-984e-392bc8562633](selected/card-43985bbc-a0f6-4812-984e-392bc8562633.md)
- [card-44074791-da32-498b-879f-22192b94a9b0](selected/card-44074791-da32-498b-879f-22192b94a9b0.md)
- [card-4421ab7d-6d9b-4edd-b5a0-53a8ed84da6f](selected/card-4421ab7d-6d9b-4edd-b5a0-53a8ed84da6f.md)
- [card-44e02e70-07ab-4795-8037-55185bd11d54](selected/card-44e02e70-07ab-4795-8037-55185bd11d54.md)
- [card-44e0ffa3-8915-4c1f-8f1a-4aeea1365f07](selected/card-44e0ffa3-8915-4c1f-8f1a-4aeea1365f07.md)
- [card-45181cb8-2090-4471-ba90-e5a8f04d525f](selected/card-45181cb8-2090-4471-ba90-e5a8f04d525f.md)
- [card-455f66eb-3e33-4b51-9ec1-32288bdd3a68](selected/card-455f66eb-3e33-4b51-9ec1-32288bdd3a68.md)
- [card-457af74a-02b3-4659-846d-63e482667f34](selected/card-457af74a-02b3-4659-846d-63e482667f34.md)
- [card-4620bfa8-7198-44ae-a162-51a19ca0f555](selected/card-4620bfa8-7198-44ae-a162-51a19ca0f555.md)
- [card-46a07b53-ff58-4bd6-80dd-ded2eb0e29a3](selected/card-46a07b53-ff58-4bd6-80dd-ded2eb0e29a3.md)
- [card-46ce3698-e4e6-44e9-8b99-2b12a703e91e](selected/card-46ce3698-e4e6-44e9-8b99-2b12a703e91e.md)
- [card-482006a0-bb2a-4533-891b-2195da5e0f01](selected/card-482006a0-bb2a-4533-891b-2195da5e0f01.md)
- [card-48390b8d-db41-48a5-9bac-316660ab7252](selected/card-48390b8d-db41-48a5-9bac-316660ab7252.md)
- [card-48712d36-5c13-4ded-87a4-68106da4a5cd](selected/card-48712d36-5c13-4ded-87a4-68106da4a5cd.md)
- [card-49136bdc-bc50-49a2-999a-1ef9c16ea130](selected/card-49136bdc-bc50-49a2-999a-1ef9c16ea130.md)
- [card-492e0e6c-8c27-4376-938b-f8a8b6205810](selected/card-492e0e6c-8c27-4376-938b-f8a8b6205810.md)
- [card-4a10c945-ad8b-47b6-8cbd-7b4e2612a9b0](selected/card-4a10c945-ad8b-47b6-8cbd-7b4e2612a9b0.md)
- [card-4b033a0a-c1ae-44d7-9662-72cbbfda024b](selected/card-4b033a0a-c1ae-44d7-9662-72cbbfda024b.md)
- [card-4b22be3a-8ce1-47d1-b82e-6c3ccfb0548b](selected/card-4b22be3a-8ce1-47d1-b82e-6c3ccfb0548b.md)
- [card-4b515bb0-f275-4400-8032-3173b799ab40](selected/card-4b515bb0-f275-4400-8032-3173b799ab40.md)
- [card-4c6a0c30-b547-4eff-8ff4-0ca25803c076](selected/card-4c6a0c30-b547-4eff-8ff4-0ca25803c076.md)
- [card-4c9bcba6-87b5-4fb3-97ee-6fe5b739337d](selected/card-4c9bcba6-87b5-4fb3-97ee-6fe5b739337d.md)
- [card-4cd82c7a-86df-4d29-b578-c009208c0d4b](selected/card-4cd82c7a-86df-4d29-b578-c009208c0d4b.md)
- [card-4ce156f8-6b0b-41ce-9e8f-b2735c757406](selected/card-4ce156f8-6b0b-41ce-9e8f-b2735c757406.md)
- [card-4d739edc-4e02-4b35-a2a0-e9685c6e2889](selected/card-4d739edc-4e02-4b35-a2a0-e9685c6e2889.md)
- [card-4e0b647a-6e1a-421b-bca9-8d5e346bda80](selected/card-4e0b647a-6e1a-421b-bca9-8d5e346bda80.md)
- [card-4e7a8817-1a66-45c3-ade9-eac79b40b89f](selected/card-4e7a8817-1a66-45c3-ade9-eac79b40b89f.md)
- [card-4ef583ab-e0a0-4e4b-bd65-af766038b1fd](selected/card-4ef583ab-e0a0-4e4b-bd65-af766038b1fd.md)
- [card-4fd493b3-63f9-4633-8f88-8755e489da32](selected/card-4fd493b3-63f9-4633-8f88-8755e489da32.md)
- [card-50330e48-db74-4c5f-a0bc-f9a8607e8f31](selected/card-50330e48-db74-4c5f-a0bc-f9a8607e8f31.md)
- [card-50b14338-9318-4327-a1dd-c0ef38903cc4](selected/card-50b14338-9318-4327-a1dd-c0ef38903cc4.md)
- [card-51f9a6cc-8eb2-44ed-a2d9-913ac514ad67](selected/card-51f9a6cc-8eb2-44ed-a2d9-913ac514ad67.md)
- [card-522dd417-364b-44ab-8ca9-fb55db5f26a6](selected/card-522dd417-364b-44ab-8ca9-fb55db5f26a6.md)
- [card-522e8db5-857e-492f-afed-d60cd2ce3dcd](selected/card-522e8db5-857e-492f-afed-d60cd2ce3dcd.md)
- [card-52562194-4a97-40d2-aa73-7827f7834f2f](selected/card-52562194-4a97-40d2-aa73-7827f7834f2f.md)
- [card-5277a68e-1ceb-4b40-8e10-3d0564f5d7be](selected/card-5277a68e-1ceb-4b40-8e10-3d0564f5d7be.md)
- [card-52867cdd-8bf2-4cae-bb8d-0f16a18a455b](selected/card-52867cdd-8bf2-4cae-bb8d-0f16a18a455b.md)
- [card-52e77cc3-f8e9-4a20-811b-fe1e46a96ad7](selected/card-52e77cc3-f8e9-4a20-811b-fe1e46a96ad7.md)
- [card-53cc4b93-538d-4193-8bbb-5b73d3ce9d79](selected/card-53cc4b93-538d-4193-8bbb-5b73d3ce9d79.md)
- [card-53f7c868-b03e-4fc2-8dcf-a75bbfa3272b](selected/card-53f7c868-b03e-4fc2-8dcf-a75bbfa3272b.md)
- [card-545f56c6-b10f-4868-8aa8-ea3154980854](selected/card-545f56c6-b10f-4868-8aa8-ea3154980854.md)
- [card-555df32f-f8e9-49af-bc4a-1194ea325a97](selected/card-555df32f-f8e9-49af-bc4a-1194ea325a97.md)
- [card-55f3c721-e13a-406e-bc8e-d6cdc91ac477](selected/card-55f3c721-e13a-406e-bc8e-d6cdc91ac477.md)
- [card-56719f6a-1a6c-4c0a-8d21-18f7d7350b68](selected/card-56719f6a-1a6c-4c0a-8d21-18f7d7350b68.md)
- [card-579cbd92-797f-4cdf-91ed-fca7a523eae5](selected/card-579cbd92-797f-4cdf-91ed-fca7a523eae5.md)
- [card-57cf576b-5a03-4c60-a531-544df2638323](selected/card-57cf576b-5a03-4c60-a531-544df2638323.md)
- [card-5825997b-10d7-4a36-972c-a80ddd90b8ed](selected/card-5825997b-10d7-4a36-972c-a80ddd90b8ed.md)
- [card-584b15f2-6ae9-413a-8b8d-9244dbea4878](selected/card-584b15f2-6ae9-413a-8b8d-9244dbea4878.md)
- [card-58582fac-4c42-4a1c-9ab1-4a892b500da4](selected/card-58582fac-4c42-4a1c-9ab1-4a892b500da4.md)
- [card-58916455-844c-4d97-908f-8205bdc117c0](selected/card-58916455-844c-4d97-908f-8205bdc117c0.md)
- [card-59154c04-6bc5-4b95-af1f-6de5fed05649](selected/card-59154c04-6bc5-4b95-af1f-6de5fed05649.md)
- [card-59dbc873-72d9-4e7b-9442-2c7b8e8523e1](selected/card-59dbc873-72d9-4e7b-9442-2c7b8e8523e1.md)
- [card-5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0](selected/card-5b2460a5-6ae5-4cad-ba94-1a9e98e6e4c0.md)
- [card-5b5bf1fa-6502-4790-b66b-f0f8504ebc7c](selected/card-5b5bf1fa-6502-4790-b66b-f0f8504ebc7c.md)
- [card-5b7f6cc3-8d4e-42e5-a908-7ebe3bccaf1e](selected/card-5b7f6cc3-8d4e-42e5-a908-7ebe3bccaf1e.md)
- [card-5ba73182-30a7-4bad-9cb6-c0feecc2db33](selected/card-5ba73182-30a7-4bad-9cb6-c0feecc2db33.md)
- [card-5bd06f9e-9a42-455d-ad26-24bc04e51c7c](selected/card-5bd06f9e-9a42-455d-ad26-24bc04e51c7c.md)
- [card-5c367b7d-3cb4-45db-b836-dad953efce15](selected/card-5c367b7d-3cb4-45db-b836-dad953efce15.md)
- [card-5c58353a-fd60-4528-bf0d-669626cda0b2](selected/card-5c58353a-fd60-4528-bf0d-669626cda0b2.md)
- [card-5cbbb3f3-63a4-4983-81ea-8c405b10e63f](selected/card-5cbbb3f3-63a4-4983-81ea-8c405b10e63f.md)
- [card-5d22ab00-b454-4407-93d7-65b47f56cbaa](selected/card-5d22ab00-b454-4407-93d7-65b47f56cbaa.md)
- [card-5d86a59a-ba1f-45f7-b829-dca6f9f3e624](selected/card-5d86a59a-ba1f-45f7-b829-dca6f9f3e624.md)
- [card-5e2bf834-7f92-4da5-beac-0dad817dc233](selected/card-5e2bf834-7f92-4da5-beac-0dad817dc233.md)
- [card-5e57a8cd-f4f0-40b2-84a0-e002751c0d40](selected/card-5e57a8cd-f4f0-40b2-84a0-e002751c0d40.md)
- [card-5e6faa98-cf55-430d-87ce-8085f68aa20a](selected/card-5e6faa98-cf55-430d-87ce-8085f68aa20a.md)
- [card-5ece7d03-9ee7-4953-a06e-9d8e41874903](selected/card-5ece7d03-9ee7-4953-a06e-9d8e41874903.md)
- [card-5f0d3be8-e63e-4ade-ae58-6b0c14f2ce6d](selected/card-5f0d3be8-e63e-4ade-ae58-6b0c14f2ce6d.md)
- [card-5f627e45-deee-4a4f-8128-57b0d8ebc553](selected/card-5f627e45-deee-4a4f-8128-57b0d8ebc553.md)
- [card-5fae52ed-1b84-406e-951d-b0d329dc48a7](selected/card-5fae52ed-1b84-406e-951d-b0d329dc48a7.md)
- [card-5fb899c1-3a2f-4b5e-a82d-fece51bdf786](selected/card-5fb899c1-3a2f-4b5e-a82d-fece51bdf786.md)
- [card-60433b48-d27f-413c-905c-43839b1943f1](selected/card-60433b48-d27f-413c-905c-43839b1943f1.md)
- [card-6130f22d-7901-4f9f-b777-27bb0dacc063](selected/card-6130f22d-7901-4f9f-b777-27bb0dacc063.md)
- [card-616d6013-24f4-4999-9bf3-5b0764e52fa6](selected/card-616d6013-24f4-4999-9bf3-5b0764e52fa6.md)
- [card-6225a704-430a-4f56-ad87-0e8d87f285f5](selected/card-6225a704-430a-4f56-ad87-0e8d87f285f5.md)
- [card-6284ef01-d17d-4584-aecb-1b841ae638e5](selected/card-6284ef01-d17d-4584-aecb-1b841ae638e5.md)
- [card-62e44e0d-eda0-4275-8367-49dab9a087c3](selected/card-62e44e0d-eda0-4275-8367-49dab9a087c3.md)
- [card-63bfb9ca-d9d5-4c17-be39-82eb115bc20c](selected/card-63bfb9ca-d9d5-4c17-be39-82eb115bc20c.md)
- [card-63c04040-e109-494e-baa6-c639a6c9a996](selected/card-63c04040-e109-494e-baa6-c639a6c9a996.md)
- [card-63dfe794-5f56-41ec-9883-5523b41cc3e0](selected/card-63dfe794-5f56-41ec-9883-5523b41cc3e0.md)
- [card-64132f93-66ac-4794-8c07-a88f9ed0e22b](selected/card-64132f93-66ac-4794-8c07-a88f9ed0e22b.md)
- [card-6519dc16-4960-4220-aaa8-7e4279743714](selected/card-6519dc16-4960-4220-aaa8-7e4279743714.md)
- [card-652e87af-7cf0-407f-9fb7-1a630fb8dd47](selected/card-652e87af-7cf0-407f-9fb7-1a630fb8dd47.md)
- [card-6556c4c0-b10d-4208-821b-0c0a49abd188](selected/card-6556c4c0-b10d-4208-821b-0c0a49abd188.md)
- [card-6587a463-a108-4854-b6d1-944e89b8c8a4](selected/card-6587a463-a108-4854-b6d1-944e89b8c8a4.md)
- [card-65c35934-796c-4495-a6b5-eea654dfcd55](selected/card-65c35934-796c-4495-a6b5-eea654dfcd55.md)
- [card-65e1558c-6b09-4ddc-b520-f19f4fb972af](selected/card-65e1558c-6b09-4ddc-b520-f19f4fb972af.md)
- [card-667c5676-7a18-4fa9-b965-b26797538e23](selected/card-667c5676-7a18-4fa9-b965-b26797538e23.md)
- [card-66a22b35-3dc0-4a74-8474-e73293403de6](selected/card-66a22b35-3dc0-4a74-8474-e73293403de6.md)
- [card-66f28905-c7fc-4ada-8fa0-199626d9bedb](selected/card-66f28905-c7fc-4ada-8fa0-199626d9bedb.md)
- [card-67a52a74-9474-4f4e-8785-6ff54078a8ca](selected/card-67a52a74-9474-4f4e-8785-6ff54078a8ca.md)
- [card-67d60b24-d429-4ded-90d9-06e49f28c396](selected/card-67d60b24-d429-4ded-90d9-06e49f28c396.md)
- [card-6800d01c-345d-4932-a2a4-8df0fb1902f2](selected/card-6800d01c-345d-4932-a2a4-8df0fb1902f2.md)
- [card-68954295-54e3-4303-a6bc-fc4547a4e3a3](selected/card-68954295-54e3-4303-a6bc-fc4547a4e3a3.md)
- [card-68a203a3-2283-4e29-b177-b3be43f76899](selected/card-68a203a3-2283-4e29-b177-b3be43f76899.md)
- [card-69b409b3-fa16-4c79-8b46-215a7036ed46](selected/card-69b409b3-fa16-4c79-8b46-215a7036ed46.md)
- [card-69d994f2-b8f6-425f-9655-977c2144d40c](selected/card-69d994f2-b8f6-425f-9655-977c2144d40c.md)
- [card-6a3862f0-8dfc-4ac9-8eb9-faefcad685d4](selected/card-6a3862f0-8dfc-4ac9-8eb9-faefcad685d4.md)
- [card-6a4ef075-9254-4d36-9572-622833fae54e](selected/card-6a4ef075-9254-4d36-9572-622833fae54e.md)
- [card-6a9c3401-570c-41cb-a605-75dfa57d6ab7](selected/card-6a9c3401-570c-41cb-a605-75dfa57d6ab7.md)
- [card-6b2e6a51-b9e6-4848-b7d7-98f02f2b897f](selected/card-6b2e6a51-b9e6-4848-b7d7-98f02f2b897f.md)
- [card-6b6e4ee2-52e6-452b-af15-c90eab5fc746](selected/card-6b6e4ee2-52e6-452b-af15-c90eab5fc746.md)
- [card-6b8cf2a0-b045-4d91-9d91-c602d40c6237](selected/card-6b8cf2a0-b045-4d91-9d91-c602d40c6237.md)
- [card-6caafe5a-884d-49e8-a62a-7bf609f0ce53](selected/card-6caafe5a-884d-49e8-a62a-7bf609f0ce53.md)
- [card-6cac6f76-f3c6-4b00-a468-166b07853401](selected/card-6cac6f76-f3c6-4b00-a468-166b07853401.md)
- [card-6d4e558e-9109-4918-a082-fdcbaffd516b](selected/card-6d4e558e-9109-4918-a082-fdcbaffd516b.md)
- [card-6e2a695d-305a-4bbe-b302-11fdc5c2a451](selected/card-6e2a695d-305a-4bbe-b302-11fdc5c2a451.md)
- [card-6e3b3a3f-e32f-4c72-a9fb-dd1e877876b6](selected/card-6e3b3a3f-e32f-4c72-a9fb-dd1e877876b6.md)
- [card-6e760cfe-45b9-4a3f-b2e2-4ca6ec2bd13a](selected/card-6e760cfe-45b9-4a3f-b2e2-4ca6ec2bd13a.md)
- [card-6edd2a36-3d65-4bf9-bd82-b6d03a7e8fea](selected/card-6edd2a36-3d65-4bf9-bd82-b6d03a7e8fea.md)
- [card-6f8a4998-35c7-4e30-a9e7-7d4ec933238a](selected/card-6f8a4998-35c7-4e30-a9e7-7d4ec933238a.md)
- [card-6fa07b6c-f01a-4416-b0fc-986b0fc4e412](selected/card-6fa07b6c-f01a-4416-b0fc-986b0fc4e412.md)
- [card-703243f0-8cb3-420f-958f-5fd4bde30293](selected/card-703243f0-8cb3-420f-958f-5fd4bde30293.md)
- [card-706833f7-af50-45bf-8f1d-d3a5a31cf2c8](selected/card-706833f7-af50-45bf-8f1d-d3a5a31cf2c8.md)
- [card-70e35385-6129-4bd1-861c-df04469566b7](selected/card-70e35385-6129-4bd1-861c-df04469566b7.md)
- [card-70fa2eba-565e-4fed-adc9-7f5d9fcbf1fa](selected/card-70fa2eba-565e-4fed-adc9-7f5d9fcbf1fa.md)
- [card-71099427-e110-488f-ab29-7867241fc7f0](selected/card-71099427-e110-488f-ab29-7867241fc7f0.md)
- [card-717bbb9d-0a5b-4979-a24b-9d54aac7657a](selected/card-717bbb9d-0a5b-4979-a24b-9d54aac7657a.md)
- [card-721eb5a2-d7cf-4db0-8013-ef3f596c52a5](selected/card-721eb5a2-d7cf-4db0-8013-ef3f596c52a5.md)
- [card-727ef984-1643-4a09-8283-a665508e85dd](selected/card-727ef984-1643-4a09-8283-a665508e85dd.md)
- [card-727f3201-1cfc-4ab2-9dfe-be4f7251f42f](selected/card-727f3201-1cfc-4ab2-9dfe-be4f7251f42f.md)
- [card-72a9a85d-7cfc-4b3c-82db-9d35be6c0982](selected/card-72a9a85d-7cfc-4b3c-82db-9d35be6c0982.md)
- [card-72cb5dcd-9b24-435c-921a-3766108374c4](selected/card-72cb5dcd-9b24-435c-921a-3766108374c4.md)
- [card-730e39e6-c61d-48b5-8827-bfd952bf1be7](selected/card-730e39e6-c61d-48b5-8827-bfd952bf1be7.md)
- [card-7346337e-ac12-4dd2-826d-77ec0013e74f](selected/card-7346337e-ac12-4dd2-826d-77ec0013e74f.md)
- [card-73864fcc-1bde-4bc0-831e-2b93e546e417](selected/card-73864fcc-1bde-4bc0-831e-2b93e546e417.md)
- [card-73b3682f-396a-4ebe-aaac-6ce3ee36283a](selected/card-73b3682f-396a-4ebe-aaac-6ce3ee36283a.md)
- [card-73ca14bb-0586-4716-8d4c-738a93950ed5](selected/card-73ca14bb-0586-4716-8d4c-738a93950ed5.md)
- [card-73e7a2ad-d11c-4867-b97d-f971809da778](selected/card-73e7a2ad-d11c-4867-b97d-f971809da778.md)
- [card-74027ba4-a6ba-4696-baf1-60ef0b27ee0a](selected/card-74027ba4-a6ba-4696-baf1-60ef0b27ee0a.md)
- [card-749d2994-44e7-40d3-8630-7bebed239e9e](selected/card-749d2994-44e7-40d3-8630-7bebed239e9e.md)
- [card-74b7fe23-5d3a-4092-8d78-7c0eba8f6f73](selected/card-74b7fe23-5d3a-4092-8d78-7c0eba8f6f73.md)
- [card-74b8182e-54be-444a-97b1-84fc5fd3c290](selected/card-74b8182e-54be-444a-97b1-84fc5fd3c290.md)
- [card-74c0164c-130f-4572-9066-626c77f6e2ff](selected/card-74c0164c-130f-4572-9066-626c77f6e2ff.md)
- [card-750d846e-2774-4296-8d9f-5207477d842d](selected/card-750d846e-2774-4296-8d9f-5207477d842d.md)
- [card-753cb2b2-24ce-484f-a2d0-be6fd2c67ebd](selected/card-753cb2b2-24ce-484f-a2d0-be6fd2c67ebd.md)
- [card-75b73eb2-dafd-43db-9e96-7e1995d9849f](selected/card-75b73eb2-dafd-43db-9e96-7e1995d9849f.md)
- [card-75e9ac31-5993-4039-93b2-9380ced2499a](selected/card-75e9ac31-5993-4039-93b2-9380ced2499a.md)
- [card-7617a6f7-c83b-4ee5-a681-c7e164456526](selected/card-7617a6f7-c83b-4ee5-a681-c7e164456526.md)
- [card-774dce79-67e0-4820-8013-c7a7347993ce](selected/card-774dce79-67e0-4820-8013-c7a7347993ce.md)
- [card-776341cb-d2ec-423f-9250-92dc8bd8d503](selected/card-776341cb-d2ec-423f-9250-92dc8bd8d503.md)
- [card-7777fab1-df3f-467f-b9e2-46dd2bd2166e](selected/card-7777fab1-df3f-467f-b9e2-46dd2bd2166e.md)
- [card-7798a4d9-1c1d-48e6-b9a2-ecd6aec1efa7](selected/card-7798a4d9-1c1d-48e6-b9a2-ecd6aec1efa7.md)
- [card-7799413d-e313-4a05-ad28-f4c926c26d28](selected/card-7799413d-e313-4a05-ad28-f4c926c26d28.md)
- [card-77eb44ca-53e9-4924-b19f-31732f14ef14](selected/card-77eb44ca-53e9-4924-b19f-31732f14ef14.md)
- [card-78124cd1-2658-43f3-a339-0755d84154d2](selected/card-78124cd1-2658-43f3-a339-0755d84154d2.md)
- [card-78a2972c-14f4-41f3-99f9-167948bdd73a](selected/card-78a2972c-14f4-41f3-99f9-167948bdd73a.md)
- [card-78db3190-59bc-4033-95bc-32d8ed872b6a](selected/card-78db3190-59bc-4033-95bc-32d8ed872b6a.md)
- [card-797bb53d-b111-41fe-95d7-64cb0f833b22](selected/card-797bb53d-b111-41fe-95d7-64cb0f833b22.md)
- [card-79ba18fd-f184-43c1-86df-56ee18ce806c](selected/card-79ba18fd-f184-43c1-86df-56ee18ce806c.md)
- [card-7a30316b-dcd5-4a4b-b959-eecde7ca92e7](selected/card-7a30316b-dcd5-4a4b-b959-eecde7ca92e7.md)
- [card-7a51780a-fa28-4ee0-94c7-4330800ca9cb](selected/card-7a51780a-fa28-4ee0-94c7-4330800ca9cb.md)
- [card-7abbd5af-a04b-476d-aee5-2b2f5114b019](selected/card-7abbd5af-a04b-476d-aee5-2b2f5114b019.md)
- [card-7acd7ef5-0e26-436d-962a-1a391f81c2e8](selected/card-7acd7ef5-0e26-436d-962a-1a391f81c2e8.md)
- [card-7b9fafe7-d26a-4ed5-b4c4-ce13763770b5](selected/card-7b9fafe7-d26a-4ed5-b4c4-ce13763770b5.md)
- [card-7c2a4fe5-43e8-4e20-bef2-0278d18afc4b](selected/card-7c2a4fe5-43e8-4e20-bef2-0278d18afc4b.md)
- [card-7c427c3d-ecd8-45ef-bebd-8f10f4a311db](selected/card-7c427c3d-ecd8-45ef-bebd-8f10f4a311db.md)
- [card-7c8b38b3-b808-4ad8-b4e5-39e216063ff6](selected/card-7c8b38b3-b808-4ad8-b4e5-39e216063ff6.md)
- [card-7cc81fb3-495c-47cd-8c56-96197d87e9e0](selected/card-7cc81fb3-495c-47cd-8c56-96197d87e9e0.md)
- [card-7cfeb732-8a35-4a1f-a417-11db4c1499fd](selected/card-7cfeb732-8a35-4a1f-a417-11db4c1499fd.md)
- [card-7d937265-02f5-4f2c-9fef-c5930e13b3be](selected/card-7d937265-02f5-4f2c-9fef-c5930e13b3be.md)
- [card-7dd4a1a1-d5f4-4ac7-a9f6-34af411f070b](selected/card-7dd4a1a1-d5f4-4ac7-a9f6-34af411f070b.md)
- [card-7e6b9b59-cd68-4e3c-827b-38833c92d6eb](selected/card-7e6b9b59-cd68-4e3c-827b-38833c92d6eb.md)
- [card-7eccd10d-f224-4467-af25-f2b768993f9f](selected/card-7eccd10d-f224-4467-af25-f2b768993f9f.md)
- [card-7edb3d15-4f70-4ebe-8c5e-caf6a225076d](selected/card-7edb3d15-4f70-4ebe-8c5e-caf6a225076d.md)
- [card-7f77a84e-5a4b-4834-aefa-3cecc175ae8e](selected/card-7f77a84e-5a4b-4834-aefa-3cecc175ae8e.md)
- [card-7f993ac7-c2cd-413c-a106-2c051a77ebf6](selected/card-7f993ac7-c2cd-413c-a106-2c051a77ebf6.md)
- [card-7fab8d65-af51-47d3-8f10-2676bf6e8ba3](selected/card-7fab8d65-af51-47d3-8f10-2676bf6e8ba3.md)
- [card-7fd61a18-6e4f-40c5-aa00-3d101ec1ec82](selected/card-7fd61a18-6e4f-40c5-aa00-3d101ec1ec82.md)
- [card-7fffbe7f-ad78-4bb6-a611-c37e495c6ee0](selected/card-7fffbe7f-ad78-4bb6-a611-c37e495c6ee0.md)
- [card-803815c5-12be-48b3-a101-f416c1ef9b7b](selected/card-803815c5-12be-48b3-a101-f416c1ef9b7b.md)
- [card-80433c2c-5196-42e0-b9fa-d7b12783f5fd](selected/card-80433c2c-5196-42e0-b9fa-d7b12783f5fd.md)
- [card-810a6cf5-e9f4-48e1-8e06-3e0af85633ce](selected/card-810a6cf5-e9f4-48e1-8e06-3e0af85633ce.md)
- [card-810d3afe-c644-444f-a4d9-88b323f0b581](selected/card-810d3afe-c644-444f-a4d9-88b323f0b581.md)
- [card-81ba3a33-0e04-4f68-9a42-1dd717733b57](selected/card-81ba3a33-0e04-4f68-9a42-1dd717733b57.md)
- [card-81c70ae7-3c18-4c9b-8505-e4db9e0e6518](selected/card-81c70ae7-3c18-4c9b-8505-e4db9e0e6518.md)
- [card-82563a5f-cae4-4ece-876c-0df245d2dc58](selected/card-82563a5f-cae4-4ece-876c-0df245d2dc58.md)
- [card-8291543f-d086-48aa-b2b7-5481ca8c9198](selected/card-8291543f-d086-48aa-b2b7-5481ca8c9198.md)
- [card-83101ba8-a569-4827-8c53-9ca0dfcd59a7](selected/card-83101ba8-a569-4827-8c53-9ca0dfcd59a7.md)
- [card-83798eb8-b14f-4620-bce2-1a6804a24dc7](selected/card-83798eb8-b14f-4620-bce2-1a6804a24dc7.md)
- [card-837e3fde-241f-4826-ad04-f146fdcf2278](selected/card-837e3fde-241f-4826-ad04-f146fdcf2278.md)
- [card-840119bf-e60f-4ff7-9c9b-d420d09df545](selected/card-840119bf-e60f-4ff7-9c9b-d420d09df545.md)
- [card-84910453-e5dc-4bff-8554-86a5f4ab2746](selected/card-84910453-e5dc-4bff-8554-86a5f4ab2746.md)
- [card-8629fdef-dbbe-4a97-a7e1-6b1646f4ca0b](selected/card-8629fdef-dbbe-4a97-a7e1-6b1646f4ca0b.md)
- [card-867aa0b7-b814-4d33-a677-f6368c8e93c0](selected/card-867aa0b7-b814-4d33-a677-f6368c8e93c0.md)
- [card-86bf58f2-7f25-4e10-b797-25e0e8e67769](selected/card-86bf58f2-7f25-4e10-b797-25e0e8e67769.md)
- [card-86e0e718-82b5-4c99-9837-1b4d8729a27e](selected/card-86e0e718-82b5-4c99-9837-1b4d8729a27e.md)
- [card-872ef617-7cdb-4a7a-85f5-efc9e12bece5](selected/card-872ef617-7cdb-4a7a-85f5-efc9e12bece5.md)
- [card-8785f42f-87b9-4a0a-89ce-ea423649ba9c](selected/card-8785f42f-87b9-4a0a-89ce-ea423649ba9c.md)
- [card-87efff06-b6cb-4a8f-937b-e50e367fd896](selected/card-87efff06-b6cb-4a8f-937b-e50e367fd896.md)
- [card-89215e6d-ebe7-4eb0-9999-11ee2e6eb1d2](selected/card-89215e6d-ebe7-4eb0-9999-11ee2e6eb1d2.md)
- [card-89a6e876-0b00-4671-9652-766fd7ef9bf2](selected/card-89a6e876-0b00-4671-9652-766fd7ef9bf2.md)
- [card-89ca686a-7c72-4d8f-9290-e89635624a83](selected/card-89ca686a-7c72-4d8f-9290-e89635624a83.md)
- [card-8a76a9b9-3127-45fe-b20f-a8f643276281](selected/card-8a76a9b9-3127-45fe-b20f-a8f643276281.md)
- [card-8aed54cb-d1bb-45ad-adbe-38e55d84ff31](selected/card-8aed54cb-d1bb-45ad-adbe-38e55d84ff31.md)
- [card-8b27326f-e7b8-4a4d-b589-df459246d19a](selected/card-8b27326f-e7b8-4a4d-b589-df459246d19a.md)
- [card-8b46b50c-f824-4c4e-86de-38065c6f9a64](selected/card-8b46b50c-f824-4c4e-86de-38065c6f9a64.md)
- [card-8bf8e846-9d10-4dbc-a379-df37bb9fb6d4](selected/card-8bf8e846-9d10-4dbc-a379-df37bb9fb6d4.md)
- [card-8c1fe337-375a-4add-93b6-0ac39ed72b4f](selected/card-8c1fe337-375a-4add-93b6-0ac39ed72b4f.md)
- [card-8c45bf9d-a017-43bf-9e32-67810a8a217b](selected/card-8c45bf9d-a017-43bf-9e32-67810a8a217b.md)
- [card-8c52bd39-0586-48ca-b263-17210cf9feb6](selected/card-8c52bd39-0586-48ca-b263-17210cf9feb6.md)
- [card-8cb36a67-9206-4665-a03f-64f52ba559c4](selected/card-8cb36a67-9206-4665-a03f-64f52ba559c4.md)
- [card-8d7e05ba-5406-4d5e-bb8f-a4a6f3b0eaa7](selected/card-8d7e05ba-5406-4d5e-bb8f-a4a6f3b0eaa7.md)
- [card-8dd5f5af-d2d8-4356-8617-8381081b930c](selected/card-8dd5f5af-d2d8-4356-8617-8381081b930c.md)
- [card-8ddfc283-c9b4-41a5-af88-cf0068e986cc](selected/card-8ddfc283-c9b4-41a5-af88-cf0068e986cc.md)
- [card-8ed932ff-986c-4592-ad70-53b3fac80d69](selected/card-8ed932ff-986c-4592-ad70-53b3fac80d69.md)
- [card-8f48c43e-fa70-4c4f-bb88-be0526303453](selected/card-8f48c43e-fa70-4c4f-bb88-be0526303453.md)
- [card-8fcf50cd-e6d0-4516-850f-d42ee75dcc3a](selected/card-8fcf50cd-e6d0-4516-850f-d42ee75dcc3a.md)
- [card-8fd85a54-f0c7-4e9f-a4b4-b9b513b98d95](selected/card-8fd85a54-f0c7-4e9f-a4b4-b9b513b98d95.md)
- [card-900ca697-ad38-4b2b-bc74-2ff7eb6ea951](selected/card-900ca697-ad38-4b2b-bc74-2ff7eb6ea951.md)
- [card-90f54959-2c9b-4b8a-84c9-d6893eb43553](selected/card-90f54959-2c9b-4b8a-84c9-d6893eb43553.md)
- [card-91d4a5fe-fd6d-4b14-a63f-61b4d0ecd9c4](selected/card-91d4a5fe-fd6d-4b14-a63f-61b4d0ecd9c4.md)
- [card-92eed395-62ca-4293-882b-8565c40daab5](selected/card-92eed395-62ca-4293-882b-8565c40daab5.md)
- [card-93723b12-db34-4047-885e-8606415b1553](selected/card-93723b12-db34-4047-885e-8606415b1553.md)
- [card-944a52d9-bb14-43c5-8d05-2afaf023dc9f](selected/card-944a52d9-bb14-43c5-8d05-2afaf023dc9f.md)
- [card-94f01534-7bb3-4b1e-8f77-e84156408686](selected/card-94f01534-7bb3-4b1e-8f77-e84156408686.md)
- [card-94fac5fe-97d5-4c12-a80c-8efff9d853ae](selected/card-94fac5fe-97d5-4c12-a80c-8efff9d853ae.md)
- [card-9545f126-062f-4410-a362-e16255a128d6](selected/card-9545f126-062f-4410-a362-e16255a128d6.md)
- [card-95ac482c-c6ad-49b4-937e-460241ae355f](selected/card-95ac482c-c6ad-49b4-937e-460241ae355f.md)
- [card-95fd897e-9086-42c4-8e0d-61bb02333c5f](selected/card-95fd897e-9086-42c4-8e0d-61bb02333c5f.md)
- [card-96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b](selected/card-96c2d71e-0fc9-42aa-bc6b-6d0ae3f66f8b.md)
- [card-97369152-3b85-4cf1-aeb9-b3a8f1c37611](selected/card-97369152-3b85-4cf1-aeb9-b3a8f1c37611.md)
- [card-973c684c-a396-4e40-8aaa-365bc64a6f9a](selected/card-973c684c-a396-4e40-8aaa-365bc64a6f9a.md)
- [card-97acd977-164d-49d5-b3a1-72e0d75c9016](selected/card-97acd977-164d-49d5-b3a1-72e0d75c9016.md)
- [card-97cabeda-9fe3-490d-99b4-4c8d87c17157](selected/card-97cabeda-9fe3-490d-99b4-4c8d87c17157.md)
- [card-981b0e21-e5e6-4a1e-bfde-679d56623f7f](selected/card-981b0e21-e5e6-4a1e-bfde-679d56623f7f.md)
- [card-98295bdc-db58-4e1f-ad4c-63092aea207e](selected/card-98295bdc-db58-4e1f-ad4c-63092aea207e.md)
- [card-9842734c-1eac-4509-a731-4c22017ae586](selected/card-9842734c-1eac-4509-a731-4c22017ae586.md)
- [card-9843d8a6-bcbf-40c2-8c41-316e97db9c62](selected/card-9843d8a6-bcbf-40c2-8c41-316e97db9c62.md)
- [card-98dd6d43-cc56-4656-9e0c-240d0679b404](selected/card-98dd6d43-cc56-4656-9e0c-240d0679b404.md)
- [card-99427ebe-c00d-4206-84ca-9764f6e952c6](selected/card-99427ebe-c00d-4206-84ca-9764f6e952c6.md)
- [card-994bc16d-fdc6-475c-96df-beeb4d5aa03e](selected/card-994bc16d-fdc6-475c-96df-beeb4d5aa03e.md)
- [card-9af4a832-d634-47aa-91ed-79d44fe08864](selected/card-9af4a832-d634-47aa-91ed-79d44fe08864.md)
- [card-9aff3d55-e25d-4f06-a783-c3aa9eb9fd50](selected/card-9aff3d55-e25d-4f06-a783-c3aa9eb9fd50.md)
- [card-9b7f1d05-707c-4ed3-9f0e-8ced1232c2ee](selected/card-9b7f1d05-707c-4ed3-9f0e-8ced1232c2ee.md)
- [card-9c44e556-4c7a-48bf-a108-c584f69c2cfa](selected/card-9c44e556-4c7a-48bf-a108-c584f69c2cfa.md)
- [card-9d63ba8a-a5cd-4fdb-bba3-95612be0077c](selected/card-9d63ba8a-a5cd-4fdb-bba3-95612be0077c.md)
- [card-9dd7f27a-e862-47d7-9158-034cf4d353b8](selected/card-9dd7f27a-e862-47d7-9158-034cf4d353b8.md)
- [card-9deded8b-cec4-4ede-a50b-131404d456d4](selected/card-9deded8b-cec4-4ede-a50b-131404d456d4.md)
- [card-9ea747cf-5d04-4aa7-bdc3-8145860cd1ba](selected/card-9ea747cf-5d04-4aa7-bdc3-8145860cd1ba.md)
- [card-9f6828e3-39d9-45d9-9bf1-0e3737a0321e](selected/card-9f6828e3-39d9-45d9-9bf1-0e3737a0321e.md)
- [card-9f8fe514-77ed-41b4-a6f3-c6f095bb97be](selected/card-9f8fe514-77ed-41b4-a6f3-c6f095bb97be.md)
- [card-9fc28e1f-f4ea-4bf8-9442-a36dba3b3b29](selected/card-9fc28e1f-f4ea-4bf8-9442-a36dba3b3b29.md)
- [card-a044474a-cd72-4e9d-bd8d-a08f2de9cdc0](selected/card-a044474a-cd72-4e9d-bd8d-a08f2de9cdc0.md)
- [card-a07698f6-5ad5-49a3-9da2-f82d407f5cd7](selected/card-a07698f6-5ad5-49a3-9da2-f82d407f5cd7.md)
- [card-a0d3bb63-2977-41b2-bcc3-2488e6696cb8](selected/card-a0d3bb63-2977-41b2-bcc3-2488e6696cb8.md)
- [card-a139eb7f-3853-490c-a839-35d0e5aed7b5](selected/card-a139eb7f-3853-490c-a839-35d0e5aed7b5.md)
- [card-a15547d0-bbcb-41ee-a9ae-8325a9e7fe1f](selected/card-a15547d0-bbcb-41ee-a9ae-8325a9e7fe1f.md)
- [card-a188fe7e-68de-4c7c-806c-bfe8fc7b44bf](selected/card-a188fe7e-68de-4c7c-806c-bfe8fc7b44bf.md)
- [card-a1eccd85-d243-4d27-bf49-d3ac816159e4](selected/card-a1eccd85-d243-4d27-bf49-d3ac816159e4.md)
- [card-a20a7cf8-2075-47ad-9229-36264b112e61](selected/card-a20a7cf8-2075-47ad-9229-36264b112e61.md)
- [card-a20dd48d-d344-4db1-b0e9-a2b71c3cc9d1](selected/card-a20dd48d-d344-4db1-b0e9-a2b71c3cc9d1.md)
- [card-a275f7ac-7dae-4422-875a-f34f24b6f28a](selected/card-a275f7ac-7dae-4422-875a-f34f24b6f28a.md)
- [card-a3635b3f-839c-4fe5-83a5-7c70e8630184](selected/card-a3635b3f-839c-4fe5-83a5-7c70e8630184.md)
- [card-a3f2c946-409f-4093-b4db-c954d3480a72](selected/card-a3f2c946-409f-4093-b4db-c954d3480a72.md)
- [card-a3f3a5b5-b931-4961-828c-501a33e5a0a0](selected/card-a3f3a5b5-b931-4961-828c-501a33e5a0a0.md)
- [card-a54f0869-94c8-42af-9080-166efb9486a4](selected/card-a54f0869-94c8-42af-9080-166efb9486a4.md)
- [card-a5575201-0d73-43c4-9290-940bbaefc61b](selected/card-a5575201-0d73-43c4-9290-940bbaefc61b.md)
- [card-a5729f11-6cde-4830-b882-ab4c5251c1a9](selected/card-a5729f11-6cde-4830-b882-ab4c5251c1a9.md)
- [card-a5d02339-9f6d-486e-87d8-5ec2274cf680](selected/card-a5d02339-9f6d-486e-87d8-5ec2274cf680.md)
- [card-a91f93fd-e428-4a36-b1b3-604b47a34287](selected/card-a91f93fd-e428-4a36-b1b3-604b47a34287.md)
- [card-aa1a6646-c1e6-4bff-9092-43ee3e137914](selected/card-aa1a6646-c1e6-4bff-9092-43ee3e137914.md)
- [card-aa959340-c869-4caa-92c7-572bd8d23eef](selected/card-aa959340-c869-4caa-92c7-572bd8d23eef.md)
- [card-aaadfe41-b2be-4183-b45e-a70e53a59d2e](selected/card-aaadfe41-b2be-4183-b45e-a70e53a59d2e.md)
- [card-aacd1aae-1bf0-43e4-99f4-c6d738af812c](selected/card-aacd1aae-1bf0-43e4-99f4-c6d738af812c.md)
- [card-ab26fbe2-e808-48b9-8d0d-3fbb6c3d554f](selected/card-ab26fbe2-e808-48b9-8d0d-3fbb6c3d554f.md)
- [card-abbcb153-0763-44c6-964f-b4ff0eb64257](selected/card-abbcb153-0763-44c6-964f-b4ff0eb64257.md)
- [card-ac10d218-f9a6-4058-9cda-a15ca1b0b7b5](selected/card-ac10d218-f9a6-4058-9cda-a15ca1b0b7b5.md)
- [card-ac641490-ca14-48d7-8cc4-b69ce984befa](selected/card-ac641490-ca14-48d7-8cc4-b69ce984befa.md)
- [card-ac8cc74d-e43b-4118-bba0-dfa8b9c04d45](selected/card-ac8cc74d-e43b-4118-bba0-dfa8b9c04d45.md)
- [card-ac8fba34-512c-4f24-999a-ab72f1ce4acb](selected/card-ac8fba34-512c-4f24-999a-ab72f1ce4acb.md)
- [card-ad7d854b-d303-40eb-acd6-03a8023e05e7](selected/card-ad7d854b-d303-40eb-acd6-03a8023e05e7.md)
- [card-add02a36-8811-438b-a8e1-f5c8a8146b4e](selected/card-add02a36-8811-438b-a8e1-f5c8a8146b4e.md)
- [card-ae1f2ab5-c6a5-4d49-a746-3cb4668bf805](selected/card-ae1f2ab5-c6a5-4d49-a746-3cb4668bf805.md)
- [card-ae7604bb-4818-45a3-960c-cf3d83f15964](selected/card-ae7604bb-4818-45a3-960c-cf3d83f15964.md)
- [card-aecc621f-67da-41a7-9d47-05ded302ae35](selected/card-aecc621f-67da-41a7-9d47-05ded302ae35.md)
- [card-afaef788-34d1-460b-b884-9d7ae6ddeb18](selected/card-afaef788-34d1-460b-b884-9d7ae6ddeb18.md)
- [card-b01e698b-608a-4fc7-8073-b01d044743ec](selected/card-b01e698b-608a-4fc7-8073-b01d044743ec.md)
- [card-b12cbda1-ac09-49eb-96b3-a4df27bc37ea](selected/card-b12cbda1-ac09-49eb-96b3-a4df27bc37ea.md)
- [card-b1544f21-7e98-461b-aed5-e748b0168c52](selected/card-b1544f21-7e98-461b-aed5-e748b0168c52.md)
- [card-b1a0e129-27f0-4a09-b00d-497e18777306](selected/card-b1a0e129-27f0-4a09-b00d-497e18777306.md)
- [card-b1bc8e58-ea4f-46a9-b833-d780cf6758b3](selected/card-b1bc8e58-ea4f-46a9-b833-d780cf6758b3.md)
- [card-b2187f45-80ae-4ac4-9f83-5eb7a00978e2](selected/card-b2187f45-80ae-4ac4-9f83-5eb7a00978e2.md)
- [card-b21c99b3-b975-4428-9c9a-326ded2fa8dc](selected/card-b21c99b3-b975-4428-9c9a-326ded2fa8dc.md)
- [card-b23a3d30-6b8e-4aad-890f-db0c3af43ace](selected/card-b23a3d30-6b8e-4aad-890f-db0c3af43ace.md)
- [card-b24ed296-e17d-4e36-8a86-a370868b0136](selected/card-b24ed296-e17d-4e36-8a86-a370868b0136.md)
- [card-b28dcb41-5e47-4719-892f-da009a5d50b4](selected/card-b28dcb41-5e47-4719-892f-da009a5d50b4.md)
- [card-b304ac72-7f40-40de-b8d6-6392909b6029](selected/card-b304ac72-7f40-40de-b8d6-6392909b6029.md)
- [card-b33656ae-3473-4223-845f-f9147f87678b](selected/card-b33656ae-3473-4223-845f-f9147f87678b.md)
- [card-b349f018-c20b-48b0-9e65-d5fd56b24b88](selected/card-b349f018-c20b-48b0-9e65-d5fd56b24b88.md)
- [card-b34b5b3f-7f17-4292-814e-634408a5d7a5](selected/card-b34b5b3f-7f17-4292-814e-634408a5d7a5.md)
- [card-b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6](selected/card-b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6.md)
- [card-b3b00911-ece7-4484-bc36-f211ce72b6cc](selected/card-b3b00911-ece7-4484-bc36-f211ce72b6cc.md)
- [card-b3d81980-76f2-44e2-b1c9-01e30c726312](selected/card-b3d81980-76f2-44e2-b1c9-01e30c726312.md)
- [card-b420e429-9dec-4993-a45f-3458795e5cbe](selected/card-b420e429-9dec-4993-a45f-3458795e5cbe.md)
- [card-b431a73b-cf4c-4154-810f-82b7c6099e66](selected/card-b431a73b-cf4c-4154-810f-82b7c6099e66.md)
- [card-b49642f6-20bd-468d-9dac-e578f9ac3091](selected/card-b49642f6-20bd-468d-9dac-e578f9ac3091.md)
- [card-b4ce2c8f-a19c-461e-8a2e-0ec2bd3ebca3](selected/card-b4ce2c8f-a19c-461e-8a2e-0ec2bd3ebca3.md)
- [card-b55d8cd6-037d-4d7c-90ec-51249d34b02e](selected/card-b55d8cd6-037d-4d7c-90ec-51249d34b02e.md)
- [card-b713e49f-1b13-42d1-91f2-cc7a579e7614](selected/card-b713e49f-1b13-42d1-91f2-cc7a579e7614.md)
- [card-b72fd535-0051-4f59-9d99-75895f751006](selected/card-b72fd535-0051-4f59-9d99-75895f751006.md)
- [card-b7505737-1fc8-4ee8-8b1d-5dde73b6a76d](selected/card-b7505737-1fc8-4ee8-8b1d-5dde73b6a76d.md)
- [card-b76d1ae6-ad1d-4bac-b4c3-2e03e0e84d9b](selected/card-b76d1ae6-ad1d-4bac-b4c3-2e03e0e84d9b.md)
- [card-b7b51ab1-403e-4640-8827-b04965aa6760](selected/card-b7b51ab1-403e-4640-8827-b04965aa6760.md)
- [card-b83a3ba0-249e-4c39-bbf0-cb005413f7d2](selected/card-b83a3ba0-249e-4c39-bbf0-cb005413f7d2.md)
- [card-b95f704d-96b9-437e-8c49-aba874139e12](selected/card-b95f704d-96b9-437e-8c49-aba874139e12.md)
- [card-b96399f9-c0ba-4507-be13-65cf716b7757](selected/card-b96399f9-c0ba-4507-be13-65cf716b7757.md)
- [card-b9df2cdf-397c-458d-89cf-911568737ffa](selected/card-b9df2cdf-397c-458d-89cf-911568737ffa.md)
- [card-baff00b8-b109-4e31-942b-38aeb1e45ab2](selected/card-baff00b8-b109-4e31-942b-38aeb1e45ab2.md)
- [card-bb329a5c-b9f9-4973-a53f-090024146325](selected/card-bb329a5c-b9f9-4973-a53f-090024146325.md)
- [card-bc71ebf6-2056-41f7-be35-b2e5c34afa99](selected/card-bc71ebf6-2056-41f7-be35-b2e5c34afa99.md)
- [card-bcc6eece-75ea-494c-b33a-d4477d504e0b](selected/card-bcc6eece-75ea-494c-b33a-d4477d504e0b.md)
- [card-bd7867f4-4f58-49c2-9c24-a124dfdb506d](selected/card-bd7867f4-4f58-49c2-9c24-a124dfdb506d.md)
- [card-bda83ef4-e345-495d-878c-4da171f997ba](selected/card-bda83ef4-e345-495d-878c-4da171f997ba.md)
- [card-bddf8f4a-3149-4dd6-a9e5-7747e7e45a1c](selected/card-bddf8f4a-3149-4dd6-a9e5-7747e7e45a1c.md)
- [card-bdf80a55-b524-4d17-9be8-a0005403a0e7](selected/card-bdf80a55-b524-4d17-9be8-a0005403a0e7.md)
- [card-be2b9c6d-4ecb-49ec-b276-4aa93c5dfc00](selected/card-be2b9c6d-4ecb-49ec-b276-4aa93c5dfc00.md)
- [card-bf1341dd-41a3-49f6-87ec-63170dde4324](selected/card-bf1341dd-41a3-49f6-87ec-63170dde4324.md)
- [card-bf5765e0-def0-4ddf-9cd7-083feae71660](selected/card-bf5765e0-def0-4ddf-9cd7-083feae71660.md)
- [card-c04197ad-d2f3-499f-b863-bed0c869519c](selected/card-c04197ad-d2f3-499f-b863-bed0c869519c.md)
- [card-c0adbddc-b070-4c5f-afe0-0474c72a9251](selected/card-c0adbddc-b070-4c5f-afe0-0474c72a9251.md)
- [card-c0ce7d5a-68fd-41f3-b5ba-a1a178cee9ec](selected/card-c0ce7d5a-68fd-41f3-b5ba-a1a178cee9ec.md)
- [card-c0d8fef4-65f4-4769-982d-b397d2b7e977](selected/card-c0d8fef4-65f4-4769-982d-b397d2b7e977.md)
- [card-c112852f-61d5-4b94-b864-c7d0b5333b29](selected/card-c112852f-61d5-4b94-b864-c7d0b5333b29.md)
- [card-c14ac951-329d-452b-be75-5c72166cd9c7](selected/card-c14ac951-329d-452b-be75-5c72166cd9c7.md)
- [card-c14bcef2-6d49-4430-86d0-e5a87ba442d9](selected/card-c14bcef2-6d49-4430-86d0-e5a87ba442d9.md)
- [card-c1cbbda0-e02b-4b9c-8669-ea87ca629520](selected/card-c1cbbda0-e02b-4b9c-8669-ea87ca629520.md)
- [card-c1d6cce8-085f-42cb-8b0c-b6fbbf88b16a](selected/card-c1d6cce8-085f-42cb-8b0c-b6fbbf88b16a.md)
- [card-c207aaee-0b67-4520-ad02-2c289228be2a](selected/card-c207aaee-0b67-4520-ad02-2c289228be2a.md)
- [card-c259e16f-2a44-4552-8678-815f757a02e8](selected/card-c259e16f-2a44-4552-8678-815f757a02e8.md)
- [card-c39e5fb0-6de3-4105-ad3c-0ecb8951a1d5](selected/card-c39e5fb0-6de3-4105-ad3c-0ecb8951a1d5.md)
- [card-c3c25a2c-f71c-4cb7-9117-0bcda9248bfd](selected/card-c3c25a2c-f71c-4cb7-9117-0bcda9248bfd.md)
- [card-c3dfa1e2-6785-49a0-a194-fb842a8eb63c](selected/card-c3dfa1e2-6785-49a0-a194-fb842a8eb63c.md)
- [card-c420d9c8-dc54-46b8-bd22-39c21019c3d7](selected/card-c420d9c8-dc54-46b8-bd22-39c21019c3d7.md)
- [card-c4920e95-a6fc-4373-a0d6-244f51851364](selected/card-c4920e95-a6fc-4373-a0d6-244f51851364.md)
- [card-c5229c17-b7be-4b05-b683-f2277edc4849](selected/card-c5229c17-b7be-4b05-b683-f2277edc4849.md)
- [card-c56d2c5b-c3e3-4236-bc38-286e250aa4f7](selected/card-c56d2c5b-c3e3-4236-bc38-286e250aa4f7.md)
- [card-c5782f70-05c6-4df9-812d-7ecbe2dbaaff](selected/card-c5782f70-05c6-4df9-812d-7ecbe2dbaaff.md)
- [card-c5acf2a5-40f4-433d-a74d-1cb56c521464](selected/card-c5acf2a5-40f4-433d-a74d-1cb56c521464.md)
- [card-c5e817f9-a003-45b5-8e16-1746e6096166](selected/card-c5e817f9-a003-45b5-8e16-1746e6096166.md)
- [card-c62b5c22-e058-436f-9575-a01cb2112829](selected/card-c62b5c22-e058-436f-9575-a01cb2112829.md)
- [card-c640654c-487e-4a2c-aced-126ed835b78f](selected/card-c640654c-487e-4a2c-aced-126ed835b78f.md)
- [card-c6a3a882-a127-4590-93d7-679ef4313efe](selected/card-c6a3a882-a127-4590-93d7-679ef4313efe.md)
- [card-c6bdaf76-6a03-4695-9c4b-f040e73435af](selected/card-c6bdaf76-6a03-4695-9c4b-f040e73435af.md)
- [card-c77dc11e-d95d-4e7e-bb24-d971c179e9b0](selected/card-c77dc11e-d95d-4e7e-bb24-d971c179e9b0.md)
- [card-c7a15ca4-085f-4d92-8387-c3711c04c8fa](selected/card-c7a15ca4-085f-4d92-8387-c3711c04c8fa.md)
- [card-c7b044c3-3cfa-407e-bf20-2875e8e04b7b](selected/card-c7b044c3-3cfa-407e-bf20-2875e8e04b7b.md)
- [card-c7d8beb6-472c-4758-9876-e8cbf98f4f72](selected/card-c7d8beb6-472c-4758-9876-e8cbf98f4f72.md)
- [card-c85d824b-c190-4d04-ab99-918ad0e6516c](selected/card-c85d824b-c190-4d04-ab99-918ad0e6516c.md)
- [card-c87db803-3490-41bc-af7a-78f99bcd77c8](selected/card-c87db803-3490-41bc-af7a-78f99bcd77c8.md)
- [card-c8b9fa02-0a0c-4a87-9a00-3c1c7e2f4bfd](selected/card-c8b9fa02-0a0c-4a87-9a00-3c1c7e2f4bfd.md)
- [card-c8d95ca8-7d12-4072-aeaf-e20f248c7e39](selected/card-c8d95ca8-7d12-4072-aeaf-e20f248c7e39.md)
- [card-c924e240-02a0-46b5-b004-d5c42db277ec](selected/card-c924e240-02a0-46b5-b004-d5c42db277ec.md)
- [card-c9b82110-7dfd-4617-9399-9510be449043](selected/card-c9b82110-7dfd-4617-9399-9510be449043.md)
- [card-ca1144c2-49a3-49b4-9085-3094141769ea](selected/card-ca1144c2-49a3-49b4-9085-3094141769ea.md)
- [card-ca4b6689-04ee-4227-9bdc-cb5a9590c745](selected/card-ca4b6689-04ee-4227-9bdc-cb5a9590c745.md)
- [card-ca9f660b-e07d-4f42-a46e-abd0ca72510c](selected/card-ca9f660b-e07d-4f42-a46e-abd0ca72510c.md)
- [card-ca9f9017-c952-4e89-b284-02396e6be0af](selected/card-ca9f9017-c952-4e89-b284-02396e6be0af.md)
- [card-cae3ec72-436d-4086-9dcb-17b3d92ad5c4](selected/card-cae3ec72-436d-4086-9dcb-17b3d92ad5c4.md)
- [card-cb3dd50b-ce78-4727-b174-06f99fc5ec74](selected/card-cb3dd50b-ce78-4727-b174-06f99fc5ec74.md)
- [card-cb70a360-898e-443a-b053-38e35ea2baa2](selected/card-cb70a360-898e-443a-b053-38e35ea2baa2.md)
- [card-cbbe535b-12d6-4e6c-8b26-9220f06a1604](selected/card-cbbe535b-12d6-4e6c-8b26-9220f06a1604.md)
- [card-cbdbf18f-0180-4ade-a79e-1e644dd42d6f](selected/card-cbdbf18f-0180-4ade-a79e-1e644dd42d6f.md)
- [card-cc187110-1148-4090-bbb8-e205694a39f5](selected/card-cc187110-1148-4090-bbb8-e205694a39f5.md)
- [card-ccab4509-f189-4610-9597-547e7f6b0775](selected/card-ccab4509-f189-4610-9597-547e7f6b0775.md)
- [card-cce3dcc3-57bb-4b95-8b70-337c67bb3c4e](selected/card-cce3dcc3-57bb-4b95-8b70-337c67bb3c4e.md)
- [card-cce9bbff-82dc-4b2f-addd-d6715588de20](selected/card-cce9bbff-82dc-4b2f-addd-d6715588de20.md)
- [card-ccfb8b4d-651c-418a-aa19-cb23105b3f2f](selected/card-ccfb8b4d-651c-418a-aa19-cb23105b3f2f.md)
- [card-cd854e00-c9da-4593-8402-4bae637f5185](selected/card-cd854e00-c9da-4593-8402-4bae637f5185.md)
- [card-ce1866e9-28de-4bcc-9999-11958e6c13a6](selected/card-ce1866e9-28de-4bcc-9999-11958e6c13a6.md)
- [card-ceef2d5a-77ea-4e56-9806-fd1a2d5be400](selected/card-ceef2d5a-77ea-4e56-9806-fd1a2d5be400.md)
- [card-cef7396d-2168-4282-bf38-670ca9eebd91](selected/card-cef7396d-2168-4282-bf38-670ca9eebd91.md)
- [card-cf37426d-b0ad-42c3-81be-79701aa4e0cf](selected/card-cf37426d-b0ad-42c3-81be-79701aa4e0cf.md)
- [card-cff7499a-44b0-4a2a-b96c-ed2cafb1a90d](selected/card-cff7499a-44b0-4a2a-b96c-ed2cafb1a90d.md)
- [card-d00ade82-caab-43c6-9756-6e9e6edfc519](selected/card-d00ade82-caab-43c6-9756-6e9e6edfc519.md)
- [card-d0259f7d-9bd7-4722-8fb9-439768308516](selected/card-d0259f7d-9bd7-4722-8fb9-439768308516.md)
- [card-d09402cb-cf64-493e-a82d-244b31700710](selected/card-d09402cb-cf64-493e-a82d-244b31700710.md)
- [card-d0be5969-0442-4557-a5fc-bee56e1835c2](selected/card-d0be5969-0442-4557-a5fc-bee56e1835c2.md)
- [card-d12e5ce0-5705-4c35-9a93-b883db52c80c](selected/card-d12e5ce0-5705-4c35-9a93-b883db52c80c.md)
- [card-d1a60f44-7696-49ee-91fb-cab5b3102962](selected/card-d1a60f44-7696-49ee-91fb-cab5b3102962.md)
- [card-d211c03a-03cd-40c5-b7c8-ada352fd01a6](selected/card-d211c03a-03cd-40c5-b7c8-ada352fd01a6.md)
- [card-d30d8968-ec24-4155-97e2-28efd52c8810](selected/card-d30d8968-ec24-4155-97e2-28efd52c8810.md)
- [card-d33c3fbb-8306-4c2d-b0dd-88f12639da94](selected/card-d33c3fbb-8306-4c2d-b0dd-88f12639da94.md)
- [card-d38937a6-ab1c-4de8-a278-d81a6ce0d921](selected/card-d38937a6-ab1c-4de8-a278-d81a6ce0d921.md)
- [card-d39b9f64-dc9b-413f-8d05-e21ef46d6756](selected/card-d39b9f64-dc9b-413f-8d05-e21ef46d6756.md)
- [card-d3a0b660-358c-41bd-9cd2-41fbf3491b1a](selected/card-d3a0b660-358c-41bd-9cd2-41fbf3491b1a.md)
- [card-d403d1f3-5a92-4f4c-aff2-cff6a0b3b1ec](selected/card-d403d1f3-5a92-4f4c-aff2-cff6a0b3b1ec.md)
- [card-d412b175-2365-4b2c-a8f5-3e4e9d06280d](selected/card-d412b175-2365-4b2c-a8f5-3e4e9d06280d.md)
- [card-d4d65797-2b92-4265-9169-133120c86c7f](selected/card-d4d65797-2b92-4265-9169-133120c86c7f.md)
- [card-d51831b1-7394-456e-a1de-6787a59f5932](selected/card-d51831b1-7394-456e-a1de-6787a59f5932.md)
- [card-d521a329-a53a-4962-810a-2abed80df260](selected/card-d521a329-a53a-4962-810a-2abed80df260.md)
- [card-d5d91377-fd66-4dbe-a092-07f2ea379ca7](selected/card-d5d91377-fd66-4dbe-a092-07f2ea379ca7.md)
- [card-d64b0848-0193-4025-ba62-63ecd8fb9f50](selected/card-d64b0848-0193-4025-ba62-63ecd8fb9f50.md)
- [card-d683d985-9888-4d21-8b5f-69e69ce4a03b](selected/card-d683d985-9888-4d21-8b5f-69e69ce4a03b.md)
- [card-d6c46906-1339-4440-8cd0-2bb9890d4975](selected/card-d6c46906-1339-4440-8cd0-2bb9890d4975.md)
- [card-d740dbd9-8e90-4121-8d53-c6ddf5178d58](selected/card-d740dbd9-8e90-4121-8d53-c6ddf5178d58.md)
- [card-d75b9c82-1b49-4c3e-a1b5-aeef57d6644b](selected/card-d75b9c82-1b49-4c3e-a1b5-aeef57d6644b.md)
- [card-d8239a86-7184-4005-ba1e-2dddcd756c47](selected/card-d8239a86-7184-4005-ba1e-2dddcd756c47.md)
- [card-d8cfa20a-343e-4661-9f5a-a8265f6917a8](selected/card-d8cfa20a-343e-4661-9f5a-a8265f6917a8.md)
- [card-d90af00a-d322-4265-9954-7b1e80702e18](selected/card-d90af00a-d322-4265-9954-7b1e80702e18.md)
- [card-d91b3c6f-f8a1-4859-90ca-22cd79517552](selected/card-d91b3c6f-f8a1-4859-90ca-22cd79517552.md)
- [card-d92714c0-4e22-47f9-a4d4-405894e734d0](selected/card-d92714c0-4e22-47f9-a4d4-405894e734d0.md)
- [card-d98b4250-3492-4864-9c4c-42db09b3ccd4](selected/card-d98b4250-3492-4864-9c4c-42db09b3ccd4.md)
- [card-da3e7d3d-2ca0-40c3-9602-fca37c92f507](selected/card-da3e7d3d-2ca0-40c3-9602-fca37c92f507.md)
- [card-dab520d0-20b4-4273-ba6b-eb07f85ea433](selected/card-dab520d0-20b4-4273-ba6b-eb07f85ea433.md)
- [card-dade5835-ccaf-45e3-b9a3-46017e0384b3](selected/card-dade5835-ccaf-45e3-b9a3-46017e0384b3.md)
- [card-db1ea6e0-4076-49dd-92f7-7e6d7eb65a27](selected/card-db1ea6e0-4076-49dd-92f7-7e6d7eb65a27.md)
- [card-db432387-58d3-4473-9442-b5b586dbea38](selected/card-db432387-58d3-4473-9442-b5b586dbea38.md)
- [card-db655c5a-06f6-42bc-8180-d9ca1c1d939a](selected/card-db655c5a-06f6-42bc-8180-d9ca1c1d939a.md)
- [card-db8d8643-3d0b-4f20-bf53-f4cd26a0e8df](selected/card-db8d8643-3d0b-4f20-bf53-f4cd26a0e8df.md)
- [card-dbcbdf37-c40f-4068-b4a7-a849cab1056c](selected/card-dbcbdf37-c40f-4068-b4a7-a849cab1056c.md)
- [card-dbe792f9-22be-4972-b418-99a6190c4421](selected/card-dbe792f9-22be-4972-b418-99a6190c4421.md)
- [card-dc857129-533c-41d1-8e8b-1c0443030d69](selected/card-dc857129-533c-41d1-8e8b-1c0443030d69.md)
- [card-dcb9c2a7-ae54-4ddc-a567-640bf4bf4366](selected/card-dcb9c2a7-ae54-4ddc-a567-640bf4bf4366.md)
- [card-dd9a6f6b-f9b7-4292-bc80-b7da326de032](selected/card-dd9a6f6b-f9b7-4292-bc80-b7da326de032.md)
- [card-de1ae205-ca5b-4d26-8194-ca85f1406e53](selected/card-de1ae205-ca5b-4d26-8194-ca85f1406e53.md)
- [card-de2440de-e948-4811-903c-0bbe376ff64d](selected/card-de2440de-e948-4811-903c-0bbe376ff64d.md)
- [card-decfde5e-ea53-4b15-8f69-51da7ef39d15](selected/card-decfde5e-ea53-4b15-8f69-51da7ef39d15.md)
- [card-df130616-8efe-42ed-a7f0-b58bef3f11c4](selected/card-df130616-8efe-42ed-a7f0-b58bef3f11c4.md)
- [card-df317532-7d36-40fd-938f-e972749c8792](selected/card-df317532-7d36-40fd-938f-e972749c8792.md)
- [card-dffde884-15bc-4985-90e2-a0888ef4cb48](selected/card-dffde884-15bc-4985-90e2-a0888ef4cb48.md)
- [card-e0aa6ce0-ca31-433b-ac6c-32b8675cdb71](selected/card-e0aa6ce0-ca31-433b-ac6c-32b8675cdb71.md)
- [card-e0c00a74-bdf8-4fee-8042-42c5878e9e3c](selected/card-e0c00a74-bdf8-4fee-8042-42c5878e9e3c.md)
- [card-e11966cd-2ee3-4df4-b099-abf42dcdf0db](selected/card-e11966cd-2ee3-4df4-b099-abf42dcdf0db.md)
- [card-e15504a7-2b67-4185-b916-172145f10b19](selected/card-e15504a7-2b67-4185-b916-172145f10b19.md)
- [card-e1a2bd31-b800-47cd-8866-1b849a601b09](selected/card-e1a2bd31-b800-47cd-8866-1b849a601b09.md)
- [card-e3559565-0512-4525-addb-bf27903bcd13](selected/card-e3559565-0512-4525-addb-bf27903bcd13.md)
- [card-e3eb6f90-ccfc-41e7-bff6-0b378226bc7e](selected/card-e3eb6f90-ccfc-41e7-bff6-0b378226bc7e.md)
- [card-e4125377-34c0-4b54-bdf8-4e88f5d24565](selected/card-e4125377-34c0-4b54-bdf8-4e88f5d24565.md)
- [card-e477abb9-9b99-48a8-8c09-07b120b72540](selected/card-e477abb9-9b99-48a8-8c09-07b120b72540.md)
- [card-e48891e3-30a2-4fc8-a858-cec33c6e4ab5](selected/card-e48891e3-30a2-4fc8-a858-cec33c6e4ab5.md)
- [card-e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c](selected/card-e4bcd4ea-e7cd-4471-8f3b-18bb51d3d70c.md)
- [card-e5e8fce4-c97a-4ae4-9583-003c565e3bd6](selected/card-e5e8fce4-c97a-4ae4-9583-003c565e3bd6.md)
- [card-e670d1c9-5e28-4df8-aad9-d08d19dc74e9](selected/card-e670d1c9-5e28-4df8-aad9-d08d19dc74e9.md)
- [card-e7aee670-e6ac-4b3a-b3d1-7b7013db8f3d](selected/card-e7aee670-e6ac-4b3a-b3d1-7b7013db8f3d.md)
- [card-e7c67480-1816-4071-9eab-a1d1b535a344](selected/card-e7c67480-1816-4071-9eab-a1d1b535a344.md)
- [card-e80772e2-8623-4094-81a2-70828b2b151c](selected/card-e80772e2-8623-4094-81a2-70828b2b151c.md)
- [card-e921839f-9d91-41a9-bc89-016af3c757aa](selected/card-e921839f-9d91-41a9-bc89-016af3c757aa.md)
- [card-e996cd67-739c-40f4-b276-0042acf26c71](selected/card-e996cd67-739c-40f4-b276-0042acf26c71.md)
- [card-e9b6a394-691c-425a-9307-76d8edc7375e](selected/card-e9b6a394-691c-425a-9307-76d8edc7375e.md)
- [card-ea5103f5-27e0-4eb1-902c-7f34652d6bf3](selected/card-ea5103f5-27e0-4eb1-902c-7f34652d6bf3.md)
- [card-eae87919-6322-4bd2-ae9c-b1ce25d686da](selected/card-eae87919-6322-4bd2-ae9c-b1ce25d686da.md)
- [card-eb03f6c1-c94f-4f09-b2e9-a55ce5533653](selected/card-eb03f6c1-c94f-4f09-b2e9-a55ce5533653.md)
- [card-eb2524ae-899a-4f91-9feb-0716cf689db3](selected/card-eb2524ae-899a-4f91-9feb-0716cf689db3.md)
- [card-eba7ef08-f444-4d23-92b8-29d2ac08b156](selected/card-eba7ef08-f444-4d23-92b8-29d2ac08b156.md)
- [card-ebd2d760-5ad8-4027-b124-171822f3edfe](selected/card-ebd2d760-5ad8-4027-b124-171822f3edfe.md)
- [card-ec1f6188-2516-46ac-8a03-7b7285b23a62](selected/card-ec1f6188-2516-46ac-8a03-7b7285b23a62.md)
- [card-ec3d4466-547c-4e02-b1b5-a156ec4637e9](selected/card-ec3d4466-547c-4e02-b1b5-a156ec4637e9.md)
- [card-ecd49d85-9c8c-4cc9-9a83-072ecd433677](selected/card-ecd49d85-9c8c-4cc9-9a83-072ecd433677.md)
- [card-ed06e421-480c-40c8-8c3e-1e466e5327b2](selected/card-ed06e421-480c-40c8-8c3e-1e466e5327b2.md)
- [card-ed1e5d24-c8a8-48fe-a88f-1003ad432477](selected/card-ed1e5d24-c8a8-48fe-a88f-1003ad432477.md)
- [card-ed7bdb3e-5c51-4547-9266-76a791e0b2b0](selected/card-ed7bdb3e-5c51-4547-9266-76a791e0b2b0.md)
- [card-eda16b31-33db-4ad2-901a-80fbe6273733](selected/card-eda16b31-33db-4ad2-901a-80fbe6273733.md)
- [card-edad60c6-80de-4033-af1b-a703ac332983](selected/card-edad60c6-80de-4033-af1b-a703ac332983.md)
- [card-edd531b9-f615-4399-8c8c-1c5e18c4acbf](selected/card-edd531b9-f615-4399-8c8c-1c5e18c4acbf.md)
- [card-edd8d1e8-be43-4c38-bb3a-83081fbaf0b5](selected/card-edd8d1e8-be43-4c38-bb3a-83081fbaf0b5.md)
- [card-ee1db746-f5c1-4dce-82eb-24b273cc9507](selected/card-ee1db746-f5c1-4dce-82eb-24b273cc9507.md)
- [card-ee302659-59ed-4eef-babe-451b9ccf7f14](selected/card-ee302659-59ed-4eef-babe-451b9ccf7f14.md)
- [card-ee6099b0-fb1f-42f1-b862-7708c6e36d05](selected/card-ee6099b0-fb1f-42f1-b862-7708c6e36d05.md)
- [card-ef0f06f1-3991-4897-bf62-d4cab7ec79a0](selected/card-ef0f06f1-3991-4897-bf62-d4cab7ec79a0.md)
- [card-ef100544-3e6d-4661-a1d1-8b02e58c059c](selected/card-ef100544-3e6d-4661-a1d1-8b02e58c059c.md)
- [card-ef693b9f-11e3-49bf-8387-b8f480b9007a](selected/card-ef693b9f-11e3-49bf-8387-b8f480b9007a.md)
- [card-ef86f861-1fdf-4be0-9497-8adc064af3de](selected/card-ef86f861-1fdf-4be0-9497-8adc064af3de.md)
- [card-ef8d9c3a-5860-45bf-8205-14e2df9a6fc8](selected/card-ef8d9c3a-5860-45bf-8205-14e2df9a6fc8.md)
- [card-efe9c3e0-7315-408e-9903-9d25a681039b](selected/card-efe9c3e0-7315-408e-9903-9d25a681039b.md)
- [card-f0587c55-06c1-4930-a62e-668f37464ce9](selected/card-f0587c55-06c1-4930-a62e-668f37464ce9.md)
- [card-f1266a1b-bae6-4ded-b4d5-7586a5b6c5d0](selected/card-f1266a1b-bae6-4ded-b4d5-7586a5b6c5d0.md)
- [card-f161111d-9747-47b3-bb10-3c8bded32e21](selected/card-f161111d-9747-47b3-bb10-3c8bded32e21.md)
- [card-f1750962-a87c-49f6-b731-02ae971ac6ea](selected/card-f1750962-a87c-49f6-b731-02ae971ac6ea.md)
- [card-f1c2dbe2-fbe0-4058-bdf1-91d1b1832786](selected/card-f1c2dbe2-fbe0-4058-bdf1-91d1b1832786.md)
- [card-f25351e3-539b-4bbc-b92d-6480acf4d722](selected/card-f25351e3-539b-4bbc-b92d-6480acf4d722.md)
- [card-f3c5978a-70fa-431f-933b-b954bd0db0ea](selected/card-f3c5978a-70fa-431f-933b-b954bd0db0ea.md)
- [card-f3e213a4-ba5a-468a-93b3-c0a34e1bd725](selected/card-f3e213a4-ba5a-468a-93b3-c0a34e1bd725.md)
- [card-f3e8dc56-2810-474e-a6a7-9c3555f94ae9](selected/card-f3e8dc56-2810-474e-a6a7-9c3555f94ae9.md)
- [card-f4819061-b0b5-48ab-af7b-6525c3d2eab7](selected/card-f4819061-b0b5-48ab-af7b-6525c3d2eab7.md)
- [card-f48f2a9b-4ba5-4984-8180-3950889bba65](selected/card-f48f2a9b-4ba5-4984-8180-3950889bba65.md)
- [card-f4bdc551-c2eb-4a34-a3e3-b4a017c925af](selected/card-f4bdc551-c2eb-4a34-a3e3-b4a017c925af.md)
- [card-f4e32fc1-1b8d-441e-8e76-71f19f98e925](selected/card-f4e32fc1-1b8d-441e-8e76-71f19f98e925.md)
- [card-f4f751c0-02dc-45a2-a4b0-980592509944](selected/card-f4f751c0-02dc-45a2-a4b0-980592509944.md)
- [card-f5f4dd28-f4ae-4d39-b9b8-6ebfd63c93fe](selected/card-f5f4dd28-f4ae-4d39-b9b8-6ebfd63c93fe.md)
- [card-f6bd2902-7f8b-419e-bbc7-bcab0c1b7e01](selected/card-f6bd2902-7f8b-419e-bbc7-bcab0c1b7e01.md)
- [card-f70e72e1-9abe-485b-9fea-e8b35352f5b3](selected/card-f70e72e1-9abe-485b-9fea-e8b35352f5b3.md)
- [card-f73979bb-91a5-4388-b70b-0cd7a4e14291](selected/card-f73979bb-91a5-4388-b70b-0cd7a4e14291.md)
- [card-f759d112-76db-4091-a22b-b9f19ab6fa5f](selected/card-f759d112-76db-4091-a22b-b9f19ab6fa5f.md)
- [card-f825c98f-a327-440b-8c0d-ebe02e23bfb7](selected/card-f825c98f-a327-440b-8c0d-ebe02e23bfb7.md)
- [card-f97fd068-b83a-4621-bf8c-cc96e880ce90](selected/card-f97fd068-b83a-4621-bf8c-cc96e880ce90.md)
- [card-fa43077b-5d8b-4fb1-8dda-2a9185e6715e](selected/card-fa43077b-5d8b-4fb1-8dda-2a9185e6715e.md)
- [card-fb773114-6161-46a3-ab30-1853958fbcb0](selected/card-fb773114-6161-46a3-ab30-1853958fbcb0.md)
- [card-fbf9f8c5-849f-45d5-8129-5fc683c21a04](selected/card-fbf9f8c5-849f-45d5-8129-5fc683c21a04.md)
- [card-fc148e1e-dff0-448e-9f16-625341754356](selected/card-fc148e1e-dff0-448e-9f16-625341754356.md)
- [card-fc467fe5-85ab-4c95-8d21-49096778b107](selected/card-fc467fe5-85ab-4c95-8d21-49096778b107.md)
- [card-fc9ec820-4245-4a96-b009-5308a818ca58](selected/card-fc9ec820-4245-4a96-b009-5308a818ca58.md)
- [card-fd45063f-c83c-431c-9104-f139c497ec0d](selected/card-fd45063f-c83c-431c-9104-f139c497ec0d.md)
- [card-fd50d76c-7654-47b9-a5b6-d075874e4357](selected/card-fd50d76c-7654-47b9-a5b6-d075874e4357.md)
- [card-fd547632-a29a-4dad-a9da-155882391815](selected/card-fd547632-a29a-4dad-a9da-155882391815.md)
- [card-fd74f8eb-0253-42dd-8277-186d4934da38](selected/card-fd74f8eb-0253-42dd-8277-186d4934da38.md)
- [card-fdd46004-eaba-4024-8687-39b23dc6a58c](selected/card-fdd46004-eaba-4024-8687-39b23dc6a58c.md)
- [card-fe7bf8ca-88ae-4c6d-8d71-ef170a87c0d0](selected/card-fe7bf8ca-88ae-4c6d-8d71-ef170a87c0d0.md)
- [card-fe9f6825-597b-4d80-ab7c-f4ee4e824b6f](selected/card-fe9f6825-597b-4d80-ab7c-f4ee4e824b6f.md)
- [card-fedbd40b-e3a5-449c-a8a3-b42e9da191a9](selected/card-fedbd40b-e3a5-449c-a8a3-b42e9da191a9.md)
- [card-fef9425d-82d5-470b-9cbc-8c03a001099e](selected/card-fef9425d-82d5-470b-9cbc-8c03a001099e.md)
- [card-ff0ca1a4-da67-407c-a5c0-998a35eb7d8d](selected/card-ff0ca1a4-da67-407c-a5c0-998a35eb7d8d.md)
- [deck-01](selected/deck-01.md)
- [deck-02](selected/deck-02.md)
- [deck-03](selected/deck-03.md)
- [deck-04](selected/deck-04.md)
- [deck-05](selected/deck-05.md)
- [deck-06](selected/deck-06.md)
- [deck-07](selected/deck-07.md)
- [deck-08](selected/deck-08.md)
- [deck-09](selected/deck-09.md)
- [deck-10](selected/deck-10.md)
- [deck-11](selected/deck-11.md)
- [deck-12](selected/deck-12.md)
- [deck-13](selected/deck-13.md)
- [deck-14](selected/deck-14.md)
- [deck-15](selected/deck-15.md)
- [deck-16](selected/deck-16.md)
- [deck-17](selected/deck-17.md)
- [deck-18](selected/deck-18.md)
- [deck-19](selected/deck-19.md)
- [deck-20](selected/deck-20.md)
- [mechanic-combat-life-damage-and-counters](selected/mechanic-combat-life-damage-and-counters.md)
- [mechanic-continuous-replacement-and-prohibition](selected/mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-costs-permissions-and-mana](selected/mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](selected/mechanic-definitions-and-characteristics.md)
- [mechanic-generated-copy-faces-and-outside](selected/mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](selected/mechanic-triggers-activation-and-linkage.md)
- [mechanic-turn-control-random-and-game-end](selected/mechanic-turn-control-random-and-game-end.md)
- [mechanic-zones-library-and-decisions](selected/mechanic-zones-library-and-decisions.md)
- [object-079c46cc-feb0-4998-8593-c8b739afdb82](selected/object-079c46cc-feb0-4998-8593-c8b739afdb82.md)
- [object-0e3afe6f-c2a1-4a06-b7f7-5bcbf57c3d2c](selected/object-0e3afe6f-c2a1-4a06-b7f7-5bcbf57c3d2c.md)
- [object-0eb3cd4b-c34e-448c-a9ab-e7b0b4524833](selected/object-0eb3cd4b-c34e-448c-a9ab-e7b0b4524833.md)
- [object-1b9ccdd7-4935-45e2-bb16-b09870dd965d](selected/object-1b9ccdd7-4935-45e2-bb16-b09870dd965d.md)
- [object-1c68ec5e-2ffa-48b7-b369-4b6148d9dce4](selected/object-1c68ec5e-2ffa-48b7-b369-4b6148d9dce4.md)
- [object-1ee82580-9d1d-4908-8d58-99f7781b08f4](selected/object-1ee82580-9d1d-4908-8d58-99f7781b08f4.md)
- [object-26457778-9e7e-4de8-b5a9-78990b1fca13](selected/object-26457778-9e7e-4de8-b5a9-78990b1fca13.md)
- [object-26a623a1-60c9-47e3-af96-616e29551865](selected/object-26a623a1-60c9-47e3-af96-616e29551865.md)
- [object-2c80aa40-e38f-4a57-9efb-30d90c59b66b](selected/object-2c80aa40-e38f-4a57-9efb-30d90c59b66b.md)
- [object-30d0398c-bf5a-4b30-936f-afdb5a109b4b](selected/object-30d0398c-bf5a-4b30-936f-afdb5a109b4b.md)
- [object-36b61021-72f0-4c22-a41d-9b2f093d7ca8](selected/object-36b61021-72f0-4c22-a41d-9b2f093d7ca8.md)
- [object-37ad0793-3b77-4da5-a9b3-9186204c627b](selected/object-37ad0793-3b77-4da5-a9b3-9186204c627b.md)
- [object-396a7698-cfbf-4655-b0d0-b1265f4093a9](selected/object-396a7698-cfbf-4655-b0d0-b1265f4093a9.md)
- [object-3989308a-4c0f-493a-b38f-cb4f5019dfe7](selected/object-3989308a-4c0f-493a-b38f-cb4f5019dfe7.md)
- [object-399bc553-11f7-413c-83c5-4b022fc6b3de](selected/object-399bc553-11f7-413c-83c5-4b022fc6b3de.md)
- [object-3aaf906a-e749-4e86-ac79-97650b92f271](selected/object-3aaf906a-e749-4e86-ac79-97650b92f271.md)
- [object-3c549374-6c37-42e0-8d88-a8555d46732d](selected/object-3c549374-6c37-42e0-8d88-a8555d46732d.md)
- [object-3e8443aa-7c50-4776-8e8c-eea82c7da0f1](selected/object-3e8443aa-7c50-4776-8e8c-eea82c7da0f1.md)
- [object-40c64f08-ab2f-4933-8e0e-d1a1c729008f](selected/object-40c64f08-ab2f-4933-8e0e-d1a1c729008f.md)
- [object-4465eff4-5851-4721-a248-866c686c2ab8](selected/object-4465eff4-5851-4721-a248-866c686c2ab8.md)
- [object-48e9147e-59f7-4693-83d7-7f514be871bc](selected/object-48e9147e-59f7-4693-83d7-7f514be871bc.md)
- [object-496e1083-c792-40a4-adf4-fec1d559cd5e](selected/object-496e1083-c792-40a4-adf4-fec1d559cd5e.md)
- [object-53c0975a-a240-4889-a7cb-8bca6dfe5a1b](selected/object-53c0975a-a240-4889-a7cb-8bca6dfe5a1b.md)
- [object-58a1e3c9-a718-4413-b14e-d8d6257567bf](selected/object-58a1e3c9-a718-4413-b14e-d8d6257567bf.md)
- [object-5a083e51-d23c-4670-b046-60771a9b518e](selected/object-5a083e51-d23c-4670-b046-60771a9b518e.md)
- [object-5ae6251d-cef9-4fb7-bdcd-e870a062f042](selected/object-5ae6251d-cef9-4fb7-bdcd-e870a062f042.md)
- [object-5c446a7f-0301-4343-b0df-146cf2db605b](selected/object-5c446a7f-0301-4343-b0df-146cf2db605b.md)
- [object-5e3f41f7-9b42-437a-a9f9-f09250b083db](selected/object-5e3f41f7-9b42-437a-a9f9-f09250b083db.md)
- [object-620159f8-eb7f-4756-a136-8ad9728adbad](selected/object-620159f8-eb7f-4756-a136-8ad9728adbad.md)
- [object-67f21c0c-2083-4eda-9dc3-cc8aee42289f](selected/object-67f21c0c-2083-4eda-9dc3-cc8aee42289f.md)
- [object-6c1bb10e-b083-4978-ab0a-6f6a6b5bcf2c](selected/object-6c1bb10e-b083-4978-ab0a-6f6a6b5bcf2c.md)
- [object-7217090a-e420-4c17-ad47-f92cc3ae9190](selected/object-7217090a-e420-4c17-ad47-f92cc3ae9190.md)
- [object-73d60ab9-1c38-4592-a5b5-ab84788bcc84](selected/object-73d60ab9-1c38-4592-a5b5-ab84788bcc84.md)
- [object-7705873e-6fe6-4b25-965d-5f3df1680f66](selected/object-7705873e-6fe6-4b25-965d-5f3df1680f66.md)
- [object-7c0b6b53-4ddb-4bb5-8a26-0041b2006d3f](selected/object-7c0b6b53-4ddb-4bb5-8a26-0041b2006d3f.md)
- [object-7c934091-1bc7-4458-acef-fdac62ec3df1](selected/object-7c934091-1bc7-4458-acef-fdac62ec3df1.md)
- [object-8556740e-653e-4866-9e57-5e8da844113f](selected/object-8556740e-653e-4866-9e57-5e8da844113f.md)
- [object-88c78601-87f0-45e7-b2e0-e7ffcfb1cb70](selected/object-88c78601-87f0-45e7-b2e0-e7ffcfb1cb70.md)
- [object-8a1e5d1e-1fea-4b8a-b1b7-09c248e9bf50](selected/object-8a1e5d1e-1fea-4b8a-b1b7-09c248e9bf50.md)
- [object-8b6c301f-ccbc-47e3-a03c-dc9f397555c3](selected/object-8b6c301f-ccbc-47e3-a03c-dc9f397555c3.md)
- [object-8f92f8d7-ec89-426f-86dc-fbc259eb5559](selected/object-8f92f8d7-ec89-426f-86dc-fbc259eb5559.md)
- [object-91da73fe-d028-43d7-bf75-f7ef30b45664](selected/object-91da73fe-d028-43d7-bf75-f7ef30b45664.md)
- [object-97af46cb-6209-4ae7-81cc-792894999937](selected/object-97af46cb-6209-4ae7-81cc-792894999937.md)
- [object-9859c54d-695b-4bb1-940e-cfd1c3301e89](selected/object-9859c54d-695b-4bb1-940e-cfd1c3301e89.md)
- [object-9f790267-5be9-41aa-be69-f87a8ce5a29e](selected/object-9f790267-5be9-41aa-be69-f87a8ce5a29e.md)
- [object-9fcff433-c6f7-44c6-8279-04625703cb3e](selected/object-9fcff433-c6f7-44c6-8279-04625703cb3e.md)
- [object-a1c2af93-83c0-4974-b4db-abf95981d4e3](selected/object-a1c2af93-83c0-4974-b4db-abf95981d4e3.md)
- [object-a4dafac0-69cd-4e80-a6b9-ed334eee8afc](selected/object-a4dafac0-69cd-4e80-a6b9-ed334eee8afc.md)
- [object-a6a09b69-dd86-4fda-8971-b77a2a4abddb](selected/object-a6a09b69-dd86-4fda-8971-b77a2a4abddb.md)
- [object-acdaf04d-19ef-4132-a3b6-5a99f0b5165f](selected/object-acdaf04d-19ef-4132-a3b6-5a99f0b5165f.md)
- [object-b6ca7bd1-d72e-4260-8b52-997ee1377279](selected/object-b6ca7bd1-d72e-4260-8b52-997ee1377279.md)
- [object-bdb03306-355c-41e5-96bc-f60483e59b2a](selected/object-bdb03306-355c-41e5-96bc-f60483e59b2a.md)
- [object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2](selected/object-bfa57f61-3811-43da-b73e-90e3e5b0b2c2.md)
- [object-c050f054-1ccf-4819-bc30-a928aed60c56](selected/object-c050f054-1ccf-4819-bc30-a928aed60c56.md)
- [object-d226cc59-1991-4888-8912-2d1438bb99ee](selected/object-d226cc59-1991-4888-8912-2d1438bb99ee.md)
- [object-d2ea2605-0ca0-4782-851d-e706bd0114e4](selected/object-d2ea2605-0ca0-4782-851d-e706bd0114e4.md)
- [object-dac8a765-6845-4b57-bb79-4ec463436f92](selected/object-dac8a765-6845-4b57-bb79-4ec463436f92.md)
- [object-dc4e2134-f0c2-49aa-9ea3-ebf83af1445c](selected/object-dc4e2134-f0c2-49aa-9ea3-ebf83af1445c.md)
- [object-ddc8c973-c31e-463f-be45-f3fa7d632362](selected/object-ddc8c973-c31e-463f-be45-f3fa7d632362.md)
- [object-e63e34da-db53-4444-89f5-d4144b6deffc](selected/object-e63e34da-db53-4444-89f5-d4144b6deffc.md)
- [object-ea029c48-d26e-40b1-acef-2ec47fb61101](selected/object-ea029c48-d26e-40b1-acef-2ec47fb61101.md)
- [object-eac25f12-6459-438c-a09e-93e23d2cf80d](selected/object-eac25f12-6459-438c-a09e-93e23d2cf80d.md)
- [object-ec406831-a1d0-4e41-bd09-f76d0ba206ae](selected/object-ec406831-a1d0-4e41-bd09-f76d0ba206ae.md)
- [object-ee6f463c-5dd3-4a1d-8543-7f7cf7f27f48](selected/object-ee6f463c-5dd3-4a1d-8543-7f7cf7f27f48.md)
- [object-ee740c48-59cd-4fcc-b4a5-fe3dde1361d5](selected/object-ee740c48-59cd-4fcc-b4a5-fe3dde1361d5.md)
- [object-f4f184ef-f456-47d8-9012-095629a5ea4d](selected/object-f4f184ef-f456-47d8-9012-095629a5ea4d.md)
- [object-fe8478ec-2af9-472b-b104-a71521a3559f](selected/object-fe8478ec-2af9-472b-b104-a71521a3559f.md)
- [veil-implement-and-qualify-veil-of-summer](veil-implement-and-qualify-veil-of-summer.md)
<!-- C03 generated dependencies: end -->

The compiled and source catalogue audits agree on 241 of 745 selected
definitions after registering City of Traitors. City removes one missing
definition from each of 245 incomplete variants. The definition-complete
count remains 361 of 1,595. [Compiled roster audit](../../artifacts/a01-current-gaps-KeyT2p/city-gaps.json)

The shared land-play trigger tests verify City’s two colorless mana before
its sacrifice resolves in both seat orientations. They also distinguish
playing another land from playing City itself, an opponent’s land play,
and putting a land onto the battlefield through Flooded Strand. All three
City tests, 19 basic-land regressions, nine registration tests, and four
coverage-index tests passed. The historical P02B digest stayed fixed
after excluding City from its historical fixture. A follow-up passed all
four City tests, including deterministic replay through the sacrifice in
both seats and Blood Moon suppressing the land-play trigger while granting
red mana. [Rust tests](../../crates/mtg-runner/tests/city_of_traitors.rs)

Unmodified pinned Forge and XMage each passed four headless tests. Both
matched Rust on trigger count, mana produced in response, and sacrifice
outcome in both seats, with and without Blood Moon. The native runs cover
these two gameplay windows. Fetch entry, an opponent’s land play, and
playing City itself have Rust evidence. Whole-card review, live client
acceptance, and production admission remain open.
[Native runner](../../tools/city-of-traitors/run-native.sh) ·
[Comparison](../../artifacts/city-native-RqGJYe/comparison.log)

Guttersnipe uses the shared instant-or-sorcery cast trigger and damage
pipeline. Both seats verified that an opponent’s response does not create
another trigger and that the original trigger still deals two damage
after Guttersnipe is destroyed. Registration and coverage guards passed,
including the historical P02B digests. The compiled roster now covers
242 of 745 selected identities. The affected variant still needs
Fireblast, Fury, Lava Dart, and Price of Freedom. Native comparisons
and whole-card qualification remain open.
[Rust regression](../../crates/mtg-runner/tests/guttersnipe.rs) ·
[Compiled audit](../../artifacts/guttersnipe-integration-WuW2Zt/gaps.json)

Price of Freedom now uses the shared destruction, optional private search,
tapped entry, and draw paths. Both seats exercised legal opposing artifact
and basic land targets, rejection of a friendly target, private basic-only
selection, and declining the search. The caster draws after the search
decision. The compiled roster covers 243 of 745 selected identities, with
361 of 1,595 variants definition-complete. The affected variant still needs
Fireblast, Fury, and Lava Dart. Lesson subtype interactions, native
comparisons, replay evidence, and whole-card review remain open.
[Rust regression](../../crates/mtg-runner/tests/price_of_freedom.rs) ·
[Compiled audit](../../artifacts/price-of-freedom-JMb6UR/gaps.json)

Lava Dart now supports its ordinary red payment and flashback by
sacrificing a Mountain. Both seats verified the priority offer, rejection
without mutation for a wrong subtype or controller, sacrifice of a tapped
Volcanic Island, one damage per cast, exile after flashback, and replay of
the full sequence. The six Cabal Therapy regressions also passed.
The desktop and Generalist payment handlers compile with all workspace
targets and features. Their live behavior for this card and native
comparisons remain open. The compiled roster covers 244 of 745 selected
identities. The affected variant still needs Fireblast and Fury.
[Rust regression](../../crates/mtg-runner/tests/lava_dart.rs) ·
[Compiled audit](../../artifacts/lava-dart-integration-oFWxNg/gaps.json)

Fireblast now supports its normal mana payment and a single sacrifice
event for two distinct controlled Mountains. Both seats verified that a
tapped Volcanic Island can pay, while a duplicate, a short selection, a
wrong subtype, or an opposing Mountain leaves the state unchanged.
Both legal payment paths resolved for four damage. Fireblast and Lava
Dart regressions, catalogue checks, and workspace compilation with all
targets and features passed. The compiled audit shows 245 of 745
identities supported. Fury is the sole remaining definition gap for
variant `84bf1a4d75eb…`. Native, card-specific client and bot, and
whole-card validation remain open.
[Rust regression](../../crates/mtg-runner/tests/fireblast.rs) ·
[Compiled audit](../../artifacts/fireblast-integration-cypAQb/gaps.json)

The Fury dependency for divided entry damage now has a shared engine
path. An entry ability can request allocations before it goes on the
stack, then deal damage to all still-legal original creatures and
planeswalkers in one batch. The desktop and Generalist handle the new
prompt. A synthetic entry fixture tested both seats, rejection without
mutation, creature destruction, and loyalty loss. Five M09 spell-copy
regressions and all-feature workspace compilation passed. Fury still
needs evoke, registration, and its card-specific acceptance evidence.
The shared trigger also needs divided retargeting coverage for ability
copies. [Engine regression](../../crates/mtg-runner/tests/divided_entry_trigger.rs)

Fury now supports the normal creature cast and evoke by exiling a red
card from hand. Both seats verified the payment, both orders of the
damage and sacrifice triggers, damage after Fury leaves, and Torpor Orb
suppressing both triggers. The definition has double strike and both
printed creature subtypes. The Generalist and desktop can submit evoke
through the shared cast payment. All-feature workspace compilation,
four focused runner tests, nine registration checks, and four
source-index checks passed.

The compiled roster covers 246 of 745 selected identities. Fury made
variant `84bf1a4d75eb…` definition-complete. All 362 complete variants
passed development preflight with their full main decks and sideboards
in both deck slots. Native comparison, Fury-specific replay and live
client evidence, and independent whole-card review remain open.
[Rust regression](../../crates/mtg-runner/tests/fury.rs) ·
[Roster audit](../../artifacts/fury-integration-gVS8kv/gaps.json) ·
[Development preflight](../../artifacts/fury-integration-gVS8kv/preflight.json)

Fury’s strict replay follow-up covered eight scenarios across both seats.
They exercise normal casting, each ordering of the two evoke triggers,
and Torpor Orb suppression. Both test runs produced identical recordings,
and the standalone runner verified all eight. Replacing a recorded
allocation with a legal empty allocation caused a replay mismatch.
Native comparison, live client evidence, and independent whole-card
review remain open.
[Standalone verification](../../artifacts/fury-replay-sFieQy/standalone.log) ·
[Recording digests](../../artifacts/fury-replay-sFieQy/recordings.sha256)

The exact frozen Izzet list completed a seed-1 development match against
the existing frozen Hogaak Tempo list in each seat order. Hogaak won 2–0
in both. The standalone verifier accepted both recordings. The audit
matched both registered pools to the freeze and confirmed both seats’
post-board submissions in each match, including Izzet’s additions of
Fury, Fireblast, and Price of Freedom.

Izzet cast Guttersnipe in both games in each order. Fury, Fireblast,
and Lava Dart reached hand after sideboarding and were uncast. Price of
Freedom was boarded in and did not reach hand. This evidence covers one
development seed and its paired seats. Production admission and campaign
qualification remain open.
[Match log](../../artifacts/fury-variant-match-TSqP2K/match.log) ·
[Decision witnesses](../../artifacts/fury-variant-match-TSqP2K/witnesses.jsonl) ·
[Recording digests](../../artifacts/fury-variant-match-TSqP2K/matches.sha256)
