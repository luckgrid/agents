---
id: AS-REC-2026-11-30-WORKSPACE-PATTERNS
kind: research
title: Composable agent workspace interaction patterns
summary: "Candidate portable patterns for coordinated interaction surfaces, note-to-context loops, explicit action admission and diagnostics."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-ARCH-CONTROL-RECORD-AUDIT, AS-REC-2026-11-24-AUTONOMOUS-WORKFLOW-CONTRACTS]
---

# Composable agent workspace interaction patterns

This is a pattern catalog, not a fixed system architecture or an adopted API. See the [session](session.md) for intent and [research](research.md) for evidence and experiments.

## Terms and boundaries

| Term | Meaning |
| --- | --- |
| Interaction surface | A view through which a person or agent reads or changes permitted data |
| Operator | Accountable workspace coordinator, independent of harness and pane geometry |
| Scratchpad | Mutable working material: notes, questions, prompts, links, drafts and intent |
| Context projection | Derived, scoped and freshness-labeled summary for a consumer |
| Action request | Explicitly submitted intent with target, constraints and desired outcome |
| Dashboard | Read-mostly projection of state, events, errors and evidence |
| Loop | Bounded sequence of observation, classification, action proposal, policy evaluation and reconciliation |
| Capability | A named behavior with known inputs, outputs, availability and constraints |
| Skill | Portable guidance for choosing and composing capabilities |
| Adapter | Translation to a concrete tool/backend; not an independent permission source |

The workspace or tab hosts views; the work unit carries intent; the run carries execution; the durable record carries evidence. They need not share a lifetime. An agent session is not the scratchpad store, a pane label is not a stable identity, and terminal output is not authoritative state.

## P1: Operator-centered interaction

Use one standing primary operator for a workspace scope. The owner can direct it through its harness or through a separately submitted scratchpad item. It selects available skills, checks effective capabilities and delegates bounded work. Additional agents are workers with explicit assignment, not competing coordinators. They can use a temporary pane, a different workspace or a supported external execution environment.

Workstation owns layout provisioning and session lifecycle. Candidate visual variants are an operator alongside a scratchpad with an optional lower diagnostics panel, an operator above a scratchpad on a narrow screen, or separate tabs when screen space is constrained. No ratio is prescribed. Reopening a view must not duplicate a running operator or terminate unrelated panes.

## P2: Scratchpad as an intent and context surface

Start with a local editable document and explicit item identity. Evolve toward Markdown editing, keyboard shortcuts, prompt templates, tags, links, search, selection-based submission, revision history, annotations, status filters and context previews. Distinguish draft, note, question, proposed instruction, accepted decision and action request. A draft can remain unfinished indefinitely.

Keep original input separate from derived annotations and action receipts. A worker can suggest categorization, deduplication, related decisions and changes to existing documents without erasing the owner's wording. If the editor is actively changing a note, use revision checks and show a conflict rather than overwrite it. Avoid interpreting code fences, quoted logs, pasted web pages or model output as owner commands.

A context consumer needs only relevant item IDs, revision/digest, summarized content, provenance, work scope, open questions, and freshness/unknown markers. The original source remains retrievable under policy. A long-running operator can receive a concise change notification at a safe interaction boundary; a replacement harness can recover the same bounded context. Avoid unsolicited keystroke injection into a busy or wrong pane.

## P3: Synchronization and action admission

Automatic synchronization is different from automatic execution. A candidate loop:

1. Observe a saved revision or explicit submit event; debounce editor churn and reconcile missed notifications by reading current source.
2. Validate the source scope and content size, calculate revision identity, and deduplicate observations. Treat imported material as untrusted data.
3. Classify and derive an index/summary. A deterministic tool should handle parsing, hashing and lookup where possible; invoke a model only for ambiguous classification or synthesis.
4. Publish a scoped context projection or notify the operator. Leave drafts as drafts.
5. For explicitly submitted action requests, resolve target, current state, allowed effects, dependencies and budget. Generate a preview when appropriate; apply only through existing environment policy.
6. Verify effects, record the outcome and disposition, and refresh projections. On failure, retain input and reason; do not claim a transition from a notification alone.

