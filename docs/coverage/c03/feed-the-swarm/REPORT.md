# Feed the Swarm C03 and A01 validation

On `5420fe08`, Feed the Swarm completes the definitions for **seven frozen
variants**, six Hogaak Tempo and one Dimir Tempo. The compiled catalogue
covers **142 of 745** selected identities, up from 141, and **284 of 1,595**
definition-complete variants, up from 277. The card accounts for 17 sideboard
copies across 13 variants. The audit retains the seven exact variant IDs and
the definition gaps in the other six. [Compiled roster and frozen Oracle audit](identity-a01.json)

## Rules and cast

The frozen card is a black sorcery with printed cost `{1}{B}` and mana
value 2. It has one face and one rules paragraph, with no keywords, additional
costs, deck-limit exceptions, or generated objects. The cast uses the normal
target and staged mana decisions. The shared predicate checks the current
controller and current card types at announcement and resolution, including
normal targeting restrictions. An opposing creature land qualifies.
A permanent stolen by the opponent qualifies while they control it.
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs) ·
[Targeting and resolution](../../../../crates/mtg-core/src/game.rs) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

For a legal target, the spell attempts destruction before applying life
loss. It uses the mana value of the same object if it stays in play or the
last battlefield value if it leaves. Indestructible and regeneration still
produce life loss. An illegal sole target prevents both instructions.
Losing life uses the shared life-total path and can end the game after
the spell finishes resolving. The resolution test changes a target's mana
value from zero to five after casting. The caster loses five life once the
copy leaves, even with a life-payment prohibition.
[Copied mana-value regression](../../../../crates/mtg-core/src/game/destruction/tests.rs) ·
[Paired Session assertions](../../../../crates/mtg-runner/src/session/feed_the_swarm_tests.rs)

## Pinned native comparisons

| Window | Result in both seats |
| --- | --- |
| Opposing types | Grizzly Bears, Blood Moon, and Dryad Arbor are offered. The friendly creature and enchantment and the opposing Lotus Petal are excluded. The Bears go to the graveyard and the caster loses two life. |
| Enchantment | Blood Moon goes to the graveyard and the caster loses three life. |
| Creature land | Dryad Arbor goes to the graveyard with zero life lost. |
| Indestructible | Darksteel Gargoyle stays on the battlefield and the caster loses seven life. |
| Regeneration | Mending Touch preserves the same Bears, tapped, and the caster loses two life. Rust uses the shared regeneration effect in a test-only definition. |
| Graveyard replacement | Leyline of the Void routes the Bears to exile and the caster loses two life. |
| Target left | Lightning Bolt destroys the Bears first. The resolving Swarm has an illegal target and the caster loses zero life. |
| Gained hexproof | Lazotep Plating protects the Bears. They stay on the battlefield and the caster loses zero life. |

Forge and XMage each matched all 16 authored projections. The comparison
captures candidates, mana paid, stack changes, life totals, target zone
identity, and the state after any response. The pinned Forge census found
no direct original. The only pinned XMage original uses Ink-Treader Nephilim
and is marked `@Ignore` upstream. The pinned XMage card code applies life
loss before destruction. Its order differs from the printed instructions.
The shared checkpoints bracket resolution.
[Comparison](comparison.json) · [Shared fixtures](../../../../fixtures/feed-the-swarm/windows.json) ·
[Reference pins](../../../../data/reference-engines.json) · [Raw results and source excerpts](raw.tar.gz)

## Session and replay

Both caster seats used the ordinary staged flow. They rejected wrong actors,
stale revisions, friendly and out-of-zone targets, missing and insufficient
funding, and sorcery casts off-turn or with a spell on the stack. The control
and type cases used test-only responses to change an existing object's
eligibility. The development bot funded a legal cast and passed when the next
Swarm had no targets. The paid cast always leaves the caster's life unchanged
through announcement.

Two independent Rust runs produced 26 byte-identical recordings,
including 20 with the stock definitions, and 16 identical projections.
Strict replay compared both seat observations and verified hidden hand and
library identities stayed private. The headless readers verified
94 checkpoints, 188 player perspectives, and
20 inspector frames. Both rejected a player substituted as the
announced target and a modified second-seat observation.
[Replay and validation receipt](receipt.json) · [Raw recordings](raw.tar.gz)

The workspace library suites passed 721 tests with 8 ignored. The card, policy, and replay suites passed 273. The headless desktop suites passed 67 and the historical runner suites passed 27. Formatting, all-target and all-feature Clippy with warnings denied, and 35 coverage tests passed. The frozen pool, 846 generated C03 files, and 94 historical source bindings verified.

The runs used the Git-common `magic-ai-serial-build.lock`, private runtime
directories, and cleared host display and session variables. The Java
adapters used headless JVMs with disposable pinned source trees. Desktop
form checks used in-memory egui and application-local input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

## Remaining gates

Independent whole-card review and live human desktop acceptance remain open.
Native reference review still needs a disposition for the pinned XMage
ordering discrepancy and the skipped Ink-Treader original. The seven newly complete
variants still need production admission and A01 qualification, including
paired frozen matches, exact sideboarding, worker-count parity, and
resumed-trace equivalence.
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-5825997b-10d7-4a36-972c-a80ddd90b8ed.md) ·
[R01 reference gate](../../../../tickets/parallel-implementation/r01-resolve-retained-cross-engine-rule-disagreements.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the source commit in the receipt. In a linked worktree, expose the
primary checkout's preserved `artifacts/` and `.tmp/references/xmage` for
the historical verifier. The native runner defaults to the primary checkout's
reference clones and Maven cache. Set `SWARM_REFERENCE_DEPS` to use another
cache.

```bash
run=$(mktemp -d /var/tmp/feed-the-swarm-validation.XXXXXX)
tools/feed-the-swarm/run-rust.sh "$run/rust" "$run/target"
tools/feed-the-swarm/run-native.sh forge "$run/forge"
tools/feed-the-swarm/run-native.sh xmage "$run/xmage"
python3 tools/feed-the-swarm/audit.py compare \
    "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
