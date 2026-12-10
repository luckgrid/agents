---
id: AS-STATE
kind: state
title: State
summary: "Where luckgrid/agents stands now: twelve source skills on main (frugal is a candidate in #43), first pin 44f44ca… installed by U16, validator parity on main, and the open gates and holds. Current position only; history is in git."
status: active
created: 2026-11-12
updated: 2026-12-09  # AG-R04: candidate vs main; holds restored
related: [AS-PROGRAM, AS-ADR-0001, AS-ADR-0002, AS-ADR-0003, AS-ARCH-GUEST-INSTALL, AS-REC-2026-11-28-U16-CELL-S1]
---

# State

Current position only. The full history of this page, up to 2026-12-07, is the [last long STATE at `d6b5018`](https://github.com/luckgrid/agents/blob/d6b5018ea0b3877d05743e513dcd47564fcb07fb/wiki/records/STATE.md); everything since is in `git log` and the PRs. Merged **source**, the **pin**, **U16 installation** and **admitted** runtime proof are separate gates.

## Now

| Area | Position |
| --- | --- |
| Source skills | Twelve on `main` at `d6b5018`: `workspace`, `workspace-open`, `-worktree`, `-status`, `-maintain`, `-handoff` (M10); `council`, `council-review`, `council-remediate` (M2); `orchestration` (M3); `wiki` (M4); `grill` (M5). Candidate, not merged: `frugal` (M8) in [#43](https://github.com/luckgrid/agents/pull/43) |
| Installed pin | `44f44ca2da5e44582689e54c906c43cc9e635e94` (#32), set by [Workstation #123](https://github.com/luckgrid/workstation/pull/123); U16 installed it on 2026-11-28 (12 skills from the pin, 8 from Workbench). `main` is ahead of the pin (#38 handoff guidance, #40 parity); no newer pin |
| Cell S1 | Claude and Cursor harness checks accepted. Still open: owner evidence-window checks 5 and 8, Codex checks 3 and 6, and check 10's worker half ([record](2026-11-28-u16-cell-s1-reconciliation.md)) |
| Validator | `scripts/check.sh` is the production check. `agents-check` (Rust, `crates/`) has native parity on `main` (#27, #40); #43 adds a size-budget check (`--budget`, `budgets.toml`), unmerged. U16 copies skill folders, not the validator binary; runtime admission is separate. The [AG1.2 contract](../architecture/ag12-check-contract.md) is proposed; checker cutover and Moon admission are open |
| Size budgets (#43, unmerged) | `budgets.toml`: `SKILL.md` warn 6 KiB / fail 8 KiB, references warn 8 / fail 12 KiB, descriptions warn 640 B, STATE warn 6 / fail 8 KiB. Warnings now: `program.md` (warn-only until slimmed), `council` and `workspace` cores, `council`'s description |
| Records | No default session records (owner, 2026-12-08). A change's record is its commits and PR; threads live in Wiki Nest's register (TH-04, TH-05, TH-12, TH-16, TH-17). Write a record only for a decision, durable research or an incident; evidence an environment requires (receipts, run history, private evidence) is still kept where it says (`frugal` `records`, #43) |

## Open

| Item | Next |
| --- | --- |
| Slim `wiki/program.md` to the current plan | Follow-up in this planning phase; then give it a `fail` limit |
| Slim the `council` and `workspace` cores under 6 KiB | Follow-up; both are installed skills, so review the change |
| rtk and qmd trial | [Plan](../architecture/frugal-tool-trials.md) is proposed; admission is Workbench's catalog decision in Workstation |
| Workstation's own rules on top of `frugal` | In Workstation: guest skills to short cores, its STATE, its budgets file |
| Guest named-ref sync after #35/#36 | Open in the guest ([closeout](2026-12-01-workspace-interaction-communication-integration.md)) |
| `council` F1: admitted review-loop use | Pinned and guest-installed at `44f44ca…`; admitted loop use still needs Workbench's side |
| P11 packaging contract | [Proposed](../architecture/p11-packaging-contract.md); consumer pair B (`wiki` + `workspace-handoff`) chosen 2026-11-27 |
| M6 `design-system`, M9 `triage` | Not started ([roadmap](../program.md#order)) |
| AG2 shared instructions, AG3 settings baseline with the agent-config overlay | After AG1 cutover ([steps](../architecture/agents-workspace.md#steps-and-proof-gates)) |
| Writing capability (P8–P10) | Evidence outline only; corpus ingress and authority audit outstanding; P9 qualification and P10 structural gates open; no registered write skill ([architecture](../architecture/writing-system.md)) |
| Proposed architecture, not built | [Coordination API](../architecture/workspace-coordination.md), [integration delivery](../architecture/integration-delivery.md), [conduct/session migration](../architecture/conduct-session-migration.md), [council phase two](../architecture/council-phase-two.md), [capability evolution](../architecture/skill-capability-evolution.md), [Control/Record/Audit](../architecture/control-record-audit.md) |

## Binding decisions

| Decision | Source |
| --- | --- |
| An agents monorepo; skills stay a package at `skills/`; public config defaults here, private overlay in agent-config, the stricter value winning for sandbox, deny and permission settings | [AS-ADR-0001](decisions/0001-agents-monorepo.md) |
| Fully custom modules in Luckgrid's own words, ideas credited; every skill `<namespace>` or `<namespace>-<name>` from one registry; three tiers whose rules only tighten downward | [README](../../README.md), [registry](../program.md#namespaces-owner-2026-11-14) |
| M3 is `orchestration`, not `multiplex` | [AS-ADR-0002](decisions/0002-orchestration-namespace.md) |
| Capability evolution D1–D10 is the accepted direction, not a cutover | [AS-ADR-0003](decisions/0003-portable-skill-capabilities.md) |
| U16 copies skill folders from an export of the pinned commit; no skills CLI | [guest install](../architecture/guest-install.md) |
| Token economy first (2026-12-08): `frugal` rules and budgets before Workstation cleanup; no default session records; prefer standard tools and libraries to custom skills built on top | TH-04, TH-05 in Wiki Nest's threads register |
| Keep the `agents` name; the AI-system rename waits | TH-12 |
| Public repository: no hostnames, account names, emails, IPs, keys or tokens; paths as `~/…` | [README](../../README.md#no-secrets) |
