# Frozen corpus acquisition and membership

The release selection remains the exact first 20 archetype URLs in the November 14
ranking snapshot. Event dates remain October 16–November 14, 2026 inclusive. The
captured display order breaks displayed-count ties; counts in replacement datasets
do not silently rerank the selected archetypes.

## Primary source

The preserved ranking HTML contains 60 archetypes. Two distinct URLs are both
named “Azorius Tempo”; only the URL at rank 20 is selected. Membership therefore
uses source URLs, not display names. `data/corpus/goldfish/source-ranking.json`
retains all 60 entries, their counts, displayed cards and the duplicate-name warning.

The archived featured pages show at most 30 recent lists per archetype. Their
public “View All” links expose paginated membership rosters. The collector follows
these links through the fixed start-date boundary and checks descending event dates.
It recovered 2,545 roster entries across the 20 selected source IDs. These are raw
source entries, not deduplicated event submissions or proven distinct variants.

Direct deck pages return HTTP 403. Tournament pages expose a public “Expand Deck”
widget. The archived application script explicitly requests `/widgets/deck/js`
with a `deckId` parameter; this endpoint returns the deck's encoded text, source
archetype URL, player, date and original source link. The collector parses its
quoted data payload without executing JavaScript. It checks deck identity, format,
card totals and roster provenance before accepting each result. It uses sequential,
paced requests, stops on any failure, and reuses checksum-verified response archives.

```sh
python3 tools/collect_goldfish_rosters.py
python3 tools/build_goldfish_evidence.py
python3 tools/collect_goldfish_decks.py
```

The last command is a long acquisition run. Completed responses are cached. A
partial checkpoint is `data/corpus/goldfish/deck-acquisition.json`; it is deliberately
outside the normalized-corpus input glob. A completed run publishes `inventory.json`
only after all expected deck IDs have been recovered. This does not independently
prove historical availability, event identity, legality or final scope completeness.

These new captures occur after the original ranking capture. The fixed event window
is unchanged, but publication as of November 14 has not been independently verified.
Roster counts also differ from ranking display counts. These discrepancies remain
explicit freeze gates rather than being treated as missing lists without evidence.

## Secondary sources and reconciliation

Deck Scout contributes 1,493 MTGO lists; MTGTop8 contributes 740 paper lists.
Their normalized union currently has 2,218 event submissions and 1,690 variants.
Collection completeness for those two published datasets is not completeness for
the selected primary-source rosters. For example, MTGTop8 publishes 64 lists for the
North American Eternal Weekend event, while the primary source includes lower
placements. Primary-source acquisition must close that gap.

The correlation file retains date/player and event-name candidates. It never
merges submissions or certifies deck contents based on those matches. Original
source links, exact Oracle-normalized lists and reviewed event identities must
resolve the correspondence. The normalization layer retains every variant even
when identical lists occur at different events.

`taxonomy-rules.json` provides explicit content signatures for triage of secondary
source labels. `reconcile_taxonomy.py` reports provisional selections, exclusions
and unresolved cases, retaining the full unresolved lists and source URLs. It checks
all 20 featured fixtures, distinguishes transform-back colors from castable spell
colors, and leaves conflicting signatures unresolved. A signature is not proof of
primary-source membership. An exact primary roster/deck source ID takes precedence;
ambiguous duplicate names remain unresolved until that evidence is present.

```sh
python3 tools/build_oracle_catalog.py
python3 tools/reconcile_events.py
python3 tools/build_corpus.py
python3 tools/reconcile_taxonomy.py
python3 -m unittest discover -s tools -p 'test_*.py'
```

Run these after the primary inventory is complete, then reconcile event identities,
source dates, historical legality, semantic references and the coverage matrix.
Acquisition and metadata normalization do not mark any card playable.


### Published deck-size anomalies

The public widget for deck 8016122 contains 57 main-deck cards and 14 sideboard
cards. Acquisition retains those exact quantities and flags `source_deck_size`
issues. It never invents missing cards, drops the source list, or treats collection
success as legality. The full collector resumes through hash-verified cached widgets;
this anomaly still needs source reconciliation before the corpus can be frozen.
A 14-card sideboard is itself allowed; the short main deck is the recorded issue.

The linked original Melee tournament page returned HTTP 403 during anomaly
review. The response and metadata are archived in
`data/corpus/goldfish/anomaly-review`; no corrected list has been inferred.


The normalized union now carries a separate `source_review` queue for published
deck-size anomalies, inconsistent primary roster membership, unverified platforms,
and original-capture availability. It preserves the exact primary path, widget URL,
retrieval date and raw size flags on observations. Full deck acquisition is checked
against both completeness flags and expected count; acquisition completeness never
clears these reconciliation gates or changes `complete_all_variants` to true.


### Offline primary-source audit

