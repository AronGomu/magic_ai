# S02 concrete pool freeze — ready for parent review

For regeneration after runtime integration, see [the source reproducibility
correction](SOURCE_REPRO.md). Frozen data/schema are unchanged; historical source
bytes now verify from committed snapshots, separately from current runtime.

Current output: `data/selected-pool/frozen/`. This supersedes the initial proposal
and recovery proposal **for selected membership and matrix-review status only**;
all earlier artifacts, candidates, sources and failures remain intact. No source
CARD/mechanic ticket, global matrix/review, registration or engine was changed.

The concrete definition pool is **745 selected playable Oracle identities,
67 dependency objects, 1,595 exact main/sideboard variants**. Its complete
inventory matrix has **812 reviewed rows**, 1,294 acknowledged exact Oracle
paragraphs, 96 dependency edges and 36 faces. These are inventory/review counts,
not implemented/qualified card counts. The existing **65 selected bounded
reviews** retain their original scope and test evidence. Every row states
missing implementation/tests and future primitive/object ticket prerequisites.
C03/A01 can proceed without circularly waiting for whole-roster qualification.

## Contract and source-specific dispositions

The authority is `docs/GRILL_2026_11_14_rust_mtg/ANSWERS.md`:

- Round 1 accepted answer 1: “Card scope: top 20 archetypes, all observed variants;
  union of main decks and sideboards.”
- Shared understanding: “all observed variants in a declared dataset”.
- Shared understanding / Assumptions: “An observed card corpus is bounded by its
  named source and access coverage, not every event worldwide.”

“All observed variants” therefore means every qualifying observed variant of
the selected top-20 corpus, not every unproven candidate gathered while finding
those variants. Parent explicitly accepted the declared observed-corpus rule and
rejected a per-list historical HTTP-fetch-time requirement. The November 14 DOM
ranking/order/exact paths remain fixed; event dates are October 16–November 14,
and actual acquisitions through November 15 remain accurately recorded.

`dispositions.json` reviews **every one of the 4,778 observations**, preserving
source URL/hash, publisher label, original taxonomy/disposition, event/date/link,
platform, exact variant hash, proof witnesses, reason and expansion prerequisite:

| Disposition | Observations | Evidence/reason |
| --- | ---: | --- |
| Included, source verified | 2,365 | Exact captured ranked source-ID membership plus valid size, in-window event and known paper/MTGO legality |
| Included, joint exact-variant evidence | 13 | Top-20 membership witness and independent valid platform/event witness for identical normalized main **and** sideboard |
| Included, exact-variant corroboration | 1,288 | Exact payload equals a selected variant; does not establish this observation's own taxonomy/event/platform |
| Excluded, invalid published size | 1 | `https://www.mtggoldfish.com/deck/8016122` publishes 57 main / 14 side; no cards invented or repaired |
| Unresolved, outside selected subset | 1,111 | No complete eligible witness for this variant; retained with precise membership/platform prerequisites |

The joint witness review recovers **11 additional variants** beyond the previous
1,584. Their exact top-20 membership is evidenced by captured primary lists whose
own platform was unknown; byte-identical secondary observations provide known
MTGO, date, legalities and valid size. This combines facts about a **variant**,
not speculative event aliases or a broad card-content signature. It introduces
Blightsteel Colossus, Cave-In and Batterskull, with the captured 0/0 black
Phyrexian Germ. Their six additional paragraphs and characteristics received
explicit review and three exception notes.

All original 180 unknown-platform observations remain honest about their own
platform: 64 corroborate an eligible exact variant, 115 remain unresolved outside
the selected subset, and one is the excluded undersized list. The 16 individual
original-event/publisher groups are recorded in `platform_event_reviews` with
source links and needed organizer evidence. Publisher titles and generic Melee
links alone are not paper/MTGO proof; venue-like names are not converted into a
platform. Secondary own-source membership likewise is not inferred from labels
such as “Sultai Hogaak”, ambiguous Azorius labels, or provisional signatures.
An exact matching verified variant is strong evidence; a merely similar deck
is not. Original event aliases remain unchanged.

This does not exclude inconvenient unsupported cards: implementation status is
**never** consulted for inclusion. The 1,309-identity conservative envelope and
all 2,577 variants are still pinned in the earlier recovery artifact. Any
unresolved candidate can expand the freeze when its stated source membership,
platform or corrected-payload prerequisite is satisfied; then regenerate the
selected IDs, closure and matrix review. These are candidate-expansion
prerequisites, not hidden release members or current S02 blockers.

