# workspace-parallel

A tree is either what runs or a change being prepared. This module states the policy that keeps several
hands — sessions, workers, people — from overwriting each other in one tree, and the recipe for
versioning a tree that is edited constantly but versioned never.

It adds no commands of its own: creating, opening and retiring a worktree belongs to
[workspace-worktree](../workspace-worktree/SKILL.md), and resolving a clone to
[workspace-open](../workspace-open/SKILL.md). Start with [SKILL.md](SKILL.md) for the policy and the
recipe.

## Credits

Written in Luckgrid's own words. Ideas only; no upstream text copied.

| Source | Licence | Version / revision | Ideas taken |
| --- | --- | --- | --- |
| Luckgrid `workspace` (this repository) | Apache-2.0 | this branch | The model, and the rule that the trunk is what runs |
| Luckgrid `workspace-worktree` (this repository) | Apache-2.0 | this branch | That worktree mechanics have one owner; the refusal rules for `branch -d` and `worktree remove` |
| Session evidence, 26 December 2026 (Luckgrid) | Luckgrid's | one working session | The failure that motivated it: two sessions editing one unversioned tree in the same half hour, and a file removed under another session's feet |
