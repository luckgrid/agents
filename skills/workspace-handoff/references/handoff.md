# handoff

Progress or blocker note for another session, role or repository. Fill every required field from the skill router. Omit empty optional detail rather than inventing it.

## Template

```markdown
# Handoff: <short title>

## Intent, scope, acceptance
- Intent: …
- Scope (in / out): …
- Acceptance: …

## Location
- Repository: <org/repo>
- Branch: <name>
- Base ref: <develop|main|…>
- Base tip (full SHA): <40-hex or unknown>
- Integration target: <ref>
- Candidate tip (full SHA): <40-hex>
- Related repositories (if any): <org/repo @ full SHA or pending>

## Completed
- …

## Unresolved
- …

## Checks
| Check | Covered revision (full SHA) | Result |
| --- | --- | --- |
| … | … | pass / fail / not run |

## Review
- Findings and dispositions: … / none yet

## Recipient
- Workspace or role: …
- Requested next action: …

## Recovery
- Interrupted or partial operations: none / describe surviving state
- Do not: <destructive retries to avoid>

## Durable evidence
- Records / run notes (~/…): briefs, findings, receipts, board links
- Provenance: repository, branch, base/head SHAs, run id, review/check status

## Limits
- Partial or unavailable observations: …
```

## Rules for this mode

- The **candidate tip** is the full SHA the recipient must re-read. If the recipient sees a different `HEAD` or branch tip, treat checks and review coverage as stale until re-run at the new tip.
- Portable copies stay free of `/home/…` paths and Herdr IDs. A Workbench-local copy under `~/…` may add a "local attachment" section the recipient discards when moving notes.
- Blockers name the exact refused command or missing authorization; do not work around guest boundaries.
- For publication or host steps, point at the environment's publication skill when available (in Workbench, `workbench-handoff`, its `dev` mode); otherwise list the public next action and stop.
- **Owner action blocks are paste-safe.** Each command stands alone on its own line and appears only when it is the actual next owner step; don't add `wb done` or `wb sync` by habit or bundle them with the draft step. Never chain (`&&`, `;`, pipes), use command substitution, or hand the owner a guest-authored paste script. A multi-step fallback belongs in the environment's publication packet (Workbench: `workbench-handoff`, `dev` mode), whose steps are individually gated; don't invent a parallel packet schema.
- **Workbench draft PR contract (ordinary single-candidate path; `workbench-handoff` `dev` is the authority).** For one new draft candidate on its original topic branch, write a sibling `~/.workers/records/controller/results/<ID>.draft` of plain `KEY VALUE` lines (space-separated), with all four fields present:

  ```text
  repo <repository name>
  branch <topic branch>
  sha <full 40-hex candidate SHA>
  title <the PR title, one line>
  ```

  The owner block in the result is then exactly one standalone line:

  ```text
  wb draft <ID>
  ```

  It opens a draft only: it implies no merge, install or land, and `wb ship` is never the default. An observations-only result has no `.draft`. Do not invent a replacement branch for this ordinary path. Rebased tips that already have an open PR, and named multi-candidate `.drafts/<name>` requests, stay in installed `workbench-handoff` `dev` (still one standalone owner command); do not duplicate those contracts here.
- Point at durable evidence so a recipient can resume after workers stop and the worktree is removed; do not leave the only copy inside a disposable checkout.
