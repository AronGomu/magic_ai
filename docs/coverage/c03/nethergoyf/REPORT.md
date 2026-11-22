# Nethergoyf validation

Nethergoyf is a black Lhurgoyf with a printed cost of `{B}` and mana
value 1. Its power counts the distinct current card types in its
controller's graveyard, and its toughness is one greater. Where it
has no controller, the ability uses its owner. The characteristic
updates in hand, graveyard, on the stack, and on the battlefield as
cards move or gain types or the permanent changes controllers.
[Frozen C03 owner](../../../../tickets/parallel-implementation/selected/card-040cbd8a-a9e5-454b-a5ae-9b66bb66b8e9.md) ·
[Definition](../../../../crates/mtg-cards/src/combat_family.rs) ·
[Oracle and rules pins](identity-a01.json)

Escape follows normal creature timing and the ordinary graveyard
casting prohibition. The caster pays `{2}{B}`, adjusted by spell cost
modifiers, and simultaneously exiles other cards from their graveyard
whose combined types cover at least four distinct card types. One
artifact creature contributes two types. Multiple cards of the same
type contribute it once. The cast has one face and no targets,
activation, triggered ability, generated object, or special entry
effect. The spell and exiled cards gain new identities. A countered
spell normally returns to the graveyard, where it can escape again for
another full payment.
[Escape payment](../../../../crates/mtg-core/src/game/escape.rs) ·
[Pinned rules 109.5, 205.2, 400.7, 601.2, 604.3, and 702.138](../../../../data/rules/MagicCompRules-20261106.txt)

Mana funding occurs after moving Nethergoyf to the stack and locking
its mana cost. A sacrificed Lotus Petal can supply both mana and a
newly eligible artifact card. Dauthi Voidwalker can divert that card
to exile and leave the cost unpayable. A continuous effect can add Kindred
to a card in the graveyard. The exile selection uses the resulting
current types even when the type-changing source leaves during mana
activation. The locked tax still applies in that sequence. Invalid
payments preserve the pre-cast state and session revision.
[Session cases](../../../../crates/mtg-runner/src/session/nethergoyf_tests.rs)

## Native comparisons

All 24 comparisons against pinned Forge and XMage match the Rust
projection in both seat orders. The checkpoints record cast availability,
zone, power and toughness, mana value, stack size, tapped mana sources,
and both graveyards and exile inventories. Forge's adapter supplies the
chosen cards through the native cost interface and sets the prospective
cast origin on an LKI copy to check Grafdigger's Cage before paying.
XMage uses strict scripted native decisions. The projections correspond
to the same material checkpoints in each engine.
[Window fixture](../../../../fixtures/nethergoyf/windows.json) ·
[Pinned engine revisions](../../../../data/reference-engines.json) ·
[Comparison](comparison.json)

| Window | Result in both seats |
| --- | --- |
| Hand | One black mana casts a 2/3. The opponent's graveyard contributes zero types. |
| Four types | Karn, Argent Defender, Swamp and Brainstorm cover four types. Ponder stays in the graveyard and Nethergoyf enters as a 1/2. |
| Extra cards | The caster may exile five cards and leave Ponder. The mana cost is unchanged. |
| Three other types | Four other cards supply three types. Nethergoyf contributes creature to its own graveyard statistics and stays in the graveyard. |
| Grafdigger's Cage | The types and mana would suffice and the graveyard casting prohibition applies. |
| Countered | Counterspell sends Nethergoyf back to its graveyard. The paid cards stay in exile. |

XMage's eight original tests passed unchanged. The paired Rust
windows cover the same threshold, extra-card payment, and insufficient
types decisions with existing definitions. The type-changing fixture
exercises the dynamic eligibility from the Grist and Encroaching
Mycosynth originals through the shared layer engine. Rust's bot
chooses cards that contribute uncovered types. XMage's AI chooses all
eligible cards in its extra-card test, which is also a legal payment.
Exact Rust repetitions still need Memnite, Bitterblossom, Grist and
Encroaching Mycosynth definitions. Forge's
`theRemoveDeckCardsAreMarkedAndTheCantripsAreOffered` and
`aiDecksKeepTheRemoveDeckCardsFlatMcPlays` assert its AI deck hint.
The third reference is a Vintage deck entry. Those references concern
Forge's deck construction and simulation. The authored windows
compare the native casting and cost rules.
[Original census and test logs](raw.tar.gz)

## Replay and roster

The paired Session tests reject missing types, duplicate or stale
identities, cards from the wrong zone or owner, wrong-seat or stale
submissions, and incorrect mana payments. Both seats see the public
spell, its exiled cost and fresh zone identities. Only the actor gets
the funding prompt. The ordinary bot selects and pays Escape, including
when it has to sacrifice a mana source to supply the fourth type.
The in-memory desktop form selects three types, stages the fourth
through Lotus Petal, and enables confirmation after that artifact card
is chosen.
[Session cases](../../../../crates/mtg-runner/src/session/nethergoyf_tests.rs) ·
[Desktop form](../../../../crates/mtg-desktop/tests/decision_forms.rs)

The repeated Session run produced 22 byte-identical recordings from the
compiled catalogue and 12 byte-identical comparison projections. The
runner verified all 420 checkpoints. The headless desktop reader matched
248 seat perspectives and 22 inspector frames. Both readers rejected
underpayment, duplicate selection, a stale exile identity, and an
altered second-seat observation. Four layered cost recordings replay
against their synthetic definitions in the Session suite.
[Validation receipt](receipt.json) · [Raw recordings and logs](raw.tar.gz)

