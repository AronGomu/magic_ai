# U03 — Install and complete an accessible Linux featured match

## What to build

Deliver a packaged Linux client that supports the accepted match/replay flow under the target desktop.

Execution lane: Desktop and release. Linux development packaging, automated
Wayland runtime and keyboard paths, and selected AT-SPI controls validated.
Qualified featured play and manual screen-reader acceptance remain open.

## Acceptance criteria

- [ ] Install the package in a clean supported Linux environment and launch/import/play/export/reopen replay.
- [ ] Verify runtime Wayland behavior, keyboard navigation and screen-reader acceptance for required decisions.
- [ ] Finish usability fixes without leaking hidden information or changing policy behavior.
- [x] Preserve build/content identity and actionable failure diagnostics.

## Blocked by

- [U01 — Complete and export a human featured Izzet match](u01-complete-and-export-a-human-featured-izzet-match.md)
- [U02 — Recover an interrupted interactive match without freezing the client](u02-recover-an-interrupted-interactive-match-without-freezing-the-client.md)

## Linux packaging slice

The [installation report](../../docs/u03/INSTALLATION_REPORT.md) records the
package rebuild, isolated install, headless development play and replay, and
the checks still needed for featured Wayland acceptance. The archive and its
identity are recorded in the [receipt](../../docs/u03/validation-receipt.json).

The [Wayland validation](../../docs/u03/WAYLAND_VALIDATION.md) records the
packaged follow-up on the original Forest Creatures fixture, including the
integer keyboard input fix and independent checks of the U01 replay changes.
