# Hogaak, Arisen Necropolis C03 and A01 validation

Hogaak is registered against the frozen Oracle. The compiled registry rises
from 138 to **139 of 745 selected identities** on base `dcc083ca`. Hogaak
appears in 154 frozen variants with 561 main-deck and 10 sideboard copies.
The registry contains all definitions for 205 of 1,595 variants. Exactly
71 Hogaak Tempo variants now need just Dryad Arbor and Dark Matter
Manipulator to complete their definitions. Both cards are tracked separately.
[Compiled catalogue audit and exact variant IDs](identity-a01.json) ·
[Hogaak Tempo gate](../../../../tickets/parallel-implementation/selected/deck-10.md)

## Frozen card and casting

Oracle identity `97acd977-164d-49d5-b3a1-72e0d75c9016` is a black and
green legendary 8/8 Avatar with trample and mana value 7. The printed cost
is {5}{B/G}{B/G}. The four audited clauses grant own-graveyard casting,
forbid spending mana on the cast, apply convoke and delve to the locked
cost, and permit trample damage. The card has no targets, generated
objects, or deck-limit exception.
[Frozen Oracle and rule hashes](identity-a01.json) ·
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-97acd977-164d-49d5-b3a1-72e0d75c9016.md)

The shared matcher covers the two hybrid symbols with distinct untapped
black or green creatures under the caster's control. Other untapped
creatures, including colorless and newly entered creatures, can cover
generic symbols. Delve covers only generic symbols and uses other cards
from the caster's graveyard. The engine moves the spell to the stack
before locking its total cost and collecting payment. It checks eligibility after staged mana
abilities, so a sacrificed Lotus Petal can enter the graveyard and
provide a delve card. Mana produced this way stays in the pool. The
desktop and development bot use the same validated payment.
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt) ·
[Wizards release notes](https://magic.wizards.com/en/news/feature/modern-horizons-release-notes-2019-05-31) ·
[Shared payment path](../../../../crates/mtg-core/src/game/creature_payment.rs)

## Paired native comparisons

| Window | Convoke payment | Delve payment |
| --- | --- | --- |
| Hand, mixed payment | Black, green, and one colorless creature | Four cards |
| Graveyard, all generic paid by delve | Two green creatures | Five cards |
| Graveyard, all symbols paid by convoke | Two green and five colorless creatures | Zero cards |
| Graveyard, Damping Sphere tax | Black, green, and one colorless creature | Five cards |

Each engine casts in both seats. The projections capture the stack and
entry, tapped creatures, remaining graveyards, exile, and floating mana.
Both floated colors survive the cast and resolution. The native harnesses
verify a new zone identity using Forge timestamps and the XMage zone
change counter.
[Shared windows](../../../../fixtures/hogaak/windows.json) ·
[Exact projections and deltas](comparison.json) · [Engine pins](../../../../data/reference-engines.json)

Pinned Forge matched 8 of 8 windows and pinned XMage matched 8 of 8. The pinned Forge test-source search found no direct Hogaak original. XMage’s two direct Hogaak originals in `ConvokeTest` passed unchanged. The archive preserves the source checks, JUnit results, and draft harness failures.
[Native harness and selectors](../../../../tools/hogaak/run-native.sh) · [Raw evidence](raw.tar.gz)

## Session, replay, and desktop

Both seats reject bad allocations, duplicate or ineligible payment
objects, the cast source as a delve card, wrong actors, and stale
revisions. Grafdigger's Cage prevents the graveyard cast while preserving
the hand cast. Countering Hogaak leaves the original costs paid and
allows a later legal cast using its new graveyard identity. The legend
rule and a lethal-first trample assignment run through ordinary decisions.
The bot stages Lotus Petal for delve, and the desktop form distinguishes
the graveyard cast from escape.
[Session tests](../../../../crates/mtg-runner/src/session/hogaak_tests.rs) ·
[Headless form tests](../../../../crates/mtg-desktop/tests/decision_forms.rs)

Two runs reproduced 14 strict Session recordings and eight projections byte for byte. The runner verified 120 checkpoints. The headless desktop reader verified 240 seat perspectives and 14 inspector frames. Both readers rejected a duplicate convoker and an altered second-seat observation.

The workspace library suites passed 707 tests with 8 ignored. The card, policy, and replay suites passed 273. The desktop form and replay suites passed 67, and the historical runner suite passed 27. Formatting, strict all-target and all-feature Clippy, 35 coverage tests, the frozen pool, the generated C03 check, and the preserved historical coverage check passed.

The runs used the Git-common `magic-ai-serial-build.lock`. They cleared
host display and session variables and used private runtime directories.
Maven used disposable pinned source trees in headless JVMs. The form tests
used in-memory egui and application-local AccessKit input.
[Test focus policy](../../../TEST_FOCUS_POLICY.md) ·
[Validation receipt](receipt.json) · [Raw evidence](raw.tar.gz)

## Remaining gates

C03 still needs independent whole-card review and live desktop acceptance.
The 71 variants still need the two sibling definitions and production
play admission. A01 still needs paired frozen matches, exact
sideboarding, worker-count parity, and resumed-trace equivalence.
[C03 card gate](../../../../tickets/parallel-implementation/selected/card-97acd977-164d-49d5-b3a1-72e0d75c9016.md) ·
[A01 campaign gate](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

Use the project commits recorded in the receipt. For a linked worktree,
expose the primary checkout's historical inputs at `artifacts/` and
`.tmp/references/xmage`.
The native runner uses the reference clones and the Maven cache under
the primary checkout's `.tmp`, with `HOGAAK_REFERENCE_DEPS` available for
another cache location.

```bash
run=$(mktemp -d /var/tmp/hogaak-validation.XXXXXX)
tools/hogaak/run-rust.sh "$run/rust" target
tools/hogaak/run-native.sh forge "$run/forge"
tools/hogaak/run-native.sh xmage "$run/xmage"
python3 tools/hogaak/audit.py compare "$run/rust" "$run/forge" "$run/xmage" "$run/comparison.json"
```
