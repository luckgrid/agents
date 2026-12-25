# workspace

Handle portable repository and workspace operations. Start with [SKILL.md](SKILL.md) for the router, rules and mode references.

## Credits

Written in Luckgrid's own words. Ideas only; no upstream text copied.

| Source | Licence | Commit / version | Ideas taken |
| --- | --- | --- | --- |
| herdrdev/herdr `herdr --skill` | Apache-2.0 | 0.9.5 (`2ecf19a`) | `HERDR_ENV=1` guard; installed binary as syntax authority; JSON IDs |
| Luckgrid `workbench-herdr` (Workbench guest skill) | Luckgrid's (private, luckgrid/workstation) | as installed in the guest | Print refused socket commands; clone workspace first; no `--force` / `--trust-repository` |
| Workstation #43 manage-workspace proposal | Luckgrid's | `6bf8345` | issue / pr / release shapes; dry-run before tag |
| Luckgrid PR descriptions and review records | Luckgrid's | as each record names | What a PR description holds |
| Git's own `git worktree` behaviour, tried in a scratch repository | GPL-2.0 (tool only) | installed Git, 2026-12-25 | `git-only`: silent loss of ignored files, a branch left by a refused create, `prunable` entries |
| Bootstrap survey 2026-11-16 (Luckgrid) | Luckgrid's | session evidence | Clone-only create/open; `--` nesting; folder collapse; `already_open` |

Review additions learned from [Herdr's 0.9.5 source](https://github.com/herdrdev/herdr/tree/2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01) (Apache-2.0), especially CLI parsing, response/workspace/worktree/agent schemas and path slugging; and this repository's coordination proposal (Apache-2.0, main `7986642`). Ideas only: exact associations, explicit unknown observations, shared-state coordination and safe retirement. No upstream text copied.
