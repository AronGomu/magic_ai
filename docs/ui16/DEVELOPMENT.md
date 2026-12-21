# Desktop integration · development receipt

**Development build `8d3591637841bbae47c627460ee04929bfd01be0`** on 21 December 2026. The baseline is `4a2a336bd59fcb64c7a26466d35203024cdc16e3`. This handoff covers the desktop client and the local Forest Creatures setup. Production admission and human acceptance have their own receipts.

| Decision | Evidence |
| --- | --- |
| Development workflow | Automated checks below, including both human seats and a fresh rematch |
| Featured Izzet play | [Blocked by qualification](FEATURED.md) |
| Human featured acceptance | [U01 remains open](U01.md) |
| Installed Linux accessibility | [U03 automated checks and remaining manual work](U03.md) |

## What changed during integration

- The Linux packager now includes the exact card index required by the editor and records its SHA-256. A build from tracked inputs caught the missing file. Historical revisions without the editor keep their original inputs.
- The result panels follow keyboard focus. At 800 × 600 with 150% text, the sideboard row previously extended below its panel. A [regression test](../../crates/mtg-desktop/src/client/baseline.rs) tabs from the main deck and checks the focused row, opens it and pages to the last entry. We also reached all 15 distinct entries in a test list for either seat. Expandable sections show the focused row's border.
- Import uses the body text height for its seven rows. With a 60-line list, the first and last entries remained reachable with Ctrl+Home and Ctrl+End. The previous height clipped the enlarged input.
- The target count appears above the choices. In [the screen test](../../crates/mtg-desktop/src/client/baseline.rs), the exact-count prompt changed from “Choose 2–2 targets” to “Choose 2 targets”. Ranges still show both limits. No action or focus identifier changed.
- Page Up and Page Down scroll the match summary, recorded answer or open log. [The compact replay test](../../crates/mtg-desktop/tests/gui.rs) checks that the answer moves while the frame stays fixed, including with Phases open. The compact card row leaves room for the hand label and count.
- Reopening a valid 13,029,250-byte Player 2 export exposed an overflow in the supervisor after a partial socket read. Each read now fits the remaining allowance. A [regression test](../../crates/mtg-desktop/src/worker_process/tests.rs) queues five bytes, reads three and verifies the next pass gets the other two. The same export reopened successfully. The worker identity changed, so the client and worker must come from the same build.
- The file selector and typed decision forms remain available. The integration retains the rules checks, card statuses and recording schema.

## Run conditions

Read the [focus policy](../TEST_FOCUS_POLICY.md) first. Each offscreen group had a new empty temporary home, private runtime and data paths, offline Cargo and a private network namespace. The harness removed host display, bus and compositor variables. It used in-process egui events, AccessKit and SwiftShader Vulkan. Cleanup removed the temporary runtimes. Installed window checks used [a separate headless Wayland environment](U03.md).

The build used Rust and Cargo 1.99.1 on x86-64 Linux. These commands summarize the test groups, which ran one at a time per build directory. The GUI-enabled suite used optimization level 2 with debug assertions and overflow checks enabled. Use the matching worker from the same target directory. Remove any override that points to another build. The graphical tests supply local input to the harness. Keep native windows off the host desktop.

```sh
unset MAGIC_DESKTOP_WORKER MAGIC_DESKTOP_PACKAGE_SOURCE
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
cargo fmt --all -- --check
cargo clippy --locked --offline -p mtg-desktop --all-targets --features gui-tests -- -D warnings
cargo test --locked --offline -p mtg-cards -- --test-threads=1
cargo build --locked --offline -p mtg-desktop --features gui --bins
cargo test --locked --offline -p mtg-desktop --lib
cargo test --locked --offline -p mtg-desktop --test selection --test live --test replay --test process_shutdown -- --test-threads=1
export CARGO_BUILD_JOBS=3 CARGO_PROFILE_TEST_OPT_LEVEL=2 CARGO_PROFILE_DEV_OPT_LEVEL=2
export CARGO_PROFILE_TEST_DEBUG_ASSERTIONS=true CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=true
export CARGO_PROFILE_TEST_OVERFLOW_CHECKS=true CARGO_PROFILE_DEV_OVERFLOW_CHECKS=true
export CARGO_PROFILE_TEST_CODEGEN_UNITS=16 CARGO_PROFILE_DEV_CODEGEN_UNITS=16
cargo build --locked --offline -p mtg-desktop --features gui-tests --bin mtg-desktop-worker
cargo test --locked --offline -p mtg-desktop --no-fail-fast --features gui-tests -- --test-threads=1 --nocapture
```

Formatting and strict Clippy passed. The card tests passed 189 cases. The default desktop build passed 21 library tests and 22 integration tests. With GUI tests enabled, all 24 integration targets, the library, four binaries and the documentation tests ran in serialized groups. 283 tests passed, with zero failures and no filters. The 64 ignored entries are child process fixtures that the supervisor tests run explicitly. The default and GUI builds share tests, so their totals overlap.

