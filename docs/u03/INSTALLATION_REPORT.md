# U03 Linux packaging and installation

The development package contains the native Play and Replay Viewer clients,
the sibling desktop worker, the headless diagnostic client, and the original
Forest Creatures development fixture from the repository. It installs by
extracting a versioned, checksummed archive into a user-owned directory.
See [Linux installation](../INSTALL_LINUX.md) for the commands and diagnostics.

Implementation starts from main `c4093ace`. The package was built from
`70c44d4cbf13a93eefed7858e6332d619a5e30a5` for x86-64 GNU/Linux. Two offline
release builds used separate Git snapshots and target directories under the
shared serial BUILD lock. The archives matched byte for byte. The first preflight attempt exposed a missing
compile-time data input. The corrected build includes it and records its
SHA-256 in the manifest. Build and installation identities, commands and
results are in the [validation receipt](validation-receipt.json).

The clean installation target was a Bubblewrap namespace with a fresh scratch
home, runtime directory, temporary filesystem and no network. It used
read-only Omarchy 4.5.0 system libraries. Both GUI binaries reference
`GLIBC_2.44`. The test installed no host packages and changed no host desktop
configuration.
The package was moved to a path containing a space and invoked from a separate
working directory through a symlink. Package file hashes and all four runtime
identities were checked. The installed headless client loaded the bundled
fixture, reached a human choice through the sibling worker and reaped it.
The failure checks covered a missing or invalid fixture, missing or incompatible
helper, invalid helper override and missing replay.

The automated desktop worker tests played, exported and verified the Forest
Creatures development match with the installed worker. The installed diagnostic
client also reopened the resulting recording at the start and at game two.
This validation used the [test focus policy](../TEST_FOCUS_POLICY.md). No GUI,
display socket, desktop input or host session endpoint was used.

Qualified featured import, human play, export and visual replay in a supported
Wayland session remain pending, along with manual keyboard navigation,
screen-reader acceptance and any resulting usability fixes. The development
fixture is outside release deck qualification.

The follow-up [Wayland validation](WAYLAND_VALIDATION.md) covers automated
Wayland launching, keyboard decisions, export and replay, and AT-SPI checks
for the packaged Forest Creatures development match.