The workspace library suite passed 636 tests with eight ignored. The
card and replay suites passed 258 tests, and the historical catalogue
suite passed 27. The headless desktop suites passed 12 tests and the
in-memory forms passed 45. Formatting and workspace Clippy with all
features and warnings denied passed. The S02 freeze, all 846 generated
C03 files, and 94 historical sources verified. The coverage suites
passed 23 tests.
[Build and verification logs](raw.tar.gz)

At `c93762ec`, Nethergoyf raises compiled coverage from 124 to 125 of
745 frozen identities. All 322 copies are in 84 main decks. The
roster has 129 of 1,595 definition-complete variants. The one
Dimir Tempo variant whose two missing definitions are Nethergoyf
and Kaito begins `7e2cdaee448a` and contains four and two main-deck
copies respectively. With both definitions present the projected
total at this base is 130. Frozen play admission for that variant
remains false.
[Compiled catalogue audit](identity-a01.json) ·
[Dimir Tempo owner](../../../../tickets/parallel-implementation/selected/deck-06.md) ·
[Kaito owner](../../../../tickets/parallel-implementation/selected/card-fa43077b-5d8b-4fb1-8dda-2a9185e6715e.md)

## Remaining acceptance

Independent whole-card review, exact-original dependencies in Rust, and
manual live desktop acceptance remain open. A01 still requires combined
validation, production admission, paired full matches, sideboarding,
worker-count parity, and resumed-trace equivalence. Main advanced to
`8dac6276` during validation. A read-only merge preview found conflicts
in the compiled catalogue count and source index guards. The name
union predicts 172 compiled and 169 indexed definitions after
integration with Shoot the Sheriff. Adding Kaito at that combined
checkpoint would bring the frozen roster to 131 definition-complete
variants. The preview against Kaito's `e2359efa` also found a source
index conflict. The projected counts with all three cards are 173
compiled and 170 indexed definitions.
[A01 owner](../../../../tickets/parallel-implementation/a01-qualify-full-roster-deterministic-matches-and-resumable-campaigns.md) ·
[Merge preview and guard values](raw.tar.gz)

## Reproduce

Use the evidence commit containing this report and archive. The receipt
pins the tested code commit. Native builds run pinned reference archives
with private Maven repositories and headless Java.
Rust tests and CLI checks use private XDG directories with the host
display, session bus, and compositor variables cleared. Desktop forms
run in-memory egui with application-local AccessKit input. All builds
use the common Git build lock.
[Validation receipt](receipt.json) · [Test focus policy](../../../TEST_FOCUS_POLICY.md)

```bash
run=$(mktemp -d /var/tmp/nethergoyf.XXXXXX)
mkdir "$run"/{logs,cli,recordings-final,recordings-repeat,projections-final,projections-repeat,typed-recordings}
mkdir "$run"/{config,cache,data,tmp}
mkdir -m 700 "$run/runtime"
tar -xf docs/coverage/c03/nethergoyf/raw.tar.gz -C "$run" \
  checks.sh rust-checks.sh check-publications.sh cli/verify-replay.py \
  historical-a01.sha256 stage-historical-coverage.py historical-coverage-inputs.sha256
shared=$(git rev-parse --path-format=absolute --git-common-dir)
while read -r hash path; do
    if [[ ! -f "$path" ]]; then
        install -D -m 644 "$(dirname "$shared")/$path" "$path"
    fi
done < "$run/historical-a01.sha256"
sha256sum -c "$run/historical-a01.sha256"
python3 "$run/stage-historical-coverage.py" > "$run/restaged.sha256"
cmp "$run/historical-coverage-inputs.sha256" "$run/restaged.sha256"
bash "$run/checks.sh" "$run"
bash "$run/check-publications.sh" "$run"
tools/nethergoyf/run-native.sh forge "$run/forge"
tools/nethergoyf/run-native.sh xmage "$run/xmage"
python3 tools/delver/compare.py fixtures/nethergoyf/windows.json \
  "$run/projections-final" "$run/forge/projection" "$run/xmage/projection" "$run/comparison.json"
PYTHONPATH=tools python3 tools/nethergoyf/audit.py "$run/catalogue-final.json" "$run/identity-a01.json"
env -u DISPLAY -u WAYLAND_DISPLAY -u WAYLAND_SOCKET -u XAUTHORITY \
  -u DBUS_SESSION_BUS_ADDRESS -u SWAYSOCK -u HYPRLAND_INSTANCE_SIGNATURE \
  XDG_RUNTIME_DIR="$run/runtime" XDG_CONFIG_HOME="$run/config" \
  XDG_CACHE_HOME="$run/cache" XDG_DATA_HOME="$run/data" TMPDIR="$run/tmp" \
  python3 "$run/cli/verify-replay.py" "$run"
```

The raw archive also preserves the earlier adapter failures. Forge
exposed the need to set the prospective origin and target its stack
ability. XMage required its native spell ability accessor, an explicit
end to optional selection, and a post-stack checkpoint after the
counter resolved.
The first desktop regression command named an old test target. The
recorded regression rerun uses the current replay target. The replay
script's first tamper run assumed a shorter recording filename. The
rerun checks the Session filename and all four altered payloads.
