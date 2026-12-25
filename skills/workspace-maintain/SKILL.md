---
name: workspace-maintain
description: >
  Report-first maintenance for a Luckgrid clone workspace: run the
  workspace-status survey, list findings, then apply each approved fix using
  workspace-open and workspace-worktree rules. Distinguishes resource cleanup
  from explicit context pruning; ordinary sweeps do not delete retained history.
  Use when cleaning orphans, opening a missing clone workspace, or aligning
  worktrees after review. Loads workspace base rules. Works with herdr or
  with plain Git.
license: Apache-2.0
compatibility: Git and a shell. herdr >= 0.9.5 is optional, used only with HERDR_ENV=1.
---

# workspace-maintain

Load the `workspace` skill's model, environment-policy preflight and hard rules first. If `workspace` is not installed, stop. Load `workspace-status` and its `survey` reference; if either is unavailable, stop. Before each fix, load the named `workspace-open` or `workspace-worktree` reference; stop if required rules are missing. Load the `retention` reference before proposing or approving any deletion that could touch briefs, findings, receipts or run history.

## Route

```bash
test "${HERDR_ENV:-}" = 1
herdr --version   # require 0.9.5 or newer
```

Not inside herdr, or no herdr: survey and fix by the base skill's `git-only` reference. Inside herdr but too old, refused or failing: survey with Git, and stop before any fix.

Survey local refs without fetching or syncing. Report stale/unknown freshness; refresh, if requested, belongs to the environment's separately authorized workflow.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `sweep` | [sweep](references/sweep.md) | Survey, report findings, then each approved fix |
| `retention` | [retention](references/retention.md) | Durable vs transient context; never prune history in ordinary cleanup |
