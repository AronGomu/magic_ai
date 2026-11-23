# Unmask

The registered sorcery uses the normal `{3}{B}` cost or exiles another
black card from the caster's hand without a life payment. It targets
either player and reveals their hand on resolution. The caster chooses
a nonland card, including a creature.

Both seats tested the normal staged cost and the alternative cost.
The casting player could not exile Unmask itself or an off-color card.
Neither player saw the targeted hand before resolution, then both saw
the reveal. The resolver rejected a land and wrong-seat input without
mutation and discarded Orcish Bowmasters under a legal submission.
The pitch card remained exiled, and neither player lost life.

The source audit finds Unmask in 43 frozen variants. It counts 177 of
745 selected definitions and 360 of 1,595 definition-complete variants.
Frozen production admission remains at zero.

Four strict recordings and the validation logs are under
`artifacts/unmask-zuQDFT`. Pinned native comparisons, companion
interactions, independent review, live desktop acceptance, and
production qualification remain open.

The ordinary Generalist used the pitch path in both seats, targeted
the opponent, and selected the revealed Orcish Bowmasters. The
paired-seat sequencing recordings verify the exact cast and discard
decisions. Both Unmask Session tests passed, with six strict replays
retained under `artifacts/unmask-generalist-hA3sZl`.
