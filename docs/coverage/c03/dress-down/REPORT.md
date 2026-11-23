# Dress Down validation

Base revision `a62b55dc`. Frozen Oracle identity
`c1cbbda0-e02b-4b9c-8669-ea87ca629520`.

Dress Down uses ordinary flash casting and an entry draw trigger. Its
continuous effect uses the shared ability layer for every battlefield
creature. An end-step watcher queues the sacrifice on either player's turn.
The resolving trigger uses the original battlefield identity and its
controller.

The Session fixture covers both seats and casts before and after the
opponent's end step begins. It verifies the entry draw, suppression of
Baleful Strix's entry draw, removal and restoration of creature abilities,
and sacrifice at the first end step that begins with Dress Down on the
battlefield. All four strict replays include both players' observations.

Run `cargo test --locked --offline -p mtg-runner --lib dress_down` under the
shared build lock. Set `DRESS_DOWN_EVIDENCE_DIR` to an existing directory
to export the recordings. The initial build used the creature entry-trigger
type. The passing build uses the enchantment's instruction trigger type.

The source audit counts **165 of 745 selected identities** and **353 of 1,595
variants with complete definitions**. The newly complete variant is
`d9ac183dee8c63b6e3ebc8d32bbf72691709239d2d8c4a9a14e9ad4489b2ab0d`.

The pinned test trees reference Dress Down in XMage's Prototype, Transform,
and Liberated Livestock tests and in Forge's Monte Carlo deck fixture.
Authored native comparisons, applicable original execution and translation,
independent whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification remain open.
