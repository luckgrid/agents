---
name: workspace-worktree
description: >
  Create, open, adopt, or remove linked Git worktrees from the clone only,
  using -- nesting for one level of sub-worktrees. Use when starting a feature
  branch worktree, reopening one, adopting a plain Git worktree, or cleaning up after promote. Loads workspace base rules. Uses herdr
  inside herdr, and plain Git everywhere else.
license: Apache-2.0
compatibility: Git and a shell. herdr >= 0.9.5 is optional, used only with HERDR_ENV=1.
---

# workspace-worktree

Load the `workspace` skill's model, environment-policy preflight and hard rules first. If `workspace` is not installed, stop. Load `workspace-open` and its `open` reference to resolve the clone (inside herdr, its ID) before mutating; if unavailable, stop.

## Route

```bash
test "${HERDR_ENV:-}" = 1
herdr --version   # require 0.9.5 or newer
```

**Not inside herdr, or no herdr:** open the base skill's `workspace/references/git-only.md` and take each command from there. Given only this text? Read that file and the reference for your mode from the skills folder first; without them, stop. Preflight, approvals and refusals in the references below stay the same. Never `--force`.

**Inside herdr, but too old, refused or failing:** stop, and report the exact command. Never fall back to plain Git there.

**Inside herdr:** every `worktree create` and `worktree open` uses `--workspace <clone workspace ID>`. Never pass a linked worktree's workspace ID to create or open (`linked_worktree_source`). `worktree remove` is the opposite: pass the **linked worktree's own** workspace ID (not the clone's). Never `--force`, never `--trust-repository`, never plain `git worktree add`.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `create` | [create](references/create.md) | New linked worktree from the clone |
| `open` | [open](references/open.md) | Reopen an existing worktree by branch or path |
| `adopt` | [adopt](references/adopt.md) | Bring a plain Git worktree under herdr; not needed outside it (the environment may require the owner to run the move) |
| `remove` | [remove](references/remove.md) | Retire one linked checkout; branch deletion is separate |
