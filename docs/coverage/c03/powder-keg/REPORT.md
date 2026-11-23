# Powder Keg validation

Powder Keg is a colorless artifact with mana cost `{2}`, mana value 2, and
frozen Oracle identity `ca1144c2-49a3-49b4-9085-3094141769ea`. Its
definition supplies the last missing sideboard card for four frozen Hogaak
Tempo variants, each with one copy. Compared with `b754cd49`, the compiled
catalogue covers 146 of 745 selected identities, up from 145. The frozen
roster has complete main-deck and sideboard definitions for 322 of 1,595
variants, up from 318.
[Frozen owner ticket](../../../../tickets/parallel-implementation/selected/card-ca1144c2-49a3-49b4-9085-3094141769ea.md) · [Compiled roster audit](identity-a01.json)

The headless development worker loaded each of the four frozen card pools
in both deck slots, reached a human decision, and was reaped. The raw
archive includes the four exact configurations and their worker output.
[Validation receipt](receipt.json) · [Development fixtures](raw.tar.gz)

| Frozen clause | Behavior and evidence |
| --- | --- |
| Optional fuse counter at the beginning of your upkeep | The battlefield watcher follows the controller's upkeep. The untargeted trigger goes on the stack before the choice, and accepting or declining on resolution changes only the source's fuse count. Stifle prevents the choice. If the source leaves, its trigger resolves without a prompt. Recasting the same card gives it a fresh identity with zero fuse counters. The old trigger leaves it alone. Null Rod allows the trigger while blocking the activation. |
| Tap and sacrifice to destroy each artifact and creature with mana value equal to the source's fuse count | The activation has zero mana cost and is legal with priority, including the turn a noncreature Keg enters and during the opponent's upkeep. A tapped source or a newly controlled animated source cannot pay the tap cost. The sacrifice moves the source before players respond. The ability retains the departed source's fuse total through an exile replacement or a return to the battlefield. Stifle stops the sweep after both costs have been paid. |

The sweep uses each permanent's current types and mana value at resolution.
It selects the union of artifacts and creatures and passes those identities
to one destruction event. The stock cases cover values zero through two,
including Dryad Arbor and Engineered Explosives at zero, Ornithopter as
both an artifact and a creature, and a sweep with an empty result. Dauthi
Voidwalker exiles the opposing Torpor Orb with a void counter in the same
event that destroys the Voidwalker. The Rust type-change case makes a land
an artifact and removes both qualifying types from Ornithopter after
activation. It also covers artifact and creature tokens, hexproof, and
indestructible. Destruction uses the existing regeneration rules.
[Pinned rules](../../../../data/rules/MagicCompRules-20261106.txt) · [Rust Session tests](../../../../crates/mtg-runner/src/session/powder_keg_tests.rs)

Both seats exercise human submissions and the development bot. The bot
accepts the fuse by default and evaluates the activation using the same
type and mana-value filter as the rules engine. The paired tests reject
wrong-seat, stale, mismatched choice, and invalid sacrifice submissions
atomically. The offscreen form tests exercise accepting and declining
the fuse and paying the tap-and-sacrifice cost.
[Desktop form tests](../../../../crates/mtg-desktop/tests/decision_forms.rs) · [Focus policy](../../../TEST_FOCUS_POLICY.md)

## Pinned comparisons and replay

The authored windows cover the printed cast, the upkeep trigger and its
choice, the stack after paying the activation cost, and public zones after
resolution. Forge and XMage each matched 18 of 20 paired Rust projections.
Both engines matched all 20 final states. In the sacrifice-in-response
window, Rust resolves the old trigger with no pending choice once its
source has gone. CR 608.2d limits the decision to possible choices.
Forge and XMage offer a decline on resolution after the source has moved.
The raw archive retains this intermediate discrepancy in both seats and
the earlier adapter failures.
[Windows](../../../../fixtures/powder-keg/windows.json) · [Comparison](comparison.json) · [Raw evidence](raw.tar.gz)

The pinned test inventory yielded zero direct Powder Keg originals. Two
unchanged XMage originals passed. They cover a counter-based sweep using
a transformed permanent's mana value and Dauthi Voidwalker's graveyard
replacement. Other inventory hits involve different cards' phase
scheduling, proliferation, or AI deck choice.
[Engine pins](../../../../data/reference-engines.json) · [Validation receipt](receipt.json)

Two Rust runs produced 20 byte-identical recordings and projections. The
runner verified all 776 checkpoints. The headless desktop reader verified
1,552 seat perspectives and 20 explicit inspection frames. Both readers
rejected a changed fuse choice, an incorrect sacrifice, and an altered
last-known fuse count.
[Replay evidence](raw.tar.gz) · [Validation receipt](receipt.json)

The regression run passed 740 workspace library tests, 273 card, policy,
and replay tests, 71 offscreen desktop tests, 27 historical replay tests,
and 35 coverage tests. Formatting passed. Clippy passed with warnings
denied across all targets and features. The freeze and coverage audits
verified 846 generated C03 files and 94 historical source bindings.
[Validation receipt](receipt.json)

## Qualification still open

- Independent whole-card review and live desktop acceptance remain open.
  The missing-source prompt discrepancy is recorded for adjudication.
- The four Hogaak Tempo variants still require production play admission.
  A01 still requires full paired matches, sideboarding, worker-count
  parity, and resume equivalence.

## Reproduce

Use the implementation revision in the receipt. From a linked worktree,
make the primary checkout's historical archive inputs available under
`artifacts/` and its pinned XMage source at `.tmp/references/xmage`.
The native runner reads the primary checkout's reference clones, Maven
toolchain, and offline cache. Set `KEG_REFERENCE_DEPS` for an alternate
dependency directory. Cargo and Maven share Git's
`magic-ai-serial-build.lock`. Rust uses private runtime directories and
in-memory egui with application-local AccessKit events. The pinned
engines run headlessly with inputs and dependencies in private copies.
Host display and session endpoints are cleared.

```bash
run=$(mktemp -d /var/tmp/keg-validation.XXXXXX)
tools/powder-keg/run-rust.sh "$run/rust" target
tools/powder-keg/run-native.sh forge "$run/forge"
tools/powder-keg/run-native.sh xmage "$run/xmage"
python3 tools/powder-keg/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
