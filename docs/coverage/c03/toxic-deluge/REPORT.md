# Toxic Deluge validation

Toxic Deluge is registered as a black sorcery with printed cost `{2}{B}`
and mana value 3. The definition binds both frozen Oracle paragraphs for
`afaef788-34d1-460b-b884-9d7ae6ddeb18`. The face has no keyword, alternate
face, generated-object dependency, or deck-limit exception.
[Definition](../../../../crates/mtg-cards/src/spells_tokens_family.rs) ·
[Frozen C03 record](../../../../tickets/parallel-implementation/selected/card-afaef788-34d1-460b-b884-9d7ae6ddeb18.md) ·
[Oracle and rules hashes](identity-a01.json)

The shared untargeted cast prompts for X and locks the total mana cost
before funding. The cast validates X life after mana abilities run and
charges the life when the cast commits. Life payment stays due if a
permission waives the mana cost. Zero is legal even under a life-payment
prohibition, and paying one's entire life total can end the game before
the spell resolves. Countering the spell leaves the paid life spent.
The announced value uses the existing unsigned 16-bit X field, whose full
range was tested. Life totals above 65,535 permit choices beyond that
field's capacity under the tabletop rules.
[Cast and resolution](../../../../crates/mtg-core/src/game/resolution.rs) ·
[Shared funding](../../../../crates/mtg-core/src/game/mana_payment.rs) ·
[Wizards’ card rulings](https://magic.wizards.com/en/news/feature/modern-horizons-3-release-notes) ·
[Pinned comprehensive rules](../../../../data/rules/MagicCompRules-20261106.txt)

Resolution applies a layer 7c modifier to the creature identities on the
battlefield at that moment. Creatures with zero or negative toughness
move in the same state-based action, including a creature with
indestructible. Surviving creatures regain their stats at cleanup, and
late entrants and permanents first animated later retain their normal
stats. A copy put directly onto the stack uses the original X and incurs
no life payment. The desktop form carries X through mana staging, and the
bot chooses the smallest affordable X at the best positive creature-count
advantage within its heuristic.
[Continuous effects](../../../../crates/mtg-core/src/game/continuous.rs) ·
[Bot policy](../../../../crates/mtg-policy/src/controlled.rs) ·
[Session cases](../../../../crates/mtg-runner/src/session/toxic_deluge_tests.rs) ·
[Desktop form](../../../../crates/mtg-desktop/tests/decision_forms.rs)

## Pinned comparisons

Forge and XMage each matched all ten Rust seat windows. The projections
check printed mana value, the life choice bound, cast availability, X,
mana spent, target count, life, stack size, graveyards, and creature
stats and marked damage. Both native adapters drive their pinned
printed abilities.
[Fixture](../../../../fixtures/toxic-deluge/windows.json) ·
[Checkpoint comparison](comparison.json) ·
[Native references](../../../../data/reference-engines.json)

| Window | Observed result |
| --- | --- |
| Zero | The caster pays three mana and zero life. Creatures keep their stats. |
| Temporal | Two Soldiers enter in response. Both Bears, both Soldiers and Darksteel Gargoyle die. Both Craw Wurms become 3/1. A later Ornithopter enters at 0/2. Cleanup restores both Wurms to 6/4. |
| Countered | The caster pays two life and three mana. Counterspell puts Toxic Deluge in the graveyard. No creature stats change. |
| Short mana | The caster can announce X but cannot fund `{2}{B}` with two Swamps. |
| Off turn | Sorcery timing prevents a cast with three untapped Swamps. |

XMage ran its direct `PayXLifeTest#testToxicDeluge` and
`TheGitrogMonsterTest#controlChange` originals and the related
`InfestTest#testMassBoostEffectLocked`. All three passed at the pin.
The first tests payment and toughness, the second includes a creature
land and a change of controller, and the third checks the fixed set.
The recorded source census also found a Verrak activated-ability
test that uses the same life cost class. The Forge source census returned zero direct originals. The authored comparison establishes parity for the
five listed windows. The broader upstream applicability review is open.
[Native runners and adapters](../../../../tools/toxic-deluge) ·
[Native reports and original source census](raw.tar.gz)

## Replay, coverage and preservation

The Rust-only seat pairs cover Ancient Tomb funding and rejection
atomicity, Thalia's mana increase, exact-life game loss, a successful
bot cast, the zero-payment prohibition exception, a free card-copy
cast, a stack copy, creature-type changes before and after resolution,
and X at the upper edge of the engine's range. Twenty-eight Session recordings and ten projections reproduced byte
for byte. The recordings verify both seat observations, hidden hands,
fresh zone identities and deterministic replay. The headless runner and desktop readers verified 16 stock recordings.
The desktop reader matched 196 seat perspectives and 16 inspector frames.
Both readers rejected an altered X and an altered second-seat observation.
[Recordings, repeat comparison and CLI checks](raw.tar.gz) ·
[Validation receipt](receipt.json)

Toxic Deluge supplies the final definition for **eight Dimir Tempo
variants**, bringing the frozen roster from **162 to 170 of 1,595**
definition-complete variants. There are 45 sideboard copies across
38 variants. Compiled selected-definition coverage rises from 129 to
130 of 745. The live source scanner counts 128 to 129 because its
registration scan omits the existing Veil of Summer definition.
[Definition census and affected variants](identity-a01.json)

The byte checks passed for the frozen selected pool, all 846 generated
C03 files, the two historical A01 audit inputs, 94 historical source
bindings and the accepted P02B catalogue. The workspace library run passed
668 tests with eight ignored. The card and replay suites passed 258,
the runner regressions passed 19, the desktop replay suite passed 11,
and all 49 in-memory decision-form tests passed. Formatting, Clippy and
29 Python checks passed.
[Validation commands and counts](receipt.json)

## Remaining gates

Independent C03 owner review, broader upstream applicability, live
graphical acceptance and production card/deck admission remain open.
Full-roster qualification still requires reviewed card and mechanic
coverage, paired full matches, sideboarding, worker-count parity,
campaign resume and any remaining R01 adjudications.
[C03 acceptance](../../../../tickets/parallel-implementation/selected/card-afaef788-34d1-460b-b884-9d7ae6ddeb18.md) ·
[A01 acceptance](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md)

## Reproduce

The implementation commit in the receipt pins the Rust and native builds.
The evidence commit includes the CLI verifier used below. The raw archive includes
the command driver, replay records, exact source and build fingerprints,
and the trial failures. The first Forge adapter expected a fresh
timestamp on the hand-to-stack move. The final adapter checks the
native zone transition and the new timestamp on the move to the
graveyard. An initial Rust tax fixture needed the existing opt-in
Thalia definitions. The first workspace library run exceeded the Unix-socket
path limit. The final runner uses a shorter private temporary directory.
The historical checks used byte-verified archives
from the main checkout for inputs stored outside Git.

The Rust tests used in-process actions and egui AccessKit in memory.
Maven used headless JVMs in disposable source, cache, Java and XDG
directories. Cargo and Maven cleared the host display, compositor and
session endpoints and used the exclusive Git-common build lock.
[Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/toxic-deluge.XXXXXX)
mkdir "$run/rust"
tar -xOzf docs/coverage/c03/toxic-deluge/raw.tar.gz \
  verified/rust-validation.sh >"$run/rust-validation.sh"
bash "$run/rust-validation.sh" "$run/rust"
tools/toxic-deluge/run-native.sh forge "$run/forge"
tools/toxic-deluge/run-native.sh xmage "$run/xmage"
PYTHONPATH=tools python3 tools/toxic-deluge/audit.py compare \
  "$run/rust/projections" "$run/forge" "$run/xmage" "$run/comparison.json"
PYTHONPATH=tools python3 tools/toxic-deluge/audit.py roster \
  "$run/rust/catalogue.json" "$run/identity-a01.json"
python3 tools/toxic-deluge/verify-replays.py "$run/rust"
```
