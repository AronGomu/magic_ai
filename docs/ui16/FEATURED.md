# Featured qualification remains open

[Development integration](DEVELOPMENT.md) · [Human match acceptance](U01.md) · [Installed accessibility](U03.md)

**Decision on 8d3591637841** — Keep the featured Izzet mirror out of production play. The controls correctly block unqualified inputs. This run made no changes to qualification, references, card coverage or bot policy.

## Registration and admission

Both seats of the [stock](../../fixtures/matches/featured-izzet-mirror.json) and [alternate](../../fixtures/matches/featured-izzet-alternate-sideboard.json) registrations resolve to the same 60 main and 15 sideboard cards. Mapping every name through the [Oracle names](../../data/oracle/bulk-catalog.json) and comparing both zones by ID and multiplicity recovers 32 distinct cards and exactly the [frozen variant](../../data/selected-pool/frozen/admission.json) `1f19b4d774998a5cd03faf2ded8d1027d5f9289f62782f6cb2d7caf0b7f91ea6`.

The [frozen snapshot](../../data/selected-pool/frozen/summary.json) accepts all 1,595 variants for scope and zero for play. This row reports `unsupported_or_unqualified` and `whole_card_and_deck_qualification_pending_A01`. The [matrix](../../data/card-matrix.json) still has `whole_card_support_certified` set to false. The editor's embedded search data supplies names and card text. It cannot grant admission.

## Controlled development run

The [both-seat worker test](../../crates/mtg-desktop/tests/b01_live.rs) uses development definitions and seed 7. It replayed a scripted human seat against the same compiled bot for Player 1 and Player 2. Each seat ran once normally and once with inspection changes and rejected commands. All four verified recordings had SHA-256 `9194909f71b0cf808d90b607f3c7e66d3917583e4d0fd8e995bf9ac9102a7d02`.

All 1,523 game decisions, 1,526 two-seat checkpoints, four sideboard confirmations, random tapes and the 1–2 result matched the headless reference. Comparison with the headless recording accounts for each game's case name and source metadata. This fixture bypasses production admission and does not qualify the deck.

## Negative checks

- A temporary client test wrote both lists from each fixture, parsed the files back against the original zones and selected each human seat. With a missing path and with each of the two raw Oracle catalogs, all 12 setup reviews showed **Match not admitted** and the catalog diagnostic. No Start control, reviewed snapshot or active game remained. Back returned to Home.
- The [runner regression](../../crates/mtg-runner/tests/match_gauntlet.rs) uses synthetic catalog entries to isolate each unqualified card. For each fixture, all 32 substitutions failed both session and campaign admission before a campaign directory appeared. Run `cargo test --locked --offline -p mtg-runner --test match_gauntlet featured_campaign_rejects_each_unqualified_card_in_either_registered_pool -- --exact` under the [test policy](../TEST_FOCUS_POLICY.md).
- The installed editor read and re-exported the stock 60 + 15 list byte for byte. After restart the selector kept revision 1 in both seats and refused a missing catalog. A separate check reported both unknown-card and missing-definition errors for both roles with a deliberately unknown list and an empty catalog. The separate Forest Creatures development route remained available.

## Required before admitting the featured match

Complete the outstanding card and interaction reviews, supply a matching play catalog and run the [Q02 gate](../../tickets/parallel-implementation/q02-qualify-the-first-complete-deterministic-featured-matchup.md) on both complete pools, including sideboard, seat, replay, interruption and inspection parity. Record an independent M3 decision under the [qualification plan](../coverage/Q02.md). Historical readiness evidence used an earlier rules schema. Its conclusions cannot certify this build. The [wider campaign gate](../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) remains separate.
