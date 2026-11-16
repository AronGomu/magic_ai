# C03 card — Thoughtseize

Status: proposed; implementation and whole-card qualification remain unproven.

Selected playable identity.

Oracle identity: `edd8d1e8-be43-4c38-bb3a-83081fbaf0b5`. Definition hash: `699a38890b4a64422163bff4c38d991349298c7d89d9e2f8c152d3d984a89715`.

Full pinned row (source binding, exact faces/clauses, rules/keyword hashes, source-list usage, bounded evidence/test bindings and unclosed per-ability obligations): [C03 identity record](../../../docs/coverage/c03/backlog.json), key `identities.edd8d1e8-be43-4c38-bb3a-83081fbaf0b5`.

Semantic object references are definition relations, not extra deck membership. Object definitions are tested in isolation; consuming cards qualify the transitive interactions. Self/meld references remain in the semantic graph without circular readiness blockers.

## Pinned faces and abilities

```json
[
  {
    "cmc": 1.0,
    "color_identity": [
      "B"
    ],
    "colors": [
      "B"
    ],
    "keywords": [],
    "layout": "normal",
    "mana_cost": "{B}",
    "name": "Thoughtseize",
    "oracle_text": "Target player reveals their hand. You choose a nonland card from it. That player discards that card. You lose 2 life.",
    "type_line": "Sorcery"
  }
]
```

## Existing evidence and missing work

```json
{
  "bounded_evidence": {
    "mechanic_review": "reviewed",
    "mechanics": [
      "public_hand_reveal",
      "caster_selects_nonland_for_target_player_discard",
      "mandatory_choice_if_eligible",
      "ordered_life_loss",
      "player_targeting_and_sorcery_timing"
    ],
    "remaining_interactions": [
      "discard replacements and triggers (including Loxodon Smiter and madness)",
      "player targeting restrictions, life-loss replacements and continuous type changes",
      "policy valuation, self-discard strategy and retained historical hand knowledge",
      "complete selected-deck and manual-client qualification"
    ],
    "tests": [
      "crates/mtg-core/src/game/resolution.rs",
      "crates/mtg-runner/tests/thoughtseize.rs",
      "crates/mtg-desktop/tests/decision_forms.rs",
      "crates/mtg-desktop/tests/gui.rs",
      "fixtures/thoughtseize",
      "tools/test_thoughtseize.py",
      "artifacts/thoughtseize-reference-provenance.json",
      "artifacts/differential/thoughtseize-comparison.json"
    ],
    "validation": "8 shared native scenarios pass with exact reveal/choice and selected state projections; whole-card qualification pending"
  },
  "existing_test_bindings": {
    "artifacts/differential/thoughtseize-comparison.json": {
      "sha256": "cee3791027b279c02f867d14fff7d17a6d63cb4b33793eba641ad51a2d1a680e",
      "status": "available"
    },
    "artifacts/thoughtseize-reference-provenance.json": {
      "sha256": "892d2164b3a4ed3bc8f9c32ad7253557fb255787acf0664d0b2b9a02ee99d979",
      "status": "available"
    },
    "crates/mtg-core/src/game/resolution.rs": {
      "sha256": "43b692808949ec98c0c41b870678c32dc888ca21941bfac0f447032d38381e30",
      "status": "available"
    },
    "crates/mtg-desktop/tests/decision_forms.rs": {
      "sha256": "a594006d816ae08bf5c5b59c8dd97d36477459617614f316d1c5f1a65475c6be",
      "status": "available"
    },
    "crates/mtg-desktop/tests/gui.rs": {
      "sha256": "912619a5a7ede1ce1aeb6a58b69d7e39d10a87597a48f8034a78b286cb22ad94",
      "status": "available"
    },
    "crates/mtg-runner/tests/thoughtseize.rs": {
      "sha256": "18760eb67ab516926d8ccdd732819f70514f151b6db7f3046a5a973ef1c6fd42",
      "status": "available"
    },
    "fixtures/thoughtseize": {
      "files": {
        "seizeArtifact.json": "61ba99e74af5c984fa4e640d4c9391442cd640180a215c00e19177a6e0948fe3",
        "seizeChoosePonder.json": "d520a2ded55b922f503f0fc3ed36366d0365825e23d4d6b281eb9551887ee578",
        "seizeCountered.json": "bfe7e575cfda6570122283f56a32f9285ac378817d196ec4d9f2e3a45b1ebf7a",
        "seizeCreature.json": "afa300b8e2468e0e9084dfc63c1d9ceab7c11e710150dcc87e1ac1291455fe8e",
        "seizeEmpty.json": "14067f6a3ae6a5e79f26989024b8d71eda259192f63f883e61e20422bb813589",
        "seizeLands.json": "99779bbde0275b7540f111557755857be63ca9db73762e98999b99d9bad7f271",
        "seizeOpponent.json": "f59b75e553330ff33488590a6257c36258c90b0fc5e51783a4b11e285873ea00",
        "seizeSelf.json": "08dc70f0e1fa5955d63cafab906f1ccf9d762d2419e05cf85056a5682f5bcdb6"
      },
      "status": "directory"
    },
    "tools/test_thoughtseize.py": {
      "sha256": "bb261e621289bca82185eab53c6a77edd2d49d71e450e0552d0db823030eb8b9",
      "status": "available"
    }
  },
  "implementation": "controlled slice only",
  "missing_implementation_and_tests": {
    "per_ability_tests": [
      {
        "families": [
          "combat-life-damage-and-counters",
          "continuous-replacement-and-prohibition",
          "definitions-and-characteristics",
          "zones-library-and-decisions"
        ],
        "paragraph_id": "9db4202085457fc2e687c39a501f61fff2add6426bf7af9da13702b62ec3455b",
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
