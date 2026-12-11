---
id: AS-REC-2026-12-11-PIVOT-AUDIT
kind: research
title: System alignment pivot audit (Agents)
summary: "TH-45 audit of Agents against the system-alignment goal, in the form of Site System #18. Product skills and new modules are re-sequenced behind token economy (TH-04/TH-05), shared contracts (TH-62), and guest pin discipline."
status: proposed
created: 2026-12-11
updated: 2026-12-11
related: [WN-GOAL-SYSTEM-ALIGNMENT, WN-THREADS, SS-REC-2026-12-10-PIVOT-AUDIT, AS-STATE, AS-PROGRAM]
---

# System alignment pivot audit (Agents)

**Source.** System-alignment hub, 2026-12-11. Form follows [Site System #18](https://github.com/luckgrid/site-system/pull/18). Read Agents `main` at `04710f9` and Wiki Nest `main` at `a92b1f7` or later.

**Status: proposed.**

## The owner's direction

TH-45: infrastructure and system-wide goals before individual products, apps and tools. Agents ships portable skills and budgets (TH-04); the AI-system rename waits (TH-12). No default session records (owner, 2026-12-08).

## Steps, re-sequenced

| Work | Position | After the pivot (proposed) |
| --- | --- | --- |
| `frugal` + size budgets (#43) | Landed `5e02d1d` | Unchanged; next is consumer adoption in Workstation |
| Exact-head CI (#44) | Landed `04710f9` | Unchanged |
| Slim `program.md` / council / workspace cores | Open | Keep; budget gates already warn |
| M6 `design-system`, M9 `triage` | Not started | **Paused** behind TH-62 and the C9 survey close |
| Writing capability P8–P10 | Evidence outline only | **Re-sequenced** after Writing System / Resources contracts qualify |
| AG2 shared instructions, AG3 settings | After AG1 cutover | Unchanged order; no new pin until budgets land in consumers |
| Installed pin upgrade | Still `44f44ca…` | **Hold** until Workstation adopts `frugal` and budgets (TH-04) |

## Alignment with the system goals

| System goal | Agents today | Gap |
| --- | --- | --- |
| Token economy (TH-04/05) | `frugal` and budgets on `main` | Workstation STATE/skills not yet under budgets; pin unchanged |
| Shared contracts (TH-62) | Not a contract owner | Consume presentation roles once C9 closes; no adapter |
| Visible `wiki/` (TH-55) | Present | None |
| Focus pivot (TH-45) | This record | Owner accepts re-sequencing |

## Findings

| ID | Severity | Finding | Disposition |
| --- | --- | --- | --- |
| AS-R05 | minor | STATE still described `#43` as unmerged while `frugal` is on `main` | Fix in a follow-up STATE edit on this branch |
| AS-R06 | nit | Product modules M6/M9 would compete with system-alignment focus | Mark paused until TH-62 promotes |

## Owner questions

None new for Agents; pin upgrade stays a Workstation decision.
