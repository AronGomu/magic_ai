# C03 card — Emeritus of Ideation // Ancestral Recall

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `24a29be4-5bc2-469b-b2ce-2fb305c3facb`. Definition hash: `48bd3cf61b243758651daba0117c4a854e8c479ed6cc79678d36d50c6219461d`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.24a29be4-5bc2-469b-b2ce-2fb305c3facb`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "mana_cost": "{3}{U}{U}",
    "name": "Emeritus of Ideation",
    "oracle_text": "Flying, ward {2}\nThis creature enters prepared.\nWhenever this creature attacks, you may exile eight cards from your graveyard. If you do, this creature becomes prepared.",
    "power": "5",
    "toughness": "5",
    "type_line": "Creature — Human Wizard"
  },
  {
    "mana_cost": "{U}",
    "name": "Ancestral Recall",
    "oracle_text": "Target player draws three cards.",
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
          "combat-life-damage-and-counters",
          "costs-permissions-and-mana",
          "definitions-and-characteristics"
        ],
        "paragraph_id": "329724343dbee2feee9467d57376ea5928d3868bfaeeb01f246dff915939dd28",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "4052c0f4f26d7377abf9c3663688ca42536bac3dc38a286c06a4406fbe3d53fd",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside"
        ],
        "paragraph_id": "80c0e27c3f46abf6355349aa89a0ac424afdc100df2fff03c4efb22365812dcc",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "combat-life-damage-and-counters",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "c9fbf9c4bc7e9474acfe0e284c4ef9633441583918a9091009c99ecdec2345c5",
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
- [mechanic-costs-permissions-and-mana](mechanic-costs-permissions-and-mana.md)
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-generated-copy-faces-and-outside](mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
