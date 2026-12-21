# Install Magic AI on Linux

This x86-64 GNU/Linux development package ships the Play client, Replay Viewer,
headless replay and installation diagnostics, and their matching desktop worker.
It includes the Forest Creatures development fixture. Qualified featured play
requires separate admission and acceptance.

The binaries use the system ELF loader and libraries. The validation target is
Arch/Omarchy x86-64. Use a compatible glibc system and a working Vulkan driver
and desktop graphics stack for the GUI. Consult `manifest.json` for the build
toolchain and libc. The package is relocatable and requires no root access.

## Install and confirm the package

Compare the archive SHA-256 against the publisher's recorded digest before
extracting. Extract into a fresh directory. Keep the package directory together
when moving it or linking the executables from your own bin directory.

```sh
archive=/absolute/path/to/magic-ai-linux-x86_64.tar.gz
sha256sum "$archive"
install_dir=$(mktemp -d "$HOME/magic-ai-install.XXXXXX")
tar -xzf "$archive" -C "$install_dir"
cd "$install_dir/magic-ai"
sha256sum -c SHA256SUMS
for app in mtg-play mtg-replay-viewer mtg-desktop mtg-desktop-worker; do
    "bin/$app" --version
done
bin/mtg-desktop --check-development share/magic-ai/forest-creatures.json
```

All four version strings should agree with `manifest.json`. The headless
development check loads the installed fixture, reaches a human decision in the
sibling worker and reaps it. Removing the extracted directory uninstalls the
package. Save recordings to paths outside that directory if you want to keep them.

Run `bin/mtg-play` from a desktop session. Choose **Set up a match**, then
**Development fixture** to load the bundled Forest Creatures match. Choose a
seat, **Load and validate**, then **Start development match**. You can also
launch the fixture directly with
`bin/mtg-play --development share/magic-ai/forest-creatures.json one`.
**Decks** lets you import, search and edit lists offline. The embedded card
index supports lookup. Its digest is recorded in `manifest.json` as
`embedded_card_index_sha256`. Starting a match via **Validated decks** requires
a separate qualified play catalog. Open a saved
recording with `bin/mtg-replay-viewer /absolute/path/to/recording.json`.
`bin/mtg-desktop /absolute/path/to/recording.json` verifies and reads one frame
headlessly.

## Troubleshooting

- If an executable fails before reporting its version, check that `uname -m`
  reports `x86_64`. Run `ldd bin/mtg-play` to identify missing linked libraries.
  A `GLIBC_… not found` message requires a compatible distro build.
- If the GUI fails to open, start it from a terminal to capture its error. Run
  it from a graphical session with access to the active Wayland or X11 socket
  and a working Vulkan driver. The headless commands work without a display.
- If the worker is missing, disconnected, or incompatible, verify the package
  hashes, ensure that the worker has execute permission and reinstall the full
  package into a fresh directory. Unset `MAGIC_DESKTOP_WORKER` if it points to
  another build. A long `TMPDIR` can exceed the Unix socket pathname limit.
  Use a short writable temporary directory if socket binding fails.
- If a replay fails verification, keep the recording and try the package that
  produced it. Include the four version strings, the exact failing command
  and the terminal error when reporting an installation failure.

## Rebuild

From the checkout, run the following with the pinned commit, the Rust and linker
versions recorded in the manifest, and the same Linux build environment.
Python 3.12+, Git, Cargo, the host toolchain and the lockfile dependencies are
required. Add `--offline` when dependencies are cached. The builder extracts
tracked inputs to a fresh directory, builds the four binaries together, and
normalizes archive order, ownership, permissions and timestamps. It refuses to
overwrite a published archive.

```sh
build_lock=$(git rev-parse --path-format=absolute --git-common-dir)/magic-ai-serial-build.lock
flock "$build_lock" python3 tools/package_linux.py \
    artifacts/u03/magic-ai-linux-x86_64.tar.gz --commit COMMIT
```
