# workspace-maintain

Inspect and maintain workspace artifacts within retention rules. Start with [SKILL.md](SKILL.md) for the router, rules and mode references.

## Credits

Written in Luckgrid's own words. Ideas only; no upstream text copied.

| Source | Licence | Commit / version | Ideas taken |
| --- | --- | --- | --- |
| Luckgrid `workspace` / `workspace-status` (this repository) | Apache-2.0 | this branch | Survey-first; behind and orphan findings |
| Luckgrid `workbench-guest-rules` stop-on-surprise rule | Luckgrid's (private, luckgrid/workstation) | as installed | Report, then act only on approval; no automatic retry |
| Bootstrap survey 2026-11-16 (Luckgrid) | Luckgrid's | session evidence | Dirty remove refuses without `--force` |

Review additions learned from [Herdr's 0.9.5 source](https://github.com/herdrdev/herdr/tree/2ecf19a92fc3a7fff75b6ce3655ef04f4625ec01) (Apache-2.0), especially CLI parsing, response/workspace/worktree/agent schemas and path slugging; and this repository's coordination proposal (Apache-2.0, main `7986642`). Ideas only: exact associations, explicit unknown observations, shared-state coordination and safe retirement. No upstream text copied.
