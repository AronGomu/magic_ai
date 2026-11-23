# Reanimate

Reanimate targets a creature card in either graveyard and uses the
shared entry rules to put it onto the battlefield under the caster's
control. Life loss uses the card's graveyard mana value and occurs
after the entry attempt.

Four headless Session recordings verified both seats. The returned
Baleful Strix retained its owner, gained the caster as controller, and
queued its draw for the caster. Grafdigger's Cage prevented entry but
the caster still lost two life. Unearth regressions, catalogue tests,
coverage checks, and scoped strict Clippy passed. The first compile
caught a misplaced match arm. Evidence is in
`artifacts/reanimate-fj7MPg`.

A follow-up verified six Reanimate recordings. In the two new cases,
Tormod’s Crypt exiled Baleful Strix in response and Reanimate caused
no life loss. See `artifacts/reanimate-target-loss-7pBRX0` for the
passing run and the corrected fixture compile error.

The source audit reports 205 of 745 selected definitions and 361 of
1,595 definition-complete variants. Native comparison, independent
review, live desktop acceptance, and production admission remain open.
