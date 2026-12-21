# Local deck documents

The Linux desktop keeps JSON documents in `$XDG_DATA_HOME/magic-ai/decks`, with `$HOME/.local/share/magic-ai/decks` as the fallback. The path must be absolute. Tests pass an empty temporary directory to `DeckStore::open`. A document's file name is a random 128-bit identifier in lowercase hex followed by `.json`. Titles and folder names can repeat and never select a path.

## Version 1

Each record contains `version`, `id`, `revision`, `title`, an optional `folder` with its own ID and display name, `format_hint`, `deck`, optional `unresolved` input, `printings`, `order` and `modified_ms` since the Unix epoch. Revision zero means unsaved. The first save creates revision one. Duplication resets the revision and modification time and assigns a new ID.

The main and sideboard sections keep exact names with positive 32-bit quantities. Zero rows are invalid. An empty main is valid in a draft. Failed import keeps the complete original input, including line endings, alongside the previous parsed deck. A successful replacement clears obsolete printing allocations and ordering. Allocations map each exact name to the number of copies assigned to each printing across both sections.

`list()` blocks empty and unresolved drafts. It does not evaluate format legality, identity-wide counts, plans or engine coverage. Match setup runs those checks against the selected local inputs. No ready flag is stored.

## Text and recovery

- Import uses `Deck::parse` for MTGO or Goldfish plain text. An unsupported URL or printing suffix produces a line-specific error. The parser accepts unknown names for later correction. No network request is made.
- Confirm the loss of presentation data before exporting. `Deck::text` writes only the canonical quantities, names and sections. Choose a new path for each export.
- Save takes an exclusive directory lock, compares the stored ID and revision, syncs a temporary file in the same directory, publishes atomically, then syncs the directory. A stale writer can reload or save a copy. If the final directory sync fails, the new file is already visible and the error reports uncertain durability.
- Scanning skips damaged files, symlinks, unknown schemas and leftover temporary files. File errors are listed individually. Keep the originals when recovering a deck. A damaged or newer document cannot be replaced by an ordinary save.

## Search

`CardIndex::spawn` builds suggestions off the UI thread from the naming list and the pinned offline Oracle archive. It excludes the same layouts as `tools/build_card_names.py` and adds whole multi-face names for deck entry. The display retains original spelling. A whole card name takes precedence over a face alias. If multiple Oracle IDs share a name, only a catalog identity disambiguates it. Missing metadata leaves exact names searchable. Metadata, catalog verdict and executable definition are separate observations. Art, network lookup and printing selection are outside this codec.

Run `cargo test --locked --offline -p mtg-desktop --lib deck_document` to exercise the codec, failed writes, concurrency, export and lookup. Follow [the focus policy](TEST_FOCUS_POLICY.md) for all graphical checks.
