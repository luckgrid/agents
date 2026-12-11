# workspace-handoff

Transfer task context and evidence between workers and sessions. Start with [SKILL.md](SKILL.md) for the router, rules and mode references.

## Credits

Written in Luckgrid's own words. Ideas only; no upstream text copied.

| Source | Licence | Commit / version | Ideas taken |
| --- | --- | --- | --- |
| Luckgrid `workspace` (this repository) | Apache-2.0 | this branch | Model, hard rules, explicit base load |
| Luckgrid coordination proposal (`wiki/architecture/workspace-coordination.md`) | Apache-2.0 | main `7986642` | `workflow.handoff` / `resume`; portable locators; recipient revalidation; no central ledger |
| Luckgrid `workbench-guest-rules` / `workbench-herdr` | Luckgrid's (private, luckgrid/workstation) | as installed | Guest narrowing; owner-run promote/PR; socket hand-off |
