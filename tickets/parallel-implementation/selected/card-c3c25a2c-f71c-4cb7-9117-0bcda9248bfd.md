# C03 card — Prismari Charm

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `c3c25a2c-f71c-4cb7-9117-0bcda9248bfd`. Definition hash: `2c81873d064b3b52e16148012932d128a9c9a15876625b800a85ecc7b17e62a5`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.c3c25a2c-f71c-4cb7-9117-0bcda9248bfd`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 2.0,
    "color_identity": [
      "R",
      "U"
    ],
    "colors": [
      "R",
      "U"
    ],
    "keywords": [
      "Surveil"
    ],
    "layout": "normal",
    "mana_cost": "{U}{R}",
    "name": "Prismari Charm",
    "oracle_text": "Choose one —\n• Surveil 2, then draw a card.\n• Prismari Charm deals 1 damage to each of one or two targets.\n• Return target nonland permanent to its owner's hand.",
    "type_line": "Instant"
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
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "d8f104740f0de272d0d204669c940c6c2383c0f2f3ddd4b64022db31145cfaa9",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "3a5b8977a7c0f2d5e7e3f6855706e85258673f83c37c3fc21c012494434733b8",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "combat-life-damage-and-counters",
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "775f062caca00cbc92bcbf43f269517f858ce50aa1e9a6616174be8d97453901",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "733fd32fa4f3a850f047cf069c7d6a38cc93ec791769f53ca8c7afb3d711795f",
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
- [mechanic-combat-life-damage-and-counters](mechanic-combat-life-damage-and-counters.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
