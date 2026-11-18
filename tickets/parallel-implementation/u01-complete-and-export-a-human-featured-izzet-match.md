# U01 — Complete and export a human featured Izzet match

## What to build

Let a human import/select the featured deck, complete a match against the same bot and open its verified visual replay.

Execution lane: Desktop. The [development validation receipt](../../docs/u01/VALIDATION.md) records isolated installed-client play, export, replay, and keyboard checks from main `ba5d49a4`. Qualified featured and manual acceptance remain pending.

## Acceptance criteria

- [ ] Exercise mulligans, all required decisions, combat and sideboarding through the real client.
- [ ] Unsupported imports and incompatible recordings give actionable errors.
- [ ] Verified export cannot overwrite existing files or publish partial recordings; replay stepping shows correct decision context.
- [ ] Complete an actual manual featured-match acceptance session; inspection remains separate from bot information.

## Blocked by

- [P03 — Verify shared decision contracts across headless and live play](p03-verify-shared-decision-contracts-across-headless-and-live-play.md)
- [Q02 — Qualify the first complete deterministic featured matchup](q02-qualify-the-first-complete-deterministic-featured-matchup.md)
- [B01 — Play the featured matchup with legal generalist decisions](b01-play-the-featured-matchup-with-legal-generalist-decisions.md)
