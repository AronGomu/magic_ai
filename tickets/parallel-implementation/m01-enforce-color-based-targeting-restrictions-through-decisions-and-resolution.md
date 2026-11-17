# M01 — Enforce color-based targeting restrictions through decisions and resolution

## What to build

Implement the reusable targeting restrictions required by the Veil investigation and prove they work through legal choices, live input and replay.

Execution lane: Rules. Status: implementation, compiled validation and shared native mechanic evidence complete; parent acceptance pending. No card/deck qualification.

## Acceptance criteria

- [ ] Confirm exact missing behavior with the active owner before changing shared rules.
- [ ] Apply player/permanent targeting restrictions at the rules-required times, including multi-target legality and affected control changes.
- [ ] Bot choices and human forms expose only permitted decisions; invalid responses are rejected atomically.
- [ ] Cover expiry, existing target restrictions and relevant native reference interactions without claiming unrelated protection mechanics.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)

## Investigation handed off - 2026-11-16

No Rust implementation has started. Target legality needs the targeting spell/ability's controller and source color at candidate enumeration, action validation and resolution rechecks. Inspect `game.rs` (`spell_target`, `legal_target`), `game/casting.rs` and resolution handlers. Player/permanent hexproof must permit own sources and reject qualifying opposing sources.

Veil grants abilities to the fixed permanent object identities present at resolution (CR 611.2c). Later entrants do not gain them; fresh zone identities must not inherit them. Control changes do not remove the grant, but hexproof checks opponents relative to the protected permanent's current controller. Expire at cleanup. Test multi-target legality, source colors/controllers, own targeting, new entrants, control changes and fresh identities.

All 14 methods in pinned XMage `HexproofPlayerTest` and `HexproofTest` passed. Originals, license, JUnit and receipts are in `artifacts/veil-reference-original/`. Rust translations remain pending. Some cases depend on Liliana, Ranger's Guile, Into the Void, static color hexproof or native AI: disposition them explicitly; substitutions do not constitute original translations. See [resume details](RESUME_2026_11_16.md).

## Implementation handoff — 2026-11-16

Implemented on the isolated M01 branch for parent review; acceptance boxes remain
open until executable validation and live/native evidence are complete. The parent
assignment confirms the missing behavior and grants shared targeting ownership.
See [M01 implementation report](../../docs/M01.md) for the API contract, authored
fixtures/tests, compatibility review, all fourteen original dispositions, fresh
non-native receipts and exact pending native commands. No Veil/M02 implementation,
P02C registration migration, qualification promotion, merge or PR performed.

## Compiled follow-up — parent review pending

Merged accepted P02C/R01 main `41d2806a`. Added real Session tests for both seats,
test-bound unchanged Worker-source coverage and a headless GUI target-form test.
Rules recording schema is explicitly 42; old schema-41 records reject clearly.
All runtime core/card source inclusions are guarded by exhaustive manifest tests.

Final validation: **627 workspace tests, eight GUI form tests and 353 Python tests
pass**, with formatting and strict all-target workspace Clippy passing. See the
[validation receipt](../../docs/m01-validation.json) for exact commands, identities,
evidence paths and preserved failures. Session/Worker recordings prove restricted
prompts, invalid/stale target atomicity, inspector neutrality and verified replay/
export equality. U02 desktop runtime files remain untouched. Native original
translations are explicitly dispositioned in the report; no whole-card promotion.
Parent retains acceptance authority; acceptance boxes are not self-promoted.

## Shared native gap follow-up — 2026-11-17

Parent-requested native mechanic evidence is complete for review: two authored
exact-input Rust/XMage/Forge cases pass at **14 checkpoints and 113 candidate sets**.
Both native engines ran both cases with zero failures/errors/skips, using pinned
pristine source and actual targeting, continuous effects, control/zone/cleanup
machinery and ordinary native Pyrokinesis casting/resolution. All declared initial
characteristics match; complete native enumeration agrees with native predicates;
committed allocations are read back from native/Rust stack objects.

See [native scope and original dispositions](../../docs/M01_NATIVE.md) and
[exact receipts/check commands](../../docs/m01-native-validation.json).
Integrated main `0a996439`; 628 workspace tests, latest 264 core/policy/replay tests,
strict Clippy, formatting and 426 integrated Python tests pass. Earlier receipts
remain unchanged. Production runtime/schema 42 and U02 runtime files are unchanged
in this follow-up. No original translation, whole-card/deck qualification, global
seal, main merge or PR is claimed. Parent retains final acceptance authority.
