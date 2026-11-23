# Hurkyl's Recall validation

Base revision `15ee48e8`. The frozen Oracle identity is
`ed1e5d24-c8a8-48fe-a88f-1003ad432477`. The registered instant costs
`{1}{U}`, targets either player, and uses the shared zone journal to return
all battlefield artifacts owned by that player in one batch. Current types
determine eligibility at resolution.

The staged Session case ran in both seat orders. It rejected a permanent as
the target without spending mana, changed control of Baleful Strix after
casting Recall, and returned Strix and Mishra's Bauble to their owner's hand.
The two cards received fresh object IDs. The other player's Torpor Orb, the
target player's Island, and the target player's graveyard artifact stayed in
place. Both recordings passed strict verification and exact re-execution
with both players' observations.

| Recording | SHA-256 |
| --- | --- |
| `hurkyls-recall-One-human-play.json` | `d06cf487a1517d99f110155469b10c7c29fcc6e0b42c1ec29fb91e16f372954d` |
| `hurkyls-recall-Two-human-play.json` | `63d5d936ccb7fd848db1512ec6b7fa200edefc300708d65335bf2bfcde548660` |

Reproduce with `HURKYLS_RECALL_EVIDENCE_DIR` set to an existing output
directory and `cargo test --locked --offline -p mtg-runner --lib hurkyls_recall`
under the shared build lock.

The frozen Dimir Tempo variant
`0b000f6bc330f2417bf4ff334c40f6c667035788cfee24f12126fdb87ec34a36`
now has every main-deck and sideboard definition. The source audit counts
158 of 745 selected identities and 346 of 1,595 definition-complete variants.

A literal name search of the pinned Forge and XMage test trees returned no
matches. Authored native comparisons, review of indirect upstream cases,
live desktop acceptance, independent whole-card review, production admission,
and the A01 campaign remain open.
