# Completed primary acquisition checkpoint

All 2,545 primary roster entries have complete archived deck contents. The offline
audit re-parsed every widget, verified hashes and exact roster memberships, and
found no acquisition gaps. The collector exited; it does not need restarting.
`artifacts/goldfish-audit.json` binds the inventory and auditor hashes.

The regenerated candidate union has 4,751 source submissions and 2,577 distinct
main/sideboard variants. Cross-source event identities have not been merged merely
because deck contents match. The pinned bulk catalog resolves 1,319 published names
to 1,309 Oracle identities and 119 additional referenced identities, with no unresolved
names or explicit references. Semantic dependency review is still required.

`data/corpus/primary-scope.json` independently inventories the exact selected primary
memberships: 20 archetype paths, 1,709 variants and 756 card identities. This is a
work inventory, not a frozen release scope. It preserves exact path identity even
when display names coincide, and retains the 57-card main-deck anomaly. The broader
candidate matrix remains intact, including unresolved secondary-source memberships.

`data/card-mechanic-reviews.json` records reviewed Oracle evidence for the five basic
lands, Brainstorm, Ponder, Stock Up, Counterspell and Lightning Bolt. It links
mechanics and existing test sources, and explicitly records missing interactions.
No card is promoted to validated support. Changed Oracle evidence invalidates the
review when the matrix is rebuilt.

Reproduce this checkpoint:

```sh
python3 tools/audit_goldfish.py
python3 tools/build_oracle_catalog.py
python3 tools/build_corpus.py
python3 tools/reconcile_taxonomy.py
python3 tools/build_card_matrix.py
python3 tools/build_primary_scope.py
python3 -m unittest discover -s tools -p 'test_*.py'
```

Remaining M1 gates include event identity/platform reconciliation, historical
legality, original-ranking capture availability, ranking-window reconciliation,
source anomalies, semantic references and full mechanic/test review. The source
publishes 1,147 lists with Melee links whose platform remains unverified; a Melee
URL alone is not evidence of paper play.

Engine continuation encountered overlapping writes from the original native
session, whose goal continued despite T3 reporting its thread failed. A queued
native-session stop request was acknowledged at 08:44:41 UTC and the old goal is
paused. The replacement thread retains the active project goal. The final shared
checkout includes the consolidated typed-land mana prompts and policy integration.
