# Wail of the Forgotten validation

Wail of the Forgotten is a blue and black sorcery with mana cost `{U}{B}` and
mana value 2. Its frozen Oracle ID is `030b5408-f216-43e4-8593-f78d22821876`.
The compiled catalogue adds one definition to the `5420fe08` base,
bringing selected definition coverage to 142 of 745 identities. The
registration completes definitions for five Hogaak Tempo variants, bringing
A01 definition coverage to 282 of 1,595 variants. Wail appears in 16 frozen
variants, with 26 main-deck copies and one sideboard copy.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-030b5408-f216-43e4-8593-f78d22821876.md) · [Identity and A01 audit](identity-a01.json)

## Rules and decisions

| Frozen paragraph | Implementation and focused checks |
| --- | --- |
| Descend 8 | The caster announces one mode below eight permanent cards in their graveyard. At eight they may choose any nonempty subset of the legal modes, each at most once. Dryad Arbor counts as one card. An instant and the opponent's graveyard do not contribute. Staged mana activations follow the mode choice. A separately activated Lotus Petal can contribute before casting. The modes stay on the stack if the graveyard later changes. |
| Return target nonland permanent | Either controller's nonland permanent can qualify. The game checks the battlefield identity, current characteristics, and source-aware protection at announcement and again when resolution starts. The selected permanent returns to its owner's hand with a fresh identity. |
| Target opponent discards a card | The target must be the caster's opponent. A targeted opponent with an empty hand is legal. When cards are available, that player sees and chooses from their own hand. The caster sees the public zone change after the discard. |
| Look at the top three cards | The caster privately sees up to three cards and selects exactly one when available. The caster orders the remainder for the graveyard. The cards move as one batch through the shared replacement system. Taking the card directly into hand bypasses draw replacements. An empty library produces no choice and the spell completes. |

The engine checks all announced targets before applying any mode. If all
announced targets become illegal, the spell leaves the stack without
resolving. Otherwise the still-applicable modes resolve in printed order.
The all-mode case returns a creature first, then the opponent can discard
that same creature, then the caster sees the library choice. A spell copy
keeps the announced modes and can retarget each slot. A copy of the card
cast under a permission makes its own mode choices and checks descend.
A single normal face and the ordinary deck limit suffice for this card.
The printed effects use existing return and discard instructions and
require no new game objects.
[Comprehensive Rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Session tests](../../../../crates/mtg-runner/src/session/wail_of_the_forgotten_tests.rs) · [Offscreen form tests](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned engines

Forge and XMage each ran all nine authored windows in both caster seats
with zero failures or skips. The projections compare legal modes and target
candidates, the announced modes and targets, mana paid, the two resolution
choices, and final battlefield, graveyard, hand, library size, life, and
stack. They cover one mode below the threshold, two and three above it,
partial and complete target invalidation, an empty opponent hand, and
libraries of zero through three looked-at cards.
[Windows](../../../../fixtures/wail-of-the-forgotten/windows.json) · [Engine pins](../../../../data/reference-engines.json) · [Field-by-field comparison](comparison.json)

XMage matched all 18 Rust projections. Forge matched eight exactly. In the
other ten, the sole difference was the reveal callback for the kept card.
The pinned Forge script sets `ChangeValid$ Card`, which causes its dig
effect to reveal the kept card to the opponent. Rust follows the frozen
Oracle's private look and direct move to hand. The discard choices and
public zone outcomes agree in all 18 Forge projections.
[Forge adapter](../../../../tools/wail-of-the-forgotten/forge/MagicAiWailTest.java)

The pinned test-source searches found no direct Wail originals. XMage's
three unchanged `StarvingRevenantTest` cases passed. They apply the same
eight-card threshold through a draw trigger and exercise surveil
partitions. The authored Wail windows cover the conditional modal cast
and private one-card selection. The archive retains the initial XMage
Java 8 compile failure and the intermediate adapter run that sampled the
mode menu before clearing its default selection.
[Native harness](../../../../tools/wail-of-the-forgotten/run-native.sh) · [Raw evidence](raw.tar.gz)

## Replay and focus isolation

Two Rust runs produced 28 byte-identical stock recordings and 18
byte-identical projections. The runner verified 186 checkpoints. The
headless desktop reader verified 372 seat perspectives and 28 privileged
inspection frames. Both readers rejected a duplicate mode, a duplicated
library selection, and a tampered second-seat observation. The Rust
Session suite also strictly replayed the two custom copy fixtures in
both seats.

The offscreen form suite uses application-local AccessKit input in fresh
in-memory egui contexts. It exercised three-mode announcement, required
targets, the staged handoff to payment, opponent discard, and private
library selection. The test processes used the shared Git-common
`magic-ai-serial-build.lock` and private runtime directories with host
display, desktop session, and compositor endpoints cleared. The first
workspace regression run exceeded the Unix socket path limit in the
desktop worker fixtures. The rerun uses a short, private temporary path.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) · [Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

The rerun passed 722 workspace library tests, 273 card, policy and replay
tests, 68 headless desktop tests, and 27 historical replay tests. Eight
worker child fixtures were ignored by the test runner and launched by
their supervisor tests. Formatting, all-target and all-feature Clippy
with warnings denied, 35 coverage tests, the frozen-pool check, and all
846 C03 generated-file checks passed. The historical coverage audit
verified 94 archived inputs. The frozen data, owner tickets and generated
admission records matched the base bytes.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
- The staged sacrifice, copy, hexproof, and interacting graveyard replacements have Rust evidence. The pinned comparison covers the shared windows listed above.
- The five definition-complete variants still need production play admission. The A01 campaign gate still requires paired frozen matches, sideboarding, worker-count parity, and resume equivalence.

## Reproduce

Use the project source revisions in the receipt. From a linked worktree,
expose the primary checkout's historical inputs at `artifacts/` and the
pinned XMage source at `.tmp/references/xmage`. The native runner uses the
primary checkout's reference clones, Maven toolchain, and offline cache.
Set `WAIL_REFERENCE_DEPS` to select another dependency directory.

```bash
run=$(mktemp -d /var/tmp/wail-validation.XXXXXX)
tools/wail-of-the-forgotten/run-rust.sh "$run/rust" target
tools/wail-of-the-forgotten/run-native.sh forge "$run/forge"
tools/wail-of-the-forgotten/run-native.sh xmage "$run/xmage"
python3 tools/wail-of-the-forgotten/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
