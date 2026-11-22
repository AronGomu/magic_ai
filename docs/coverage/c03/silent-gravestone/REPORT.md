# Silent Gravestone validation

Silent Gravestone is a colorless artifact with mana cost `{1}` and mana value
one. From base `b754cd49`, it supplies the last definition for three frozen
Hogaak Tempo variants. Each has two sideboard copies. Across the frozen pool,
18 copies appear in 12 sideboards. Selected definition coverage rises from
145 to 146 of 745 identities, and complete main-deck and sideboard definitions
rise from 318 to 321 of 1,595 variants.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-803815c5-12be-48b3-a101-f416c1ef9b7b.md) · [Compiled catalogue and roster audit](identity-a01.json)

| Frozen clause | Implementation |
| --- | --- |
| Cards in graveyards can't be the targets of spells or abilities | The shared legality check evaluates current objects and printed battlefield abilities at target selection and again at resolution. Tapping Gravestone leaves the prohibition in effect. Removing its printed abilities lifts the restriction. Player targeting and untargeted graveyard costs still work. |
| Pay four generic mana and tap. Exile this artifact and all cards from all graveyards, then draw | The shared tap-ability path pays and taps at announcement. At resolution, a single exile event includes the original battlefield object if present and the current cards in both graveyards. A destroyed source is included as a graveyard card and a bounced source stays in hand. The ability then uses the shared draw path with its locked controller. Stifle leaves the paid costs in place. |

The single normal face has zero keywords, generated objects, and special deck
limits. Tests exercise an unchoosable Lantern entry trigger, Ghost Vacuum and
Hearse activations, Surgical Extraction, an already-stacked spell and ability,
and Null Rod. A normal delve cast and Tormod's Crypt's player target exercise
the unaffected paths. Obstinate Familiar's draw prompt occurs after the exile
batch, and the opponent's Notion Thief redirects the draw. The bounded bot
policy selects and funds the activation when the opponent has a card in
their graveyard and the bot's library is nonempty.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Session tests](../../../../crates/mtg-runner/src/session/silent_gravestone_tests.rs)

## Pinned engines and replay

Forge and XMage matched the Rust rules projections for six windows in both
seats. The projections cover legal targets, the spell and activation on the
stack, paid mana, the tapped source, and public zones through resolution.
The windows cover a response entering a graveyard, empty graveyards, Stifle,
destruction, bounce, and draw redirection.
[Authored windows](../../../../fixtures/silent-gravestone/windows.json) · [Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

XMage's preliminary target candidates still include protected cards in ten
seat-specific runs. Its native target submission rejects those cards in both
seats while Gravestone is active. The adapter measures that check on copies
of the native game state and retains the preliminary list in the comparison.
The pinned test inventory found zero direct Silent Gravestone originals. Two
unchanged XMage originals passed with Relic of Progenitus, exercising
multi-graveyard exile and its triggers alongside draw.
[Engine pins](../../../../data/reference-engines.json) · [Comparison](comparison.json)

Two Rust runs produced 12 byte-identical stock recordings and projections.
The runner verified 112 checkpoints. The headless desktop reader verified 224
seat perspectives and 12 privileged inspection frames. Both readers rejected
an underpaid activation and an edited public life total. The desktop form
announced payment for the untargeted ability in both seats using
application-local AccessKit events in fresh offscreen egui contexts. All 71
offscreen form and replay tests passed.
Cargo and the headless native engine builds used the exclusive Git-common
`magic-ai-serial-build.lock` with private runtime directories and host display
and session endpoints cleared. The generated and historical coverage checks
verified the frozen inputs, 846 generated C03 files, and 94 archived source
bindings.
[Desktop tests](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json)

The regression runs passed 741 workspace library tests, 273 card, policy, and
replay tests, 31 older-path integration tests, and 35 coverage tests. Eight
workspace library tests were ignored. Formatting and all-target, all-feature
Clippy with warnings denied passed. The first integration run exposed a stale
live registry count of 191. The follow-up updated that test guard to 192 and
reran the integration suite. The receipt binds the runtime and the guard
follow-up to their respective revisions.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
- The pinned adapters compare pre- and post-resolution checkpoints. The pinned
  card implementations sequence source exile and the graveyard sweep in
  separate effects. Rust batches them per the frozen clause and preserves
  the following draw. Interactions that distinguish these event boundaries
  and native rechecks of already-stacked graveyard targets need review.
- The three variants still require production admission. A01 campaign
  qualification still requires complete paired matches, sideboarding,
  worker-count parity, and resume equivalence.
[A01 gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the final source revision in the receipt. The Rust runner reads retained
historical evidence from `artifacts/` and the pinned XMage tree from
`.tmp/references/xmage`. A linked worktree can use links to the primary
checkout's copies. The native runner defaults to the primary checkout's
reference trees, Maven toolchain, and offline dependencies. Set
`GRAVESTONE_REFERENCE_DEPS` to use another directory.

```bash
run=$(mktemp -d /var/tmp/gravestone-validation.XXXXXX)
tools/silent-gravestone/run-rust.sh "$run/rust"
tools/silent-gravestone/run-native.sh forge "$run/forge"
tools/silent-gravestone/run-native.sh xmage "$run/xmage"
python3 tools/silent-gravestone/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
