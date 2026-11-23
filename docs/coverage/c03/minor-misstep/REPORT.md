# Minor Misstep

Minor Misstep targets spells with current stack mana value one or less.
The engine checks that limit at announcement and resolution. The
Generalist checks the same limit using its public stack view.

Six headless Session recordings verified both seats against Engineered
Explosives at X values zero, one, and two. The first fixture incorrectly
wrapped the zero-cost cast in empty staged funding. The next run exposed
that the Generalist did not yet recognize the new effect. Both issues
were corrected, and both Minor Misstep and Spell Snare passed. Catalogue
tests, coverage tests, and scoped strict Clippy passed. Evidence is in
`artifacts/minor-misstep-s5mmCh`.

The source audit reports 199 of 745 selected definitions and 361 of
1,595 definition-complete variants. Native comparisons, independent
review, live desktop acceptance, and production admission remain open.
