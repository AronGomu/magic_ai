# C03 validation receipt

Base/current main at task start: `f2db91a65cb4b2de9da7d76b1833c98a8bc8e8e9`.
The task used the supplied isolated T3 checkout and branch. No checkout, remote
or runtime source was changed.

- **18 focused tests pass:** 12 publication invariants/adversarial tests plus six
  existing Q01 tests. Negative cases cover omitted identities/clauses, duplicate
  owners, lost mechanic/object/decision/native/release edges, missing deck
  coverage, changed semantic closure, false certification, expansion promotion,
  missing links, cycles and overwrite refusal.
- **846 generated files reproduce byte-for-byte** in fresh `final/` and `repeat/`
  runs. `--verify` also checks the installed publication. Thirty-six existing
  authored files are preserved byte-for-byte outside additive C03 sections.
  The owned C03 ticket separately records completion of publication criteria.
- All 812 exact frozen rows and 96 semantic edges are retained. The executable
  blocker graph, including existing owners, is acyclic and every link resolves.
  Deck gates cover all 1,595 exact main/sideboard variants through 20 ranked-source
  membership groups; secondary aliases do not create new archetype membership.
- **Broader regression limitation:** 80 tests ran with one setup error in
  `test_selected_pool_freeze.FreezeIntegration`. Its first failure is
  `Recovery source changed: crates/mtg-cards/src/cantrip_family.rs`. Inspection
  found 11 mismatched recovery-manifest inputs; every file equals its committed
  main bytes. The expected cantrip hash is
  `a4f8f5fde0f5eacacc0a4445442247f704c23645fb7b3111f494e8bc964723bf`,
  while main contains
  `d92f6b2f3ba554ff566086b7381aea554d269f4576406a789e24e6ffc865c07d`.
  This existing freeze-regeneration integrity issue is reported for parent
  follow-up, without rewriting accepted S02 data or runtime-owner files.
  The HTTP429 line is an existing mocked acquisition diagnostic.

[Evidence JSON](evidence.json) preserves exact command output (including the
failed aggregate run), all 11 mismatch pairs, baseline equality proofs and
per-file deterministic hashes. Fresh raw outputs remain under the ignored
`artifacts/c03-backlog/` directory: `first/`, `final/`, `repeat/`, logs and receipt.
Copy that directory separately when integrating; never overwrite an older run.
Historical artifacts and `.tmp` were not modified. No native execution occurred.

Self-review and targeted audit checked identity deduplication, original ticket
preservation, complete release/deck coverage, semantic/blocker distinction,
readiness wording and source-bound evidence. Parent independent review remains
pending. No whole-card implementation, passing native test, deck certification,
release readiness, performance gate or qualification promotion is asserted.
