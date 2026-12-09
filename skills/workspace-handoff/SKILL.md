---
name: workspace-handoff
description: >
  Hand off and resume bounded work across sessions, roles or repositories:
  kickoff notes, progress or blocker handoffs, review requests pinned to exact
  commits, post-landing resume, and portable bulk-transfer packaging for
  owner-run host publication scripts. Durable evidence stays discoverable after
  workers and worktrees close; ordinary cleanup is not history prune. Loads
  workspace base rules. Use when leaving work for another actor, picking up a
  note, invalidating stale checks after a tip moves, or staging an inspectable
  publication package for the environment's file exchange. No central ledger.
license: Apache-2.0
compatibility: herdr >= 0.9.5 when Herdr observations are included; HERDR_ENV=1 for those steps.
---

# workspace-handoff

Load the `workspace` skill's model, environment-policy preflight and hard rules first. If `workspace` is not installed, stop. In Workbench, also load `workbench-guest-rules` and `workbench-herdr` when those steps apply; if required guest rules are unavailable, stop before guest-only actions. When cleanup or history is in scope, also load `workspace-maintain` `retention`.

This skill writes **resumable notes**, not a runtime ledger. It never promotes, opens PRs, lands, installs or starts agents. The recipient **revalidates** current refs, tips and checkout state before acting. A changed candidate SHA, base tip or check coverage invalidates the note's checks and plan: report and stop, do not continue on stale evidence. Notes and linked receipts remain readable after the original session or worktree closes; do not rely on the checkout as the only copy.

## Portability

Portable notes use repository locators (for example `luckgrid/agents`), branch names, full commit SHAs and role or workspace names. Do **not** put machine-specific paths (`/home/…`) or Herdr workspace/pane IDs in a note meant to travel. Local paths and live IDs belong only in an ephemeral session attachment the recipient resolves again.

## Required fields (every handoff or resume note)

Bounded form: when `frugal` is installed, you may write the note in its `handoff` packet form (mission, refs, checks, next action; about 2 KiB). Every field below stays required, and the hard rules on publication and evidence below are unchanged. If `frugal` isn't installed, use this table alone.

| Field | Content |
| --- | --- |
| Intent, scope, acceptance | What was asked; what is in and out of scope; how done is judged |
| Location | Repository, branch, base ref, integration target, **full candidate SHA** |
| Progress | Completed work; unresolved work |
| Checks | Commands or gates run, and the **exact revision** each covered |
| Review | Findings and dispositions (or "none yet") |
| Recipient | Receiving workspace or role, and the requested next action |
| Recovery | State of any interrupted or partial operation; what not to retry blindly |
| Durable evidence | Locators for records/run notes holding briefs, findings, receipts (home-normalized `~/…`); enough provenance to judge freshness and conflicting outcomes |

## Hard rules

- One writer per checkout; one integrator per shared target. A handoff does not authorize editing another session's checkout.
- Refresh Git registration, refs/tips and (when used) Herdr association before mutation after resume.
- Partial or unavailable Git or Herdr observations stay explicit; never invent a clean or idle state.
- When the note asks for publication, keep promote, exact-candidate check, PR create/update and landing as distinct host-owner steps. Cleanup is a separate step too, run by whoever the environment's rules authorize (in Workbench, the operator), not necessarily the owner. Resource cleanup (workers, eligible worktrees, panes) must leave retained history intact; context pruning is an explicit environment action, not part of ordinary done/tidy. Name the environment's publication skill for the host packet (in Workbench, `workbench-handoff`) when installed; if it is unavailable, stop before environment-only publication steps and keep the public fields above.
- **Owner action blocks stay paste-safe.** Give the owner standalone commands, one per line, each only when it is the actual next step. No chaining (`&&`, `;`, pipes), no command substitution, and no guest-authored paste script in a note or result. Any multi-step fallback belongs in the environment's publication packet with individually gated steps, not in a parallel packet you invent. For Workbench, the ordinary single-candidate draft path is four plain `KEY VALUE` fields (`repo`, `branch`, full 40-hex `sha`, nonempty one-line `title`) plus one owner line `wb draft <ID>`; see [handoff](references/handoff.md). Rebased open-PR tips and named multi-candidate requests defer to installed `workbench-handoff` `dev` without restating them here.
- Bulk publication helpers (inspectable scripts staged through the environment’s file exchange) reduce repeated typing. Keep package identity, quarantine/inspection, safe extraction, acceptance, script review, execution and publication as separate owner actions; successful transfer never implies script-execution or publication authority. See `bulk-transfer`.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `kickoff` | [kickoff](references/kickoff.md) | Compact session start note |
| `handoff` | [handoff](references/handoff.md) | Progress or blocker handoff |
| `review-request` | [review-request](references/review-request.md) | Review pinned to base and candidate commits |
| `resume` | [resume](references/resume.md) | Revalidate and continue, or record post-landing state |
| `bulk-transfer` | [bulk-transfer](references/bulk-transfer.md) | Inspectable host script/manifest via environment file exchange |
