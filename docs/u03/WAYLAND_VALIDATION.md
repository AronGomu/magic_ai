# U03 packaged Wayland validation

U03 started from main `6399bf8f2a195543186c8d2877c2a4e7af9532f4`, which
includes the U01 client fixes. The test fixture was the repository's Forest
Creatures development match. The package was rebuilt from that main commit and
again from the keyboard fix at `efb18d68eb9873902492dc18a8806ba7b75e0cbb`.

## Test environment

Each native run used a fresh Bubblewrap namespace on Omarchy 4.5.0 with glibc
2.44. The namespace used a private home, runtime, PID, network and IPC
namespaces, private D-Bus and AT-SPI buses, read-only system libraries, and
read-only package files installed at `/package/Magic AI`. Launches used the
`/installed` symlink from `/home/test`. The runtime began empty with no host
display variables or sockets, system bus, input devices, or GPU devices. Sway
1.12 used the wlroots headless backend and Pixman with Xwayland disabled.
Lavapipe supplied Vulkan to the client. The compositor and Vulkan packages
were signature-checked and unpacked into scratch storage. No package was
installed on the host.

Sway IPC confirmed the empty workspace and mapped client PID, XDG shell and
focus before keyboard and AT-SPI input. `wtype` used the compositor's virtual
keyboard protocol, and `grim` captured only the headless output. An idle
virtual keyboard kept the seat's keyboard capability present between
commands. The AT-SPI driver inspected the installed client's accessible tree
and invoked its exported click actions on repeated game decisions. Each
namespace disposed of its own compositor, clients and buses. See the
[test focus policy](../TEST_FOCUS_POLICY.md).

## Runtime checks

- Entered two deck paths and a development test catalog with the keyboard.
  The package rejected both decks by the unknown card name. Selected
  **Development fixture**, verified its prefilled bundled path, reviewed the
  lists, and started the match. The client launched and later reaped the
  matching sibling worker.
- Tab and Enter or Space reached and activated play-first, mulligan,
  bottom-card selection and confirmation, keep, priority pass, attackers,
  blockers, combat damage, and sideboard controls during the development
  match. The driver used AT-SPI clicks for repeated decisions.
- The main build left the focused Forest count at 56 after two Down presses.
  egui's default integer step is 0.25 and individual steps rounded away.
  The fix uses one-unit steps for integer decision counts, keeps amounts
  bounded by their legal range, and labels the Phyrexian and damage-prevention
  counts for accessibility. Sideboard totals now reflect the edits in the
  same frame.
- The rebuilt package clamped Up at Forest's registered maximum of 56.
  Two Down presses changed it to 54, leaving a 58-card main deck and disabling
  **Submit sideboard**. Two Up presses on Grizzly Bears brought that count to
  4, restored the 60-card main deck, and enabled submission. Shift+Tab also
  moved between the labelled count controls. The exported match records
  54 Forest, 4 Grizzly Bears and 2 Craw Wurm for the human's edited main deck.
- Retried a replay export after colliding with an occupied filename. The
  occupied bytes and filename field bounds held, and the new path contained a
  complete recording with no staging directory. Opened the replay from the
  finished match, stepped one frame, and returned to the finished match.
- In the standalone viewer, Enter submitted a schema-0 file and reported
  the supported schemas and recovery guidance. Enter then opened a valid
  recording. Space on focused **Next** advanced one frame with playback
  stopped. Right, Left, Home and End reached the expected frames. A separate
  launch opened the earlier U01 recording from the command line, and the
  keyboard-operated **Jump to a game** combo box reached game two.
- On a game frame, the AT-SPI **Private inspection** action revealed the
  opposing hand and a second invocation restored the hidden view.
- At displayed frame 711 of the original U01 recording, both packages ran at
  1500×960. The original U03 package positioned the Craw Wurm and two Forests
  on the same row as seven earlier cards, past the opposing battlefield's
  available width. The 6399bf8f package placed those three cards at
  `(33,335)`, `(183,335)` and `(333,335)`. Headless screenshots and AT-SPI
  bounds record the same replay position in each package.

The fixed-package recording contains 341 human game actions and three human
match decisions across a 0–2 match. The packaged headless client independently
verified the recording at match frame 0, game 2 checkpoint 0, and final match
frame 742. The standalone viewer displayed 743 frames.

These are automated runtime and accessibility API checks for the development
fixture. Manual Wayland use, screen-reader announcement and interaction, and
qualified featured import and play still need acceptance.

## Scoped regressions

All 37 tests passed across nine desktop test targets. These included
the complete app-local match with keyboard sideboard edits and verified
recording, replay loading and cancellation, and worker shutdown.
Clippy with warnings denied, formatting, and the diff check passed.

## Raw evidence

The run directory is
`/home/aron/Projects/Magic_AI/artifacts/u03-wayland-6399bf8f.FACwNu/`.
It contains both rebuilt archives, the setup and input scripts, package
checksums and runtime identities, native Wayland protocol and Sway logs,
screenshots, AT-SPI trees, the recordings, diagnostics, and the
`build-lock.log`. The `sandbox.sh` launcher and `drive.py` driver
record the isolation and input checks. `match-07.log` and its screenshot
retain the reproduced count defect. `fixed-match.log` and
`fixed-diagnostic.log` cover the successful rerun. Earlier logs retain
the harness setup attempts, including the private bus's account lookup and
the virtual keyboard seat capability disappearing between commands.
The abbreviated package and test results are in the
[Wayland receipt](wayland-receipt.json).
