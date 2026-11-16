# M01 — Enforce color-based targeting restrictions through decisions and resolution

## What to build

Implement the reusable targeting restrictions required by the Veil investigation and prove they work through legal choices, live input and replay.

Execution lane: Rules. Status: proposed; implementation and qualification must be checked against the active checkpoint.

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
