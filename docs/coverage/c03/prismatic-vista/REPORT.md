# Prismatic Vista validation

Base revision `ade77a00`. Frozen Oracle identity
`032b8a0d-491a-4a12-ab9f-689010054d5b`.

Prismatic Vista pays one life, taps, and sacrifices through the shared fetch
activation. The independent stack ability uses the normal private search,
search restrictions, battlefield entry, and shuffle. It checks the Basic
supertype and Land card type while subtype fetches keep their existing filters.

The paired-seat fixture checks the two eligible basics, including a Snow basic.
It rejects Watery Grave, Dryad Arbor, Ponder, and an Island in the other
player's library. The non-searching seat receives no prompt. The eligible
Snow-Covered Island enters untapped under a fresh identity. Choosing a card
and declining both consume the exact shuffle tape for the remaining library.

Reproduce with `cargo test --locked --offline -p mtg-runner --lib prismatic_vista`
under the shared build lock. Set `PRISMATIC_VISTA_EVIDENCE_DIR` to an existing
directory to export the recordings. The first fixture run lacked the shuffle
tape. The rerun supplies and checks that tape explicitly.

The source audit counts 161 of 745 selected identities and 349 of 1,595
variants with complete definitions. The newly complete frozen variant is
`4cbfd5b6b792897569c8b9bfd447b0301786e85c09360de3849d028546b0243c`.

The pinned test-tree name search found a Forge Monte Carlo deck reference.
Authored native comparisons and upstream applicability review remain open,
along with whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification.