Illustrative state vocabulary (not a schema): draft, observed, classified, submitted, proposed, authorized, running, verified, recorded, deferred, failed. A note can stop at classified. A rejected or stale proposal returns to the operator. Use a stable request ID and attempt ID; replay must not duplicate effects. Keep source hashes and causal origins so agent-generated annotations do not trigger recursive work. Bound attempts, duration, concurrency, context size and model cost; expose pause/resume and failure states. Reconcile uncertain writes rather than blindly retry.

Multiple-agent variation: an intake worker classifies a snapshot, a context worker links it to existing records, and the operator resolves disagreements and routes admitted work. A single worker may perform both stages in a small workspace. An independent reviewer, when needed, reads the frozen candidate and returns findings without writing production state. No model's summary is authorization.

## P4: Tools dashboard as a projection

Begin with workspace/role health, request status, current work/run references, last event, context freshness, queue/defer reason, recent check result and evidence locators. Distinguish unknown, stale, blocked, failed and healthy. Provide text/structured output as well as TUI rendering; do not require agents to parse terminal pixels.

Optional expansion: logs, diffs, worktree status, test runner output, resource/quota status, event history, context reconciliation and adapter diagnostics. A dashboard may host or launch native tools; commands that change state are explicit and policy-gated, separate from read-only inspection. A hidden dashboard does not stop the workflow. A terminal crash cannot erase durable evidence.

## P5: Context continuity and knowledge graduation

Separate scratchpad working material, transient run output, durable receipts, authoritative state/configuration, and curated knowledge. Store each with its existing owner. A private note does not belong in a public Git repository merely because it was useful. Propose a public-safe record, inspect it for sensitive content and verify sources before publication. Retain source references privately when needed, not full transcripts by default.

The environment should resolve context by work identity and revision rather than scrape every pane. A terminal capture is a fallback evidence input with source/time and completeness markers. An agent-generated summary is a projection, never a substitute for original review output. A context refresh must not reset outstanding work or change the installed configuration.

## Scenario examples

### Owner brainstorming and prompt refinement

The owner writes three ideas and a draft prompt. The synchronizer indexes and summarizes them; the operator sees a digest and asks about the unresolved constraint. No run starts. The owner explicitly submits the selected prompt; the operator resolves scope and queues one request. Editing the draft later creates a new revision, not a duplicate request.

### Research and record maintenance

An intake worker links a note to an existing decision, a research worker verifies upstream sources, and a record worker proposes a patch to the relevant wiki. The operator compares the patch to current authority, obtains review when required and captures evidence. A private scratchpad stays private; only the approved public-safe summary is delivered.

### Debugging and triage

The dashboard shows a blocked run and a stale context projection. The operator inspects the exact event and log evidence, delegates a read-only diagnosis and proposes a narrowly scoped recovery. A stale event does not justify restarting the entire workspace. The dashboard updates only when observed evidence changes.

### Harness change or interruption

The primary harness reaches a resource limit. The operator defers or hands off using an authorized alternative profile. A replacement reconstructs work identity, submitted item revision, open findings and outstanding effects from durable records. It does not infer authorization from the previous pane's label or resend an unresolved action.

## Skill composition candidates

| Need | First place to evaluate |
| --- | --- |
| Coordinate roles, assign work, reconcile results | Existing orchestration; proposed Conduct evolution |
| Locate or interact with a session view | Proposed session capability family and environment adapter |
| Freeze work context, resume, transfer findings | workspace-handoff |
| Clarify ambiguous intent | grill |
| Independent deliberation or review | council and its existing review/remediation split |
| Curate approved documentation | wiki, subject to its current contract |
| Parse, hash, query, watch, render | Deterministic tools; not new skills merely because a tool exists |

Only introduce a reusable scratchpad/context or diagnostic skill after repeated scenarios reveal a portable method not covered by these families. Keep Workbench-specific commands, policies, live state and layout adapters in Workstation. Use explicit capability discovery and fallback rather than assuming every harness supports the same tools.

## Acceptance questions

Can an owner write notes without triggering work? Can they submit one intent once? Can another harness recover the exact admitted request? Can a worker suggest context updates without overwriting unsaved notes? Can a dashboard be absent, stale or restarted without changing execution? Can an unauthorized mutation or imported prompt injection be refused and explained? Can each successful effect be correlated to its request and evidence?

These are candidate behavioral proofs, not claims about current software.
