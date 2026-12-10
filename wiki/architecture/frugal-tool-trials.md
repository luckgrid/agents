---
id: AS-ARCH-FRUGAL-TOOL-TRIALS
kind: architecture
title: "rtk and qmd trials for Workbench's catalog"
summary: "Proposed plan to decide whether rtk (command-output filtering) and qmd (local Markdown search) become Workbench catalog items: checks before admission, one tool at a time, a small WF-S2-style measurement against frugal's plain-command baseline, and who decides. Nothing installed here."
status: proposed
created: 2026-12-08
updated: 2026-12-08
related: [AS-PROGRAM, AS-STATE, AS-RES-SKILL-REFERENCES, AS-ARCH-GUEST-INSTALL]
---

# rtk and qmd trials for Workbench's catalog

**Proposed (2026-12-08).** `frugal` already uses rtk and qmd when they are installed and works without them. This page is the plan for deciding whether either becomes a Workbench catalog item. Agents owns the method; Workstation owns the catalog item, the install, any hook configuration, the guest runs and the admission decision, which is the owner's. Nothing here installs anything.

## What each tool is

| | rtk | qmd |
| --- | --- | --- |
| Does | Filters and compresses the output of common shell commands through a proxy, with a harness hook that rewrites Bash calls | Indexes Markdown for keyword (BM25), vector and hybrid search; CLI and an MCP server |
| Ships as | A Rust binary (Homebrew, Cargo or prebuilt); an Apache-2.0-only edition is offered separately | An npm package; needs Node.js 22+ or Bun |
| Touches | Harness config: a `PreToolUse` hook (Claude Code, Codex). The hook sees Bash calls only, not the harness's own Read or Grep tools | Downloads three local models from Hugging Face on first vector or hybrid use (about 2 GB in all); index and config under `~/.cache` and `~/.config` |
| Telemetry | Off by default; opt-in | None found in its README; confirm at review |
| Reports | `rtk gain`: savings estimated as bytes / 4, for command output only | None; measured from outside |

Facts above are from each project's README, re-read on 2026-12-08 from stored copies dated October 2026. Confirm the current release, licence and behaviour at the start of each trial.

## Order: rtk first, one tool at a time

1. **rtk first.** It targets command output, which `frugal` can only bound by hand, and it is a single native binary, in line with TH-04's direction away from JavaScript dependencies in the guest.
2. **qmd second, and only if the baseline shows a need.** Its keyword mode overlaps `rg`; its value is vector and hybrid search, which brings Node 22+ and about 2 GB of models. Run it only if the rtk-free baseline shows that finding the right page, not reading it, is a large share of context, and weigh the Node dependency against TH-04 before admission.

One tool per trial keeps the difference attributable.

## Before a trial (Workstation)

- Pin the version and record its checksum in the catalog item; for rtk, use the Apache-2.0-only edition unless the owner chooses otherwise.
- Read the licence, telemetry and network behaviour at that version. qmd's model download needs the guest's network allowlist; decide whether the models are fetched once and cached, or the trial stays on keyword mode.
- Hook changes (rtk) are harness config: apply them only with the owner's approval and log them like any other config change. Write down the uninstall steps before installing.

## Measurement

The method is `frugal`'s `measure` mode, the light form of Workflow Factory's WF-S2 benchmark (selected context per task, repeated median, a bar set in advance, quality on every run). Keep it to a few commands and one table.

| | Baseline arm | Candidate arm |
| --- | --- | --- |
| Setup | Plain commands per `frugal` `tool-output` and `context` | The same, with the tool installed (rtk's hook on; or qmd available and named in the task) |
| Fixed | Harness and version, model, settings, the repository at one pinned commit, the task text | Same |

**Tasks**, three per tool on a pinned commit of this repository:

- rtk: a failing `cargo test` to diagnose; a review of a multi-file diff (`git log`, `git diff`); a repository-wide search-and-fix across `skills/`.
- qmd: three questions answered from the wiki (for example where a decision is recorded, what is still open for a module, which record holds a given measurement), each with one checkable answer.

**Measures** per run: tool-result bytes returned to the agent (the harness's tool log, summed by tool), bytes of files read, provider-reported input tokens where available, and pass or fail on the task's acceptance check. Any run where filtered output hid a line the check needed (the failure count, the first error, an exit status) fails quality. rtk's `gain` figures are reported beside the result, never as the result.

**Bar, fixed before the first run:** at least three runs per arm per task; the candidate's median of tool-result bytes plus file-read bytes is at least 20% below the baseline's median and the difference is larger than the baseline's range; quality passes on every candidate run. Ambient harness context is reported separately and is not part of the bar.

**Evidence:** the result table and the commands in the Workstation PR description; raw tool logs as run artifacts linked from it, not copied into records.

## Outcomes

| Result | Then |
| --- | --- |
| Bar met, quality held | The owner may admit the tool as a catalog item, with the pinned version and the reviewed hook config. `frugal` needs no change; update its `CREDITS.md` revision if the reviewed version differs |
| Bar missed or quality failed | Not admitted. Record the result in the Workstation PR and the threads register; `frugal`'s plain-command method stays the default |
| Inconclusive (range too wide) | More runs on the same frozen setup, not a changed setup |
