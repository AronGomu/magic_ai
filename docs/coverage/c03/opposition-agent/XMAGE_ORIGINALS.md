# Opposition Agent pinned XMage originals

Project base revision `2d829dac`. XMage revision
`688ee53a9a2dc4646bf0588cd900f2ab91ca45e8`.

An isolated, headless Maven run of the unchanged `OppositionAgentTest`
and `TakeControlWhileSearchingLibraryTest` classes passed six tests.
The pin skipped two methods. Both Opposition Agent methods passed,
including the Donate control-transfer original. The skipped methods were
`test_UnderControlMustUseTestCommandsCorrectrly` and
`test_CastCardWhileSearchingLibrary_TakeControl`.

The Rust translation of `OppositionAgentTest.test_ReplacementEffect`
uses the upstream starting cards and first-turn upkeep and combat steps
in both seat orientations. The searching player pays blue for Mystical
Tutor. The Agent's controller finds the only Lightning Bolt and later
casts it from exile with blue mana. At beginning of combat, the target
has 17 life, both Islands are tapped, and both spell cards are in their
owner's graveyard. Strict replay verifies each submitted decision and both
seat observations. XMage's harness confirmation for changing decision
controller has no Rust action equivalent.

The printed Mystical Tutor companion is scoped to the original fixture.
The reusable typed search lets the chooser see the private search window,
select only the requested card types, or decline before the mandatory
shuffle. An ordinarily selected card is revealed and placed on top.

Run `cargo test --locked --offline -p mtg-runner --lib search_exile`
under the shared build lock. Set `SEARCH_EXILE_EVIDENCE_DIR` to an existing
directory to export the strict recordings.

The Donate original still needs a Rust translation with both printed
targets and its precise control-transfer assertions. The other class uses
Buried Alive and additional control-during-resolution cases. Fresh Forge
comparisons, combined-zone search boundaries, independent whole-card review,
live desktop acceptance, production admission, and A01 campaigns remain open.
