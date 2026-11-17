# C03 card — Pre-War Formalwear

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `c5782f70-05c6-4df9-812d-7ecbe2dbaaff`. Definition hash: `de9906d0ff609cabd0bc2bfa4a600943069e2912be734b01b278aa5fdde82b5c`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.c5782f70-05c6-4df9-812d-7ecbe2dbaaff`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 3.0,
    "color_identity": [
      "W"
    ],
    "colors": [
      "W"
    ],
    "keywords": [
      "Equip"
    ],
    "layout": "normal",
    "mana_cost": "{2}{W}",
    "name": "Pre-War Formalwear",
    "oracle_text": "When this Equipment enters, return target creature card with mana value 3 or less from your graveyard to the battlefield and attach this Equipment to it.\nEquipped creature gets +2/+2 and has vigilance.\nEquip {3}",
    "type_line": "Artifact — Equipment"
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
          "definitions-and-characteristics"
        ],
        "paragraph_id": "49bbf47d9fb61fbe61447b0908ec949093e976fa4830aa3da9f43330464c3ed2",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "combat-life-damage-and-counters",
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics"
        ],
        "paragraph_id": "61853189399acc4eebc631709fb6e014f9e7fc9c64a47dc0921a347af88609be",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "continuous-replacement-and-prohibition",
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "f265a5be2b9b0fbbe4229df493614de2cc61274adf9ac72c3065b579b56f0be6",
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
- [mechanic-continuous-replacement-and-prohibition](mechanic-continuous-replacement-and-prohibition.md)
- [mechanic-costs-permissions-and-mana](mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-triggers-activation-and-linkage](mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
