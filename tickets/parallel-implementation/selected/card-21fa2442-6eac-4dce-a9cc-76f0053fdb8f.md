# C03 card — Peer into the Abyss

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `21fa2442-6eac-4dce-a9cc-76f0053fdb8f`. Definition hash: `e84e78e42d352a5b079024d8e241cfc0be288d1b9576660d3c4ab5c582ec6cf9`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.21fa2442-6eac-4dce-a9cc-76f0053fdb8f`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 7.0,
    "color_identity": [
      "B"
    ],
    "colors": [
      "B"
    ],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "{4}{B}{B}{B}",
    "name": "Peer into the Abyss",
    "oracle_text": "Target player draws cards equal to half the number of cards in their library and loses half their life. Round up each time.",
    "type_line": "Sorcery"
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
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "de8267fbb067d64853fbb8f96032217c0fef4667e194245cbeeb44e7769c9e8f",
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
- [mechanic-definitions-and-characteristics](mechanic-definitions-and-characteristics.md)
- [mechanic-zones-library-and-decisions](mechanic-zones-library-and-decisions.md)
