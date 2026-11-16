# C03 card — Lazotep Quarry

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `0d2fa39a-9cac-4a1f-bb1e-b6162e6d5169`. Definition hash: `5236b439585b3808a4db6d701dd909f2c6d2e1f7249bea8f82a40443d505c67a`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.0d2fa39a-9cac-4a1f-bb1e-b6162e6d5169`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 0.0,
    "color_identity": [],
    "colors": [],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "",
    "name": "Lazotep Quarry",
    "oracle_text": "{T}: Add {C}.\n{T}, Sacrifice a creature: Add one mana of any color.\n{X}{2}, {T}, Sacrifice a Desert: Exile target creature card with mana value X from your graveyard. Create a token that's a copy of it, except it's a 4/4 black Zombie. Activate only as a sorcery.",
    "type_line": "Land — Desert"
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
        "paragraph_id": "a0120164282a49f9e84fd2ccd54ba241c58843eb21a2287dfe44afb7d18a3078",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "triggers-activation-and-linkage"
        ],
        "paragraph_id": "1e39776a27d528f18d8e8fa7b94cf267392d30d95d0ef24359946d0daf1e600a",
        "requirement": "Translate/apply family obligations to this exact clause, parameters, target predicates and interactions; passing unrelated fixtures is insufficient"
      },
      {
        "families": [
          "costs-permissions-and-mana",
          "definitions-and-characteristics",
          "generated-copy-faces-and-outside",
          "triggers-activation-and-linkage",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "e2594922c88d9b0bfc1b16a9cc8f5142908d0cfcde19fd321bb4f45f92f292dc",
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
- [mechanic-generated-copy-faces-and-outside](mechanic-generated-copy-faces-and-outside.md)
- [mechanic-triggers-activation-and-linkage](mechanic-triggers-activation-and-linkage.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
- [object-88c78601-87f0-45e7-b2e0-e7ffcfb1cb70](object-88c78601-87f0-45e7-b2e0-e7ffcfb1cb70.md)
