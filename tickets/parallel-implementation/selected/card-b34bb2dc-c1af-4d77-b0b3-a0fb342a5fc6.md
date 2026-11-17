# C03 card — Forest

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6`. Definition hash: `fee04a61a5d9988c2533d8f891a961106ac855076cf262ac5208a9467401c3c7`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.b34bb2dc-c1af-4d77-b0b3-a0fb342a5fc6`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 0.0,
    "color_identity": [
      "G"
    ],
    "colors": [],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "",
    "name": "Forest",
    "oracle_text": "({T}: Add {G}.)",
    "type_line": "Basic Land — Forest"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": "reviewed",
    "mechanics": [
      "land_play_special_action",
      "basic_land_subtype",
      "tap_cost",
      "intrinsic_mana_ability",
      "mana_pool_step_emptying"
    ],
    "remaining_interactions": [
      "continuous type/ability changing effects",
      "mana abilities during spell payment"
    ],
    "tests": [
      "crates/mtg-core/tests/turns.rs",
      "crates/mtg-cards/tests/damage.rs"
    ],
    "validation": "unverified"
  },
  "existing_test_bindings": {
    "crates/mtg-cards/tests/damage.rs": {
      "sha256": "035e55d7b9273f01f7aad6d4963a32e8df359e400ceb46f0405580ba5ada1bad",
      "status": "available"
    },
    "crates/mtg-core/tests/turns.rs": {
      "sha256": "79b4b1398538ea452a99828ff86ffd447b103dea5d935ede6fbc71d840dc70d8",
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
        "paragraph_id": "6215eab3372e7128de713b41e7758fc9b179ade5bc47d33a5af8cef9c9c7493b",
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
