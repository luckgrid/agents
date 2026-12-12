---
id: AS-ARCH-NEXT-STEP
kind: architecture
title: Next-step convention: Human next and Agent next
summary: "Proposed: every open work item states its next step as two separate blocks, Human next (an owner action or decision, with the question and a recommendation) and Agent next (the kickoff, scope and acceptance), carried the same way in the tracker template, a label and PR and commit text."
status: proposed
created: 2026-12-11
updated: 2026-12-12
related: [AS-ARCH-SESSION-ROUTINE, AS-ARCH-WORKSPACE-COORDINATION, AS-STATE]
---

# Next-step convention: Human next and Agent next

**Proposal, not a change to any skill.** Goal `system-alignment` (TH-05 in Wiki Nest's threads register). The workspace skills keep their current text; the tracker migration's last stage (L5) updates them after this page is accepted and landed. It is portable: Luckgrid's tracker binding (Linear) and its adapter live in Tools' tracker adapter contract; nothing here depends on one tracker. Luckgrid's bindings are proposed on Tools #4 (private; collaborator links only), pinned to Tools head `98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69`: [tracker adapter](https://github.com/luckgrid/tools/blob/98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69/docs/contracts/tracker-adapter.md) and [board snapshot](https://github.com/luckgrid/tools/blob/98840c9afe4226b1345532023e8b9a90c138c3de4eba88d8d7c04927ce2cdd69/wiki/seeds/board-snapshot.md). After Tools #4 lands, prefer `main` paths; until then use these commit pins (not branch links).

## Why

A session that picks up an item today has to work out whose move it is and what that move is, by reading threads, STATE pages and PR conversations. The owner has to find the decisions that wait on them in the same places. Splitting the next step in two, every time and in the same shape, makes both cheap: the owner reads only Human next, an agent reads only Agent next, and a board can count them without a model.

## The two blocks

Every open item, PR and handoff carries both blocks. Either may be `none`, but never both while the item is open.

**Human next** is what only a person (usually the owner) can do:

| Field | Content |
| --- | --- |
| Kind | `decision` or `action` (a setting, a purchase, a key, a local check, a merge) |
| Question | One question, answerable in a word or a choice; for an action, the exact step |
| Options | Two to four, when it is a decision |
| Recommendation | Required for a decision: the option, and why in one sentence |
| Blocks | What waits on it (the Agent next below, other items) |

**Agent next** is what a session can do without asking:

| Field | Content |
| --- | --- |
| Kickoff | One line a new session can start from, or a link to a fuller kickoff |
| Scope | In and out, one line each |
| Acceptance | Checkable outcomes |
| Inputs | Refs at full SHAs, items, records; nothing to re-derive |
| Starts when | `now`, or after the Human next above |

**Whose move** follows from the blocks: if Human next blocks Agent next, the item waits on a person; otherwise it is agent-ready. Nothing else (assignee, status) decides it.

Rules:

- A decision without a recommendation is not ready to ask. Write the recommendation, or move the work into Agent next as research.
- Keep the blocks short: about 6 lines each. Detail goes behind a link.
- Never put an agent instruction in Human next or an owner question in Agent next; split them.
- When the owner answers, record the answer where decisions live (the owning wiki or ADR), then rewrite both blocks. The answer itself is not kept in the item.

## Carriers

| Carrier | How it carries the split |
| --- | --- |
| Tracker item | Description sections `Human next` and `Agent next`, right after the outcome and its source ids; agent detail in the collapsible `Agent notes`. Rewritten in place, never appended |
| Tracker label | `owner-step` is set exactly when Human next blocks Agent next, and cleared when answered. It drives the owner's view. No second label: agent-ready is the absence of `owner-step` on an open, ready item |
| Tracker comment | A handoff comment carries the packet below; status changes come with one |
| PR description | Summary, then `Human next` and `Agent next`, then the handoff packet; updated in place as the PR moves |
| Commit | The handoff packet as the body, with the `Next:` line split in two; trailers last |

Handoff packet (from `frugal` `handoff`), with the split:

```text
Mission: …
Refs:
- …
Checks:
- …
Human next: <decision|action>: <question> Recommend: <option>, because …
Agent next: <kickoff line>; acceptance: …
```

Trailers on the commit that ends a push:

```text
Goal: system-alignment
Workbench-Role: <role>
Workbench-Harness: <harness>
Refs: <tracker key>
Next-Actor: owner | agent | none
```

`Refs:` links the tracker item (never a closing word such as `closes` or `fixes`). `Next-Actor:` is **decided on trial** (owner, 2026-12-11): `owner | agent | none`, beside `Refs:`, so a board can read whose move a PR is from its head commit without a model reading the PR thread. Commits are immutable, so the PR description stays the current truth; the trailer is a hint at that head and goes stale when a new commit lands. End the trial only with a measured comparison against reading the PR description's blocks (see Open).

## Example

```markdown
## Human next
- Kind: action
- Question: Place read-only tracker and GitHub metadata keys in the approved vault for the first `board-snapshot` live run
- Blocks: Agent next

## Agent next
- Kickoff: Build `board-snapshot` per the Tools seed, fixtures first
- Scope: in: read-only GitHub and tracker reads, JSON and Markdown output; out: writes, scheduling
- Acceptance: fixture tests pass; one live read-only run matches the views
- Inputs: the seed at its merged SHA
- Starts when: after the Human next above
```

## Open

- Whether the workspace skills' `pr` and `handoff` modes adopt the split directly, or through `frugal` `handoff` only (L5).
- When to end the `Next-Actor:` trial: after the board snapshot reads the trailer for a cycle, compare miss rate against reading the PR description's Human next / Agent next blocks; keep or drop by that evidence.
