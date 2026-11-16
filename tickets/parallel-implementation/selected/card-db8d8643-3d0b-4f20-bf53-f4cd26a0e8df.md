# C03 card — Sheltered Thicket

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `db8d8643-3d0b-4f20-bf53-f4cd26a0e8df`. Definition hash: `8520ee7d1ec586f2d63c8bc5101b3aaf068e6a1d40683b75f9a8cd079d145c4b`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.db8d8643-3d0b-4f20-bf53-f4cd26a0e8df`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 0.0,
    "color_identity": [
      "G",
      "R"
    ],
    "colors": [],
    "keywords": [
      "Cycling"
    ],
    "layout": "normal",
    "mana_cost": "",
    "name": "Sheltered Thicket",
    "oracle_text": "({T}: Add {R} or {G}.)\nThis land enters tapped.\nCycling {2} ({2}, Discard this card: Draw a card.)",
    "type_line": "Land — Mountain Forest"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": "pending",
    "mechanics": [],
    "remaining_interactions": [],
    "tests": [],
    "validation": "unverified"
  },
  "existing_test_bindings": {},
  "implementation": "unsupported",
  "missing_implementation_and_tests": {
    "per_ability_tests": [
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "12a9a3860c521dfc1756b362e45655fd41b0b7662d4fd173f3130b5a54d964a9",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "321ed39cf03451f3c53f5bcec5c32012eacfa42bcf08c7915091de380d43663c",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics"
        ],
        "paragraph_id": "f588fd94ed2e30659cdbea3176bd24b20b5fe2368238317b82ff2badc567e4f3",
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