An unoptimized run of [the long Veil fixture](../../crates/mtg-desktop/tests/veil_live.rs) hit its 60-second wait on the original source, the tested revision and an earlier UI16 build at `4e5852a1b5d7`. Each worker was still running at turn 108, revision 2287, with no error or export. Every field shared by the three timeout reports matched. With optimization level 2 the fixture passed for both seats. The test source, timeouts, assertions and rules were unchanged. A separate diagnostic kept the unoptimized test executable and used the optimized worker. Both seats then completed within the existing time limit. The recordings and decision counts matched the optimized runs exactly. This diagnostic is excluded from the totals.

All 14 recording comparisons matched byte for byte across ordinary, inspected, rejected or recovered runs. The two UI16 builds also produced identical files for 26 GUI recordings and nine inputs or coverage reports across eight fixture groups.

## Same decisions, same results

Both the archived source and this candidate ran the controlled [Play test](../../crates/mtg-desktop/tests/play_gui.rs) against [Forest Creatures](../../fixtures/matches/forest-creatures.json), seed 1, human Player 1. The fixture SHA-256 was `56d49fbe90012bcc7740b39f8aa3d9db43ce9afe252f8e7df35b152a714be2e7`. Each binary verified its own recording. Both used match schema 1 and rules schema 60.

| Identity | Original | Integrated |
| --- | --- | --- |
| Local worker | `83ba3cdb022b62e14475fba06dee8192d6338c565683ac6e40212de4eda2d19b` | `ac7cd80f11f399fb24ffd0cfa0120cd3728823c6b948417ada480d9f8c7abbc1` |
| Recording SHA-256 | `53fc4ca02f78fe9e607509abce26f37e2ae0d0771a0e0cbb388a85250de98a2c` | `f5a74c2eed024f908d1cb425b1d54497a4ac44ee27ebdeb97cfc360f12c0f874` |

Both runs used 415 client choices, including three creature casts and 15 combat damage choices. Player 2 won both games. All 810 game decisions, 812 checkpoints, both players' observations, random tapes, sideboarding and results matched. Only the three `engine_source_hash` entries differed. The [fingerprint](../../crates/mtg-replay/src/rules.rs) includes Cargo.lock, which changed with desktop dependencies. The comparison excluded those entries only after native verification. The engine sources and test assertions were unchanged.

A second controlled run used Player 2, toggled inspection, made 481 UI choices, changed the sideboard, exported and stepped a replay. Rematch revalidated the original two Bears after the finished deck had four. A new Start was required. The old recording remained intact.

The [live worker checks](../../crates/mtg-desktop/tests/live.rs) replayed a separate three-game fixture with 1,132 decisions and 1,135 checkpoints. Ordinary and inspected runs with rejected commands were byte-identical across the default and GUI builds. SHA-256 was `e1e21a4ef23301ccf7cd58a716a51d5327b194f0ab17d5a76ab2522d5abb1f12`.

## Keyboard and failure checks

We captured 33 states at 800 × 600, 1100 × 960 and 1440 × 950 with 100% and 150% text. All 3,621 Tab stops across 198 views had a name and a focused control within its pane and viewport after scrolling. Twelve more captures checked both ends of a long import. Reduced motion was enabled for the navigation checks. These are control bounds and keyboard tests. They do not measure screen-reader speech or guarantee that long text fits without scrolling. The text scan flagged 69 labels at scroll edges. Tab navigation exposed 62 vertically and four when the hand scrolled horizontally. Two further labels were reachable by paging. The final message had a 0.125-point overlap in its text box. A pixel comparison against both wider windows showed the complete message.

- Holding a completed setup reply until after cancellation, an edit, Back or window close discarded it for both seats. Editing or cancelling allowed a fresh check.
- With inspection on and again after switching it off, the client discarded pending input on worker loss, Back and window close. Six fault cases checked process ownership, child reaping, no stale choice, no published replay and no invented score.
- Closing during export removed the supervisor's staging directory and an injected incomplete file without touching an unrelated file. The child tests also cover the opposite race, when publication finishes before shutdown. A verified file survives.
- An early rehearsal reported a missing staging directory. Its cause is unknown. A separate controlled probe compared eight ordinary cancellations with eight deliberate staging removals. Only deliberate removal reproduced the diagnostic. All sixteen preserved the existing destination, reaped the worker and allowed a fresh session.
- A stalled replay load could be cancelled and reopened with either inspection setting. Corrupt, incompatible and replaced files failed verification. The installed viewer retained its earlier verified cursor while the pending load was cancelled.

The extra focus, delayed-reply and worker interruption probes ran in disposable copies with the normal application code. They used synthetic observations, test channels or process IDs of owned test workers. They complement the committed regression tests. No game was launched on an external site.
