---
id: AS-ARCH-SESSION-ROUTINE
kind: architecture
title: Session start and stop routine
summary: "Proposed: what a session reads at start, what it writes back at stop, and what it must not re-derive, with a read budget, so a session costs few tokens once work is tracked in a tracker and a board snapshot exists."
status: proposed
created: 2026-12-11
updated: 2026-12-12
related: [AS-ARCH-NEXT-STEP, AS-ARCH-WORKSPACE-COORDINATION, AS-STATE]
---

# Session start and stop routine

**Proposal, not a change to any skill.** Goal `system-alignment` (TH-05). It assumes the tracker migration and a board snapshot (both proposed in Tools #4: the tracker adapter contract and the board snapshot seed). Luckgrid's bindings (private; collaborator links only), pinned to Tools head `98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69`: [tracker adapter](https://github.com/luckgrid/tools/blob/98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69/docs/contracts/tracker-adapter.md) and [board snapshot](https://github.com/luckgrid/tools/blob/98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69/wiki/seeds/board-snapshot.md). After Tools #4 lands, prefer `main` paths; until then use these commit pins (not branch links). Until the snapshot exists, the fallbacks below apply. The `workspace-handoff` `kickoff` and `resume` modes and `frugal` `context` and `handoff` stay in force; this page orders them and sets limits.

## Start: read, in this order, and stop when you can act

| Step | Read | Budget | Skip when |
| --- | --- | --- | --- |
| 1 | The assigned item: its outcome, source ids, Human next, Agent next, acceptance, links. Not its whole comment history: the last handoff comment only | about 3 KiB | Never |
| 2 | The board snapshot's Markdown (`board.md`) | 4 KiB | The kickoff is self-contained and touches one repository |
| 3 | The owning repository's README and STATE | Their size budgets (6 KiB each) | Already read in this session |
| 4 | Revalidate refs: the branch tip and base against the packet's full SHAs (`workspace-handoff` `resume`) | One command | Never before a write |
| 5 | Only the records the item links, at their pinned revisions | As linked | Not linked |

Start costs about 15 KiB of reading in the common case. Anything beyond step 5 needs a reason in the session's first message.

**Must not re-derive:**

- Decisions and owner answers: link the ADR or goal-page line, never reconstruct the reasoning.
- Other items' status: read it from the board, not from each repository's STATE or PR thread.
- CI results: read the check status at the exact head; do not re-run checks to learn their state.
- Identity and mappings: thread ids, tracker keys and the identity map are looked up, never inferred from titles.
- The tracker binding: use the adapter contract's mapping, not trial and error against the tracker's API.

**Must not read by default:** the whole threads register, whole goal pages, closed or frozen items, other repositories' wikis, full PR conversations (unresolved threads only), and history of records.

## During

- Work only the Agent next of the assigned item. If the scope turns out wrong, stop and write a Human next, rather than widening it.
- No running commentary in the tracker. At most one comment per milestone that changes whose move it is.

## Stop: write back, once

| Where | What | Who |
| --- | --- | --- |
| Commit | Conventional Commits subject; the handoff packet with Human next and Agent next; trailers `Goal`, `Workbench-Role`, `Workbench-Harness`, `Refs`, `Next-Actor` | The session |
| PR description | Updated in place: summary, Human next, Agent next, packet | The session |
| Tracker item | One `hand_off`: packet comment, both blocks rewritten, `owner-step` set or cleared, status if it changed | The designated writer only; others leave it in the PR and the writer syncs it |
| STATE | Only when the repository's current position changed (a landing, a new hold) | The session, in the same PR |

**Must not write:** session records (owner, 2026-12-08), progress notes in wikis, a second copy of status in a goal page or STATE, the board snapshot (a tool writes it), or anything with secrets, hostnames, account identifiers or machine paths.

## When something is missing

| Missing | Do |
| --- | --- |
| No board snapshot yet | Read the tracker's saved views through one `list` call; if the tracker is unavailable too, read the owning STATE only |
| Tracker unavailable | Work from the PR and the packet; write the handoff into the PR only and say the tracker is unsynced |
| Snapshot older than its stale age | Use it for orientation only; read CI and the branch tip live before any decision |
| Refs moved since the packet | Checks are stale: re-run or report and stop (`resume`) |
| Kickoff has no acceptance | Write a Human next asking for it, with a proposed acceptance, and stop |

## Measuring

The record's pilot measure P5 compares tokens, reconciliation time and owner interruptions before and after. Record per session: bytes read at start, number of tool calls before the first edit, and whether anything was re-derived. Lower the budgets when the data allows; raising them is an owner decision, as with `budgets.toml`.
