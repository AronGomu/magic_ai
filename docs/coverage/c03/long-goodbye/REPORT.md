# Long Goodbye validation

Base revision `354b0815`. Frozen Oracle identity
`9d63ba8a-a5cd-4fdb-bba3-95612be0077c`.

Long Goodbye uses the shared `{1}{B}` targeted instant and destruction
rules. The legal target must be a creature or planeswalker with current mana
value three or less at announcement and resolution. Its printed
uncounterability is registered as definition metadata and queried by the
same countering rule as other protection from countering.

The paired Session cases exercise an opposing Hexing Squelcher and a
three-mana Chandra. The target menu excludes Hogaak and Mishra's Bauble.
Counterspell resolves without removing Long Goodbye in both cases. In the
Squelcher case, the caster declines Ward and Long Goodbye still resolves.
Both legal targets are destroyed in their respective cases.

Reproduce with `cargo test --locked --offline -p mtg-runner --lib long_goodbye`
under the shared build lock. Set `LONG_GOODBYE_EVIDENCE_DIR` to an existing
directory to export the recordings.

The live audit counts 163 of 745 selected identities and 351 of 1,595
variants with complete definitions. The newly complete frozen variant is
`f76658486eb2433dee98e0e38a54007cdf8d6cb90c7a15dcb164ec61d12e9875`.

A literal name search of the pinned Forge and XMage test trees found no
direct matches. Authored native comparisons, indirect original applicability,
independent whole-card review, live desktop acceptance, production admission,
and A01 campaign qualification remain open.
