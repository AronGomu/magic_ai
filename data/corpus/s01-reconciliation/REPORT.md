# S01 captured-list inventory reconciliation

This is an offline reconciliation of captured evidence, not a final S02 pool or legality/engine qualification.

- captured_observations: 4778
- submissions: 4641
- variants: 2577
- dispositions: {'unresolved': 4778}
- exact_selected_membership: 2545
- verified_cross_source_events: 16
- archive_failures: 0
- early_featured_observations: 20
- featured_variants_absent_from_later_union: 0

Ranking uses the November 14, 2026 captured DOM order, exact archetype paths and inclusive October 16–November 14 event window. The exact rolling source boundary and ranking capture time are unverified; the intended calendar window is not proof of the source rolling window. November 15 roster/widget acquisitions cannot establish availability at the ranking capture. Duplicate Azorius Tempo names remain distinct source IDs. Displayed ranking counts and later roster counts describe different captures; neither silently replaces the other.

Exact primary roster/widget agreement establishes captured taxonomy membership for that observation only. Content signatures, including provisional exclusions, do not establish historical source membership. All provisional decisions and original labels are retained. No candidate is silently discarded.

Only archived original-event links with consistent dates/platforms alias events. Casefold-equal player plus identical normalized main AND sideboard deduplicates submissions within such an event. Equal decks or matching date/title/player alone never merge events. Source-local unlinked identities remain unresolved. Every raw observation, normalized variant, provenance, differing list and conflicting submission remains in inventory.json.

No qualifying historical lists can be asserted from these captures: availability and other unresolved gates are explicit per observation. This completes disposition accounting, not resolution of missing evidence. Historical legality, final inclusion, semantic closure and card qualification belong to later owners.

Early featured observations are retained separately with their original completion timestamp and archived payload/export checks. Exact publisher deck IDs link to later widgets only when contents agree; differences remain separate variants.

## Disposition reasons

- 3285: Captured after ranking date; historical availability unverified
- 80: Content taxonomy is provisional: Captured source has multiple archetype IDs with this name; content alone cannot disambiguate
- 7: Content taxonomy is provisional: Conflicting content signatures
- 302: Content taxonomy is provisional: No matching content signature
- 369: Content taxonomy is provisional: One selected content signature matches without a conflicting exclusion
- 238: Content taxonomy is provisional: Positive signature of a separate nonselected archetype
- 3650: Cross-source event identity unverified; source-local identity retained
- 1493: Exact ranking capture time/publication availability unverified
- 2233: Exact selected source-ID membership unverified for this observation
- 180: Paper/MTGO platform unverified
- 1: Published deck size anomaly; preserved without repair
- 4778: Source rolling ranking boundary not independently verified

## Reproduce

```sh
python3 tools/reconcile_captured_inventory.py --output /absolute/new-directory
python3 tools/reconcile_captured_inventory.py --verify data/corpus/s01-reconciliation
python3 -m unittest discover -s tools -p 'test_captured_inventory.py'
```

Outputs contain no run timestamp or machine-specific root. Verification compares exact bytes. Input hashes cover ranking, inventories, taxonomy dependencies, widget/roster and event archive evidence. A missing or changed required ranking/event/taxonomy input fails verification; per-list secondary archive failures remain reasoned unresolved cases.
