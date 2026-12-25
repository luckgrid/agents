---
name: workspace-status
description: >
  Read-only survey of a Luckgrid clone workspace: grouped outline of worktrees
  (children inferred from -- in branch names), agents, behind/orphan findings,
  plus a fenced JSON block of the same data. Makes no changes. Loads
  workspace base rules. Works with plain Git; adds attachments and agents when
  the session runs inside herdr.
license: Apache-2.0
compatibility: Git and a shell. herdr >= 0.9.5 is optional, used only with HERDR_ENV=1.
---

# workspace-status

Load the `workspace` skill's model, environment-policy preflight and hard rules first. If `workspace` is not installed, stop. This skill changes nothing.

## Route

```bash
test "${HERDR_ENV:-}" = 1
herdr --version   # require 0.9.5 or newer
```

Both succeed: survey Git and herdr. Otherwise survey Git alone, by the base skill's `git-only` reference: keep every Git observation, mark each herdr source unavailable with its reason, set `partial`, and say that attachments, agents and activity are not known. Never stop only because herdr is missing.

Never fetch or sync in this read-only survey. Compare local refs and report freshness as unknown unless independently known. A request for fresher data is a separate authorized environment action.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `survey` | [survey](references/survey.md) | Grouped outline plus versioned draft JSON projection |