`python3 tools/audit_goldfish.py --partial` re-parses every acquired widget from its
hash-verified archive and compares every parsed field against the checkpoint and
roster. It checks exact memberships, capture timestamps, dates, count/completeness
flags and source anomaly queues. The result binds the input checkpoint and auditor
source hashes. Run without `--partial` after `inventory.json` is published for the
complete acquisition audit. The audit never certifies legality, original-capture
availability or all-variants scope. Regression tests reject modified quantities,
roster hashes, membership flags, missing anomalies and false completeness flags.


### Candidate card work matrix

`python3 tools/build_card_matrix.py` regenerates `data/card-matrix.json` from the
normalized union and pinned Oracle catalog. It replaces the obsolete 301-name
featured-only inventory with every normalized candidate identity, including variants
whose taxonomy is still unresolved or excluded. It retains published aliases,
variant/submission/source links, main/sideboard occurrence, Oracle text/faces and
snapshot legality. Token/reference identities remain metadata-only rows outside the
playable card inventory. Input hashes bind the generated evidence.

Oracle text and keywords are review evidence; they do not automatically classify
mechanics or prove implementation. The reviewed mechanic/test/implementation fields
remain pending until explicitly reviewed against a matching Oracle evidence hash.
The builder rejects stale reviewed evidence and missing or inconsistent identities.
Re-run after primary inventory publication and union normalization; the current
matrix is not yet the frozen selected release pool.

Primary-source name review confirmed two further exact aliases against the pinned
bulk: `Lim-Dul's Vault` → `Lim-Dûl's Vault` and `Palantir of Orthanc` →
`Palantír of Orthanc`. Each deaccented whole name uniquely matches its Oracle
identity; explicit records are in `data/oracle/name-overrides.json`.


### Completed primary acquisition checkpoint

All 2,545 widget lists are now published in `goldfish/inventory.json`; the collector
exited 0. `artifacts/goldfish-audit.json` verifies every archived response and exact
roster identity against that final input hash. Oracle normalization, union, taxonomy
and candidate matrix were rebuilt after publication. Two further explicit token
references were fetched and archived; name/reference resolution has no failures.

At the acquisition checkpoint, the union's 4,751 submission groups had not been
reconciled across publishers. It retained 2,577 distinct normalized variants.
Platform verification remained open for 1,147 primary lists; 1,398 carried explicit
official MTGO decklist sources. The
published short main deck and original-capture availability also remain open review
items. Acquisition success does not close these release-scope gates.

### Evidence-bound event reconciliation

`tools/reconcile_events.py` follows only supported original-event URLs from the
primary widgets and MTGTop8's explicitly labeled `Source:` field. Related links,
matching event titles, players, lists or dates cannot create an event alias. It
re-runs the full 2,545-widget/roster audit, verifies archived MTGTop8 page checksums,
and re-parses the archived index's event date and platform. A second publisher,
consistent dates/platforms and an unambiguous original link are required. Every
consumer rebuilds and compares this evidence before accepting the saved aliases.

Sixteen shared Melee events pass those checks and establish paper-event provenance
for 967 primary lists. Six other shared original links have conflicting event
dates and remain unresolved. Deck Scout has no reviewed original-event link and
is not linked through date/player or list similarity. `event-reconciliation.json`
preserves verified groups, conflicting/single-source groups, unlinked event URLs,
input/code/archive hashes and the remaining freeze gates.

The normalized union uses these aliases only when the casefolded player and exact
Oracle-normalized main **and** sideboard also agree. It merges 110 cross-publisher
pairs into shared submission records, giving **4,641 submission groups**. All
**4,778 source observations and 2,577 distinct variants remain present**. Each
observation retains its original publisher, event URL/title/date, player and
platform, even when the reconciled submission's platform is now Paper. Taxonomy
label reports use that per-observation publisher, not the shared event ID.
There remain 180 primary lists with unverified platforms.

One same-player, linked-event pair has identical main decks but differing
sideboards: Dharn at Bazaar of Boxes Series 20. MTGTop8 lists three Null Rod and
three Mindbreak Trap; the primary widget lists two and one respectively. Both
variants remain intact in `normalized-union.json`'s `submission_review`; neither
publisher is silently corrected or treated as the authoritative deck version.

```sh
python3 tools/reconcile_events.py --verify
python3 tools/build_corpus.py
python3 tools/reconcile_taxonomy.py
python3 tools/build_card_matrix.py
python3 -m unittest discover -s tools -p 'test_*.py'
python3 tools/audit_event_reconciliation.py
```

Seven regression tests cover strict source links, multiple/unsupported links,
date/platform contradictions, missing independent publishers, archive corruption,
edited alias records, preservation of distinct decklists and per-publisher label
provenance. The before/after conservation audit is
`artifacts/corpus-event-reconciliation/audit.json`; prior generated inventories are
preserved under its `before` directory. This is partial reconciliation, not a
census of real-world entrants, completed historical availability/legality review,
or a frozen release card pool.
