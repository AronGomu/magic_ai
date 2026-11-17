# C03 card — Phyrexian Metamorph

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `340bbe8b-e987-4c3e-ab4e-9dee63e57d4f`. Definition hash: `8a0c4b2470fbd51830fa9a4482f9afb18a034619f4c3291208080598a0dfe329`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.340bbe8b-e987-4c3e-ab4e-9dee63e57d4f`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 4.0,
    "color_identity": [
      "U"
    ],
    "colors": [
      "U"
    ],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "{3}{U/P}",
    "name": "Phyrexian Metamorph",
    "oracle_text": "({U/P} can be paid with either {U} or 2 life.)\nYou may have this creature enter as a copy of any artifact or creature on the battlefield, except it's an artifact in addition to its other types.",
    "power": "0",
    "toughness": "0",
    "type_line": "Artifact Creature — Phyrexian Shapeshifter"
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
          "combat-life-damage-and-counters",
          "costs-permissions-and-mana",
          "definitions-and-characteristics"
        ],
        "paragraph_id": "d98309c97c4f832575573eb6dc8f9fba89312bd0ba12f1be972266fac8ca1e1e",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "763cea5d1317349bf4f7fae85903f680100894d8be30436eb7b928b652c170f8",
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
- [mechanic-generated-copy-faces-and-outside](mechanic-generated-copy-faces-and-outside.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
