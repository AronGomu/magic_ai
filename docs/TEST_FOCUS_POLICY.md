# Test focus policy

Tests must NEVER take computer focus from the user. Keep the user's current
workspace, focused application, keyboard focus and pointer interaction unchanged
throughout setup, execution and cleanup. This applies to agents, delegated
workers, scripts, GUI smoke tests and manual acceptance checks.

## Choose an isolated test surface

Run ordinary tests without opening desktop windows. Prefer headless rendering,
application-local event injection, or a separate nested/offscreen display for GUI
tests. Give the test process an explicit isolated display/socket; inherited host
DISPLAY or WAYLAND_DISPLAY alone is not isolation. Inputs and window activation
must stay inside the isolated surface.

Tests requiring graphical input must use an empty test workspace, never the
user's occupied workspace. A nested compositor/virtual display can provide that
empty workspace without exposing test windows on the host desktop. For a host
compositor workspace, launch and control windows in the background only when
that mechanism guarantees the current workspace and focus remain unchanged.
Never switch to the test workspace, even briefly, for input or screenshots.

Do not activate host test windows, send desktop-global keyboard/mouse events,
move the user's pointer, or change compositor focus rules to make a test pass.
Launching a window and restoring focus afterward violates this policy.

## Before graphical execution

1. Identify the display/workspace and input mechanism used by the test, including
   subprocesses, dialogs and teardown. Confirm the workspace is empty and all
   rendering/input is isolated from the user's current workspace.
2. Select a headless or nested-display harness if an ordinary GUI launch could
   request host focus. Capture screenshots from the isolated surface directly.
3. Run only when isolation is established. If the available tools cannot guarantee
   it, keep that graphical check pending, record the limitation, and continue
   independent checks. Do not fall back to taking focus or switching workspaces.

## During execution and handoff

Stop the test's own processes if a test window appears on the user's workspace
or a harness attempts host activation/global input. Preserve partial logs and
record the interruption; do not claim that graphical acceptance passed.
Cleanup must also leave the user's workspace and focus untouched.

Record the isolation mechanism, test workspace/display, input method, commands,
results and remaining checks in the ticket's validation receipt. Screenshots or
synthetic input alone do not establish that a manual user session occurred.

This policy takes precedence over older project testing recipes that suggest
visible desktop interaction. All future test briefs must reference it.
