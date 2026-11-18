# U01 development-client validation

The development slice starts at main `ba5d49a4`. Qualified featured import and
play, an actual manual acceptance session, and Wayland and screen-reader
acceptance remain pending. This receipt covers the original Forest Creatures
fixture and the existing U03 package. It adds no card or deck qualification.

## Isolation and identity

The package archive at
`/home/aron/Projects/Magic_AI/artifacts/u03-70c44d4/magic-ai-linux-x86_64.tar.gz`
matched the U03 receipt's SHA-256
`cf02c761a246a145bdf7e0db63151516f6b883faa52d8f15b750fe7760040d1b`.
All packaged member checksums and all four `--version` probes matched. The
installed fixture was byte-identical to `fixtures/matches/forest-creatures.json`
(SHA-256 `56d49fbe90012bcc7740b39f8aa3d9db43ce9afe252f8e7df35b152a714be2e7`).
The installed `mtg-desktop --check-development` reached a human choice and
reaped its sibling worker.

The existing U02 X11 harness and extracted Xvfb tools provided two fresh
authenticated virtual displays, `:24033` for the release package and `:23322`
for the patched local build. Each had an empty root, a rejected unauthenticated
probe, disabled TCP, fresh HOME/cache/runtime and only its own X11 socket.
Client and helper inherited a sanitized environment and the bundled sibling
worker was resolved without an override. The driver checked server PID lock
ownership and client window PID before every XTest input or XGetImage capture.
All Tab, Enter, Space, navigation, text and mouse input stayed on the private
display. Both displays, windows and observed workers were reaped, and their
X11 socket, PID lock and runtime entries were absent at cleanup. Offscreen tests
used an egui context with app-local input and a private HOME/cache/runtime/TMPDIR.
See the [test focus policy](../TEST_FOCUS_POLICY.md).

## Installed package flow

- Entered deck and catalog paths using the keyboard, tabbed to **Load and
  validate**, and submitted with Enter. Both decks reported the unknown card by
  name and showed how to correct admission. The empty catalog was a negative
  input. Selected and started the packaged development fixture from review.
- The first completed playthrough exercised mulligan and bottom-card selection
  and a sideboard edit to 54 Forest and 4 Grizzly Bears. The first publish attempt
  to an existing file was rejected. The rejection appeared in the header and
  moved the filename field. The automated retry clicked the old position and
  its Tab/Enter sequence returned to the match picker before a new file could
  be saved. Screenshots and commands for that attempt are retained.
- The repeat reached a 0–2 result in two games. The saved session contains 332
  human game actions, including 16 land plays, 16 attacker declarations,
  12 blocker declarations and 12 combat-damage submissions, plus two play-first
  choices and a human sideboard submission that kept the registered main deck.
  The human kept both opening hands in this repeat.
- Used the filename field, Tab and Enter to retry an occupied destination and
  then save to a new path. The occupied file kept its original bytes. The new
  file was complete and decodable on the first successful read, and the staging
  directory had been removed by the time it was checked. This is the ordinary
  publish path. Interrupted publication evidence is in [U02](../U02.md).
- The installed headless diagnostic deterministically reopened the saved file
  at match frame 0, game 2 checkpoint 0 and match frame 710. The installed
  client reopened it through **Open replay** and navigated by Right, End and
  Home from displayed frame 1 to 2, 713 and 1. The final recording is 8,103,293
  bytes with SHA-256
  `3b71c21c2fe344da44f5e65e37ccda41230bfc35fdadb0411d2d0f447125e02d`.

## Patched flow

- At displayed frame 711 of the same recording, game 2 turn 16 combat damage,
  the package clipped the eighth opposing permanent and hid the final two.
  The patched view wraps the Craw Wurm and two Forests onto a second row.
  The screenshot pair shows the same position and decision context.
- In the replay viewer, clicked the path field and pressed Tab three times to
  focus **Next** at frame 1. Space started playback in the package. In the
  patched viewer it activated Next once, advancing to frame 2 with playback
  still stopped. End and Left also stepped to the expected positions. Private
  inspection revealed the opposing hand on request and hid it again when
  turned off. The live worker checks independently compare bot choices with
  and without inspection.
- Used Enter from the recording path field to submit a schema-0 recording. The
  patched viewer reported the expected schemas and advised using the build that
  created an incompatible recording. Enter from the same field opened the
  valid package recording on retry. The old package needed the Open button
  after editing the path.
- The finished match now displays save errors beside the save button. The
  app-local complete-match test checks that a collision preserves the occupied
  file and keeps the filename field at its original position before retrying.

## Raw evidence and reproduction

Raw run files are under
`/home/aron/Projects/Magic_AI/artifacts/u01-ba5d49a4/`.
`native-base/receipt.json` and `native-fixed/receipt.json` have the exact Xvfb
and application launches, PID and display checks, input coordinates and keys,
and closure. The adjacent command/result directories, controller sources, logs,
screenshots, fixture checks, binary hashes, exported recording and diagnostic
JSON are preserved there. `battlefield-comparison.png` shows the package above
the local build at the same replay position. Paths in the raw logs refer to the
original scratch run, `/tmp/u01.onWQSH`.

Run native checks only under the focus policy, with an explicit fresh isolated
display and the verified Xvfb harness. To independently verify the package's
export headlessly, use its `bin/mtg-desktop` and the retained recording:

```sh
bin/mtg-desktop /home/aron/Projects/Magic_AI/artifacts/u01-ba5d49a4/native-match.json --frame 0
bin/mtg-desktop /home/aron/Projects/Magic_AI/artifacts/u01-ba5d49a4/native-match.json --game 2 --checkpoint 0
bin/mtg-desktop /home/aron/Projects/Magic_AI/artifacts/u01-ba5d49a4/native-match.json --frame 710
```

## Scoped tests

Thirty-seven distinct tests passed across `client_gui` (3), `gui` (5),
`live` (4), `process_shutdown` (1), `replay` (9), `decision_forms` (7),
`play_gui` (3), `replay_process_gui` (1) and `selection` (4).
The final app-local complete-match check used the original fixture and recorded
606 choices, 3 creature casts, 15 combat-damage choices and 2 games. It
mulliganed, bottomed cards, edited the sideboard, checked overwrite rejection,
retried the save, verified and reopened the recording, and returned to the
completed match. The final replay-process test cancelled a blocked load and
opened a fresh verified recording with Enter.

The build passed `cargo build --offline -j 8 -p mtg-desktop --features gui-tests
--bins`, `cargo clippy --offline -j 8 -p mtg-desktop --features gui-tests
--tests --bins -- -D warnings`, `cargo fmt --all --check` and
`git diff --check`. Rust 1.99.1 built the four local binaries. The test command
used the same Cargo package and feature flags, `--test` for each named target,
and `-- --test-threads=1 --nocapture`. The complete invocations, exits and
superseded attempts are in `build-final.log` and `build-attempt-0*.log`.
The first offscreen attempt needed an explicit Cargo cache path. Later retries
corrected stale replacement test labels, bounded the repaint loop after Enter,
and waited for the export retry acknowledgement before checking its result.
The shared serial BUILD lock was released after validation.
