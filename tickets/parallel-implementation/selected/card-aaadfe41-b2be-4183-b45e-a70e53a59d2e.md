# C03 card — Retrofitter Foundry

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `aaadfe41-b2be-4183-b45e-a70e53a59d2e`. Definition hash: `a1d4d67f19a0676350b63eb6afee1f0c15d7d89fa94c9c3b66884851d842e852`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.aaadfe41-b2be-4183-b45e-a70e53a59d2e`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 1.0,
    "color_identity": [],
    "colors": [],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "{1}",
    "name": "Retrofitter Foundry",
    "oracle_text": "{3}: Untap this artifact.\n{2}, {T}: Create a 1/1 colorless Servo artifact creature token.\n{1}, {T}, Sacrifice a Servo: Create a 1/1 colorless Thopter artifact creature token with flying.\n{T}, Sacrifice a Thopter: Create a 4/4 colorless Construct artifact creature token.",
    "type_line": "Artifact"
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
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "6a0862e969bd2ddd3f6924ca5ca45a6719c837968373d140d0c215a4248bd085",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "7386911231e6f6364bcdbf1409a270aec95dea3a6d11ae11289671abc54db4b9",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "85b963361525be192588daaee90484d38bde78e908752aa9dbbb1123079e3dd4",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "77f5d187a7aaff0bb1ca41708f2c8946f0e7837941b3d44b2e1b38e3604c84db",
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
- [object-7c0b6b53-4ddb-4bb5-8a26-0041b2006d3f](object-7c0b6b53-4ddb-4bb5-8a26-0041b2006d3f.md)
- [object-b6ca7bd1-d72e-4260-8b52-997ee1377279](object-b6ca7bd1-d72e-4260-8b52-997ee1377279.md)
- [object-e63e34da-db53-4444-89f5-d4144b6deffc](object-e63e34da-db53-4444-89f5-d4144b6deffc.md)
