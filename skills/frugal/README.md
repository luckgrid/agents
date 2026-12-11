# frugal

Reduce context, tool output and token use without sacrificing evidence or correctness. Start with [SKILL.md](SKILL.md) for the router, rules and mode references.

## Credits

Written in Luckgrid's own words. Ideas only; no upstream text copied, and no
upstream tool, hook or CLI is installed by this module.

| Source | Licence | Version / revision | Ideas taken |
| --- | --- | --- | --- |
| JuliusBrussee/caveman `caveman` | Apache-2.0 | `3dc497a7` | Answer first; drop ceremony; keep every technical fact; code, commands and errors exact; normal prose for commits, PRs and docs (`output`) |
| DietrichGebert/ponytail `ponytail` | MIT | `96608e07` | The smallest complete change as a ladder; what is never cut; comments on deliberate shortcuts (`code`) |
| rtk-ai/rtk | Apache-2.0 (an OSS edition is offered separately; check the edition at admission) | `2a786dca`; README re-read 2026-12-08 | Filtered command output; full output kept on failure; byte-based estimates; `rtk gain` to confirm the right binary (`tool-output`) |
| tobi/qmd | MIT | `86d2365d`; README re-read 2026-12-08 | Local keyword, vector and hybrid search over Markdown before reading files (`context`) |
| mksglu/context-mode | Elastic 2.0 (source-available; ideas only) | `890a3f6b` | Keep tool output out of context and search it on demand (`tool-output`, `context`) |
| Anthropic, "Effective context engineering for AI agents" | Anthropic's | read 2026-12-08 | Context as a finite budget; just-in-time loading; progressive disclosure (`context`, `skills`) |
| Agent Skills specification | CC-BY-4.0 (docs) | read 2026-11-12 | Three loading layers; `SKILL.md` under 500 lines; references one level deep (`skills`) |
| Michael Nygard, "Documenting architecture decisions"; MADR | CC0 (MADR) | read 2026-12-08 | Short decision records, superseded rather than amended (`records`) |
| Conventional Commits 1.0.0 | CC-BY-3.0 | 1.0.0 | Typed commit subjects and trailers as the carrier for change records and handoffs (`records`, `handoff`) |
| Luckgrid Workflow Factory WF-E01.S2 (private) | Luckgrid's | accepted T7 closeout | Selected-context bytes per task; frozen baseline, repeated median, threshold above the range, quality gate on every run; the lesson that ceremony around a measurement can cost more than it saves (`measure`) |
| Luckgrid Workstation record-keeping research, 2026-12-08 (private) | Luckgrid's | `docs/goal-based-workflow-audit` | Where each kind of information lives; entry pages as current position; staged move away from session records (`records`) |
