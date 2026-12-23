---
name: council
description: >
  Coordinate independent review and remediation at pinned Git commits. Use when
  preparing a review request, merging findings from several reviewers, keeping a
  review record, or proving a check before saying done. Routes explicit reviewer
  and author turns to council-review and council-remediate. Supports single-lens
  turns, named profiles, and file or emitted JSON results.
license: Apache-2.0
compatibility: Git and a shell; no harness, multiplexer or herdr needed. Moving text between agents is the environment's job.
---

# Council

Portable file-based review loop. Environment and project rules may only tighten
it. Never install, update or configure tools to run a council. This skill itself
starts no agent and pushes nothing. Neither a parser nor Workbench's proposed F1
(`wb-flow review`) is assumed installed.
A guest source pilot may load skill folders from a pinned checkout before U16;
do not equate source instructions with admission.

## Roles and routing

| Role | Action |
| --- | --- |
| Requester / orchestrator / coordinator | Pin range; prepare one briefing; choose profiles and lenses; validate and persist captures (`request`) |
| Reviewer | Read-only full-range review or recheck through one lens: `council-review` |
| Author | Verify findings, fix, commit and report new head; never push: `council-remediate` |
| Synthesizer | Merge findings, preserve minority and contested results (`synthesize`) |

The optional coordinator also dispatches independent reviews by the route the
environment allows, then requests remediation and rechecks; do not write
production fixes while coordinating or invent an installed audit role.

Select the mode by task (ask if ambiguous). Load only its reference, plus any
explicitly required dependency: `request` and `synthesize` also need
`council-review`'s `review` reference for the markers and result schema.
Reviewer and author turns require a start line or brief explicitly naming their
skill and input file; this is an instruction, not harness enforcement. Fixed start prompts name only the skill (or a brief
loading pinned skill text) and request/input file location. Transfer agent-written
text by file, never pasted into prompts. Only the owner answers harness dialogs.

## Findings contract

- Pin base and head to full commit SHAs, not branch names. One lens per turn;
  each independent reviewer reads the entire range, with the same crafted
  briefing, never the author's session.
- Required lenses: `spec`, `standards`, `correctness`, as three separate turns.
  Add `security`, `tests`, `lean`, `operability` or environment lenses (e.g.
  UX/accessibility, dependency/API) by risk; no large team required.
  Two remediation rounds is a round budget, not a cap on lens turns.
- A profile may bind harness, resolved model and provider separately from lens.
  Record actual choices; model names do not prove provider diversity.
  Optional `profile_id` binds request and result.
- Verdict: `PASS` only with no blocker or major; otherwise `CHANGES`.
  At most ten findings, unique IDs (`F1`, `F2`, …), severity (`blocker`,
  `major`, `minor`, `nit`), file, line and reason grounded in code evidence.
- One JSON object between the markers defined only in `council-review`'s
  `review` reference. Never put markers in prompts, briefings or request
  files: echoed input must not be mistaken for output.
- Request output mode: `emit` prints the block for the environment to validate
  and persist (Workbench's read-only reviewer); `file` writes the named path
  only where reviewer writes are allowed.
- Missing, truncated, mismatched or invalid captures never pass. Reject or
  report operational `BLOCKED` outside the JSON verdict. Overall acceptance
  requires checks and all required profiles; one PASS cannot cancel an
  unresolved major or blocker.

## Hard rules

- A moved head invalidates the review: create a new request, not a continuation.
  Never overwrite accepted receipts.
- Authors never edit findings; put dispositions in a new file. Reject a finding
  only with evidence; recheck the rejection, never accept it automatically.
- Preserve raw captures, findings, dispositions, synthesis and rechecks,
  including multi-profile rounds, under environment retention rules (see
  `record`); ordinary cleanup is not history pruning.
- Portable files use `~/…` paths, no hostnames, accounts, emails or live session IDs.
- Name prerequisite skills. If a required rule or contract is unavailable, stop.

| Needs | Fallback if missing |
| --- | --- |
| `council-review` | Remain read-only; use the pinned review contract if available, otherwise stop and report operational `BLOCKED`: no result block, no invented markers or schema |
| `council-remediate` | Within authorized scope, verify findings, fix what holds up, commit and print full new head; preserve immutable findings and separate dispositions |
| Environment review flow | Hand the request file over by hand; requester validates and persists captured findings |

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `request` | [request](references/request.md) | Pin range, brief and validate captured results |
| `synthesize` | [synthesize](references/synthesize.md) | Merge several findings files |
| `record` | [record](references/record.md) | Retain reviews and dispositions |
| `verify` | [verify](references/verify.md) | Run and read checks before claiming done |

`review` and `recheck` route to `council-review` (use its `review` format for
both); `remediate` routes to `council-remediate`. Load those skills explicitly
when named; the same pinned-source fallback applies.
