# C03 card — Meticulous Archive

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `ccfb8b4d-651c-418a-aa19-cb23105b3f2f`. Definition hash: `a9e95d5a31c730a1d9e1107f647c452bb5f5d855c33d08784372ad13b96964fb`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.ccfb8b4d-651c-418a-aa19-cb23105b3f2f`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 0.0,
    "color_identity": [
      "U",
      "W"
    ],
    "colors": [],
    "keywords": [
      "Surveil"
    ],
    "layout": "normal",
    "mana_cost": "",
    "name": "Meticulous Archive",
    "oracle_text": "({T}: Add {W} or {U}.)\nThis land enters tapped.\nWhen this land enters, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)",
    "type_line": "Land — Plains Island"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": "reviewed",
    "mechanics": [
      "intrinsic_mana_from_basic_land_types",
      "enters_tapped",
      "entry_trigger_waits_for_priority",
      "independent_trigger_stack_identity",
      "private_surveil",
      "optional_graveyard_and_top_order"
    ],
    "remaining_interactions": [
      "direct Java differential fixtures for this land (shared Thundering Falls mechanics tested)",
      "continuous type/ability changes and land animation",
      "entry replacement effects and trigger suppression/multiplication",
      "targeted, modal, intervening-if, delayed and reflexive triggers",
      "surveil-event observers, replacement effects and additional-card effects",
      "full scoped-deck interactions and legal-decision comparisons"
    ],
    "tests": [
      "data/references/surveil-land-fixtures.json",
      "crates/mtg-core/src/game/triggers.rs",
      "crates/mtg-cards/tests/surveil_lands.rs",
      "crates/mtg-replay/src/rules.rs",
      "crates/mtg-runner/tests/self_play.rs",
      "artifacts/surveil-replays/manifest.json",
      "tools/adapters/xmage/MagicAiSurveilAdapterTest.java",
      "tools/adapters/forge/MagicAiSurveilAdapterTest.java",
      "artifacts/differential/surveil-comparison.json",
      "artifacts/reference-tests/xmage-surveil-baseline-result.json"
    ],
    "validation": "Rust rules/policy/replay tests; four Thundering Falls scenarios validate shared mechanics against both pinned Java engines"
  },
  "existing_test_bindings": {
    "artifacts/differential/surveil-comparison.json": {
      "sha256": "5f3e896f7ecac0c85c8d692e7291595deda8c891c61bf7eab549be709345afe6",
      "status": "available"
    },
    "artifacts/reference-tests/xmage-surveil-baseline-result.json": {
      "sha256": "bb0c785435fe52970b8bb41c901babde74eed702e1c8f750da5cbf947b362bc2",
      "status": "available"
    },
    "artifacts/surveil-replays/manifest.json": {
      "sha256": "bb3bd83dac664689d877fc3d644ec4a8c8bf3e415beae22cb463deafe4e880d6",
      "status": "available"
    },
    "crates/mtg-cards/tests/surveil_lands.rs": {
      "sha256": "3a6690774312e12199b2193f46ad28e4cd0f52ae0efa1106b390cc0f2fee0de3",
      "status": "available"
    },
    "crates/mtg-core/src/game/triggers.rs": {
      "sha256": "28aca38ffe47109fcdde465628a3ba0d799cf7fc68de19e718d6bf260bb23172",
      "status": "available"
    },
    "crates/mtg-replay/src/rules.rs": {
      "sha256": "ad86464a43ff1ace228f1707e727719375b7773f86cd4333389c4cb45f28ee9f",
      "status": "available"
    },
    "crates/mtg-runner/tests/self_play.rs": {
      "sha256": "6e237c579d8560041cc858e78063aca74d3195f754e9428eef2858dc37f51d17",
      "status": "available"
    },
    "data/references/surveil-land-fixtures.json": {
      "sha256": "60cd3913b24ff65400de9de7df24e4310c2d51dfbbcace63631ee5751b004327",
      "status": "available"
    },
    "tools/adapters/forge/MagicAiSurveilAdapterTest.java": {
      "sha256": "015b1b718020e4dd17ccac557b951a927973217a6d71444b93b718531224a330",
      "status": "available"
    },
    "tools/adapters/xmage/MagicAiSurveilAdapterTest.java": {
      "sha256": "f5ace7ba1d6b344c2e8ec06b37eeb2fe1196abf465f8eda3a54c9c16eb0fdc2c",
      "status": "available"
    }
  },
  "implementation": "controlled slice only",
  "missing_implementation_and_tests": {
    "per_ability_tests": [
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "8349135d032bdf1c2a2a6c0cd72abf335b6c243ae89732cc2bff67ca07b12343",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics"
        ],
        "paragraph_id": "f588fd94ed2e30659cdbea3176bd24b20b5fe2368238317b82ff2badc567e4f3",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "triggers-activation-and-linkage",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "cf5a6f6ae210c9ca12600b66166a9bcdbc8b93c972147feffe37ba92dadd1d06",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      }
    ],
    "status": "downstream C03/A01 work, not an S02 freeze blocker",
    "whole_card_qualification": "not established; all abilities and integration require downstream validation"
  }
}
```

## Acceptance criteria

- [ ] Audit every exact face/paragraph, keyword rule and exception in the linked row against the active checkpoint; reuse bounded evidence without broadening its scope. Disposition all upstream original cases and remaining interactions.
- [ ] Implement only demonstrated gaps after shared owners land; cover exact costs/targets/permissions/timing, zone identity, replacements, continuous effects, simultaneous events and generated objects. Explicitly justify nonapplicable cases.
- [ ] Compare authored and applicable original native intermediate states and decisions; verify ordinary bot/human choices, illegal-choice atomicity, both permitted observations, hidden data and deterministic replay.
- [ ] Publish fresh ticket-local source/build/rules/Oracle/reference pins, test dispositions, preserved failures and reviewed integration evidence before any promotion. No definition/family test alone grants whole-card qualification.

## Blocked by

- [p01-reconcile-card-implementation-and-qualification-coverage](../p01-reconcile-card-implementation-and-qualification-coverage.md)
- [p02a-expand-deterministic-family-registration-alongside-current-registration](../p02a-expand-deterministic-family-registration-alongside-current-registration.md)
- [p03-verify-shared-decision-contracts-across-headless-and-live-play](../p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [r01-resolve-retained-cross-engine-rule-disagreements](../r01-resolve-retained-cross-engine-rule-disagreements.md)
- [mechanic-costs-permissions-and-mana](mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
