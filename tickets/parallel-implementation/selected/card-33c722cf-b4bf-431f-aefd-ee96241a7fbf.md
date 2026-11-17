# C03 card — Crucible of Worlds

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `33c722cf-b4bf-431f-aefd-ee96241a7fbf`. Definition hash: `0667e9061dc2c3a82d5725bb514f9add430aef3c28a015af6ef5ca3123c9f879`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.33c722cf-b4bf-431f-aefd-ee96241a7fbf`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 3.0,
    "color_identity": [],
    "colors": [],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "{3}",
    "name": "Crucible of Worlds",
    "oracle_text": "You may play lands from your graveyard.",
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
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "1b0f605613678baf4d5b39c840009061823b7db0cf8620695622eeda8c8c0e25",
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
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
