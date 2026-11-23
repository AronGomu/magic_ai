# Frozen Dimir Tempo development matches

The three variants made definition-complete by Ashiok and Stern Scolding
passed the headless desktop worker preflight. Each used the same exact
frozen pool in both deck slots. All six slots retained the 60-card main
deck and 15-card sideboard, and each worker reached a human decision and
was reaped. The preflight does not play out the match.

The fixtures map frozen identities to names in a compiled catalogue
export. The resolved main and sideboard counts agree with the frozen
admission inventory. The compiled export finds 173 selected definitions,
one more than the source index because the compiled catalogue includes
Veil of Summer. Both audits find 360 definition-complete variants.
The frozen production admission inventory records zero accepted variants.

The fixture index, exact configurations, binary checksums, and worker logs
are under `artifacts/ashiok-frozen-development-RSdoxX`. The binaries were
built from `7a1aa539e0ab77799b568b7b337f2ba9358f67d2` and retained under
the same directory. The match plans exchange three Fatal Push for two
Ashiok and one Stern Scolding after game one for each seat.

The seed-17 mirror match for variant `287b9ecd357f…` completed three
games. Seat Two won 2–1, and an independent runner process verified the
recording. Its opening decks matched the registered lists in game one
and the prescribed sideboard swaps in games two and three. The 1,430
checkpoints show neither new card on the stack. This run establishes
development match, sideboarding, and replay coverage for that pool.
The prepared Session recordings cover actual casts separately.

The compiler rejected a stale top-level card library during the first
catalogue export. An explicit `cargo build -p mtg-cards` refreshed the
library, and the compiled export and all three preflights then passed.

```sh
out=artifacts/ashiok-frozen-development-RSdoxX
for fixture in "$out"/variant-*.json; do
    "$out/bin/mtg-desktop" --check-development "$fixture"
done
"$out/bin/mtg-runner" controlled-match "$out/variant-1.json" "$out/repeat-match-1.json"
"$out/bin/mtg-runner" match-verify "$out/repeat-match-1.json"
```

All processes ran headlessly. This uses the explicit development admission
path. Production admission, manual client acceptance, and qualified
campaign verification remain open.

## Funding follow-up

Stern Scolding did not appear in either seat's hand in the original
recording. Ashiok did. At decision 395 of game three, Seat One held
Ashiok and had three usable lands in an empty-stack main phase. The
recorded Generalist passed at the configured 10,000 work units. A
reconstruction from the recording found the staged cast at 20,000.

The funding planner now avoids charging for hybrid matching before the
pool can cover all mana symbols. Full candidate pools still use the
same exact allocation and validation. A paired-seat regression uses
three untapped lands and populated libraries, then confirms the
ordinary Generalist casts Ashiok through Session.

At the reconstructed checkpoint, the updated planner produces the
same three-land cast at the configured 10,000-unit budget. It spends
2,379 units. The original and updated probe logs and probe source
are retained alongside the original recording. The original recording
still verifies with its retained binary.

The rebuilt runner completed and independently verified the same seed-17
match with 1,583 checkpoints. Seat One won 2–1. The sideboard changes
matched the original configuration. In game three, Seat One cast Ashiok
at decision 395 and activated its −1 targeting Seat Two at decisions
400, 459, and 527. Stern Scolding did not appear in either hand. Its
paired-seat Generalist cast is verified in the prepared Session.

The fresh recording, replay verifier log, and extracted cast witnesses
are in `artifacts/ashiok-funding-rematch-ieYsQQ`. The funding batch passed
14 library tests, seven modal tests, five mana tests, four red-damage
tests, and strict runner Clippy.
