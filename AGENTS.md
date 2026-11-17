# Project agent instructions

## Tests and desktop focus

Tests must NEVER take computer focus. Before graphical tests, input automation,
or UI acceptance checks, read and follow [the test focus policy](docs/TEST_FOCUS_POLICY.md).
Use an empty isolated test workspace while leaving the user’s current workspace
and focus unchanged. Include this policy in delegated test briefs.
