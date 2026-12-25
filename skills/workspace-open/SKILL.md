---
name: workspace-open
description: >
  Confirm a Git clone under ~/Workspaces/<ns> and resolve its base branch
  (develop if present else main). Inside herdr, also find or create its
  workspace and report non-clone workspaces without touching them. Use before
  worktree actions. Loads workspace base rules. Works without herdr.
license: Apache-2.0
compatibility: Git and a shell. herdr >= 0.9.5 is optional, used only with HERDR_ENV=1.
---

# workspace-open

Load the `workspace` skill's model, environment-policy preflight and hard rules first. If `workspace` is not installed, stop.

## Route

```bash
test "${HERDR_ENV:-}" = 1
herdr --version   # require 0.9.5 or newer
```

Not inside herdr, or no herdr: follow the base skill's `git-only` reference. The clone, its base ref and tip are the whole result. Inside herdr but too old, refused or failing: report what Git shows and stop before creating anything.

Use only validated successful JSON and exact checkout associations. Apply the base skill's policy before contacting the socket; reachability is not permission.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `open` | [open](references/open.md) | Confirm the clone, inside herdr its workspace, and report the base branch |