## Reviewed matrix and semantic closure

[The family review](FAMILY_REVIEW.md) records what was actually inspected and all
semantic-domain decisions. `review/review-manifest.json` acknowledges the exact
paragraphs, every definition/face characteristic hash and 33 exception reviews.
Each matrix row preserves full relevant Oracle characteristics, exact per-face
abilities, ability kinds/nested quoted effects, reviewed families, keyword rule
headings and section hashes, source-list usage, release/event evidence, existing
bounded reviews/tests with saved hashes, missing work and future prerequisites.
The `primitive_catalog` contains concrete family findings and future tests.
No lexical classification alone can set review complete; changed text, P/T,
colors, faces, scope or missing acknowledgements invalidates the review.

Semantic closure includes exact generated/reference definitions and symbolic
constructors for unnamed/variable tokens, emblems, copies, face-down objects and
existing admitted spell/ability/card choices. Copies close over admitted game
objects, not the global naming catalog; outside-game tournament card choices
are the registered sideboard under pinned MTR §3.16. All dungeon/helper/inline
nested effects are reviewed. The full pinned bulk dungeon domain was checked:
Baldur's Gate Wilderness is explicitly excluded using captured primary official
special-event rules, not ordinary dungeons' irrelevant deck-legality flags.
Restart/player-control/random/hidden decisions change state/authority, not the
card-definition universe. Naming/type metadata stays nonplayable.

All 812 rows are reviewed as an auditable definition/mechanic/test **gap** matrix.
Missing native tests, applicability reviews, mechanic implementation and whole-
card/deck certification belong to C03/A01. They remain visible but are no longer
misrepresented as missing S02 review. No card is promoted to implemented or
qualified by review completion.

## Legality, admission and validation

The prior dated official ban ledger and identity/platform release evidence remain
pinned. Every direct/joint selection has a positive event-specific legality
witness; exact variants inherit scope eligibility, not a fabricated event fact.
Current frozen scope admission round-trips all 1,595 variants, their counts and
sideboards. It validates membership/quantities/copy limits, but is explicitly not
complete companion/deck qualification. Runtime admission is unchanged.

Play remains fail-closed: every unsupported/unqualified list returns
`play_accepted: false`, while the scope result distinguishes an eligible frozen
list from an unknown/outside/illegal list. A global exact-name namespace takes
precedence over face aliases: standalone banned **Ancestral Recall** is rejected,
not silently resolved to a legal prepared creature. Dependency definitions and
global name metadata cannot enter the 745-card deck pool.

Reproduce offline into a fresh directory:

```sh
python3 tools/freeze_selected_pool.py --output /absolute/fresh-directory
python3 tools/freeze_selected_pool.py --verify data/selected-pool/frozen
PYTHONPATH=tools python3 -m unittest test_selected_pool_freeze test_selected_pool test_selected_pool_recovery test_captured_inventory test_card_matrix test_bulk_oracle test_oracle
```

The 68 focused Python tests pass, including 12 freeze tests. The HTTP429
diagnostic in the aggregate log is an existing mocked acquisition test, not a
new network failure. Deterministic freeze
verification passes byte-for-byte. Tests check every qualifying exact variant,
review/characteristic invalidation, explicit review coverage, source dispositions,
joint witnesses, size exclusion, nonplayable dependencies, global name precedence,
unknown/illegal/unsupported rejection and output overwrite refusal. No Cargo,
rustc, Maven, Qt, native build or whole-roster qualification was performed.

Fresh run output is `artifacts/s02-freeze/` in this checkout. Tracked validation
logs are `docs/s02-selected-pool/freeze-logs/`. The initial 742-card packet,
provisional manifest and initial output remain there separately from the final
joint-evidence freeze. No earlier data/proposal/response/failure was overwritten.
Raw primary-source bytes retain original whitespace and hashes. Preserve ignored
run outputs alongside this commit when integrating; historical artifacts and
`.tmp` under `/home/aron/Projects/Magic_AI` remain read only.

**S02 implementation blockers: none for this declared selected subset.** All
candidate expansion obligations and downstream implementation/qualification gaps
are explicit. Implementation/review criteria are complete; parent acceptance
and integration remain pending. No merge, remote or PR was created.

Whitespace validation of source/generated artifacts passes when immutable raw
source bodies and captured validation logs are excluded. The broader check
reports the stdout logs' extra final blank line; that original output and the
check result are preserved rather than rewriting validation evidence.
