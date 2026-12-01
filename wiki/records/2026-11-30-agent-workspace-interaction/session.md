---
id: AS-REC-2026-11-30-WORKSPACE-INTERACTION
kind: session
title: Agent workspace interaction discovery
summary: "Owner-directed exploration of an operator pane, interactive scratchpad and optional diagnostics dashboard; portable workflow patterns and Workbench experiments."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-ARCH-CONTROL-RECORD-AUDIT, AS-ARCH-CONDUCT-SESSION-MIGRATION, AS-REC-2026-11-24-AUTONOMOUS-WORKFLOW-CONTRACTS, AS-ADR-0003]
---

# Agent workspace interaction discovery

## Intent

The owner wants to capture emerging agent workflow patterns as source-backed research, then refine them into systematic operations in Workstation's Workbench and reusable skills, tools and configurations in Agents.

The immediate example is a Herdr workspace, or a tab within one, with three complementary surfaces:

- A primary agent operations pane, using a selectable harness/model. The operator coordinates other panes through the session backend and appropriate skills and tools; defaults can be selected later.
- A substantial interactive scratchpad for notes, composing prompts and developing ideas. It should synchronize automatically with the operator. A possible extension is a loop of agents, harnesses and deterministic tools that reads, organizes and proposes or applies scoped updates to existing context, state, stores and configurations.
- An optional tools dashboard for backend inspection, debugging, triage and development. Start with a small view; eventually compose multiple native tools, applications and TUIs.
- Agents need guidance for selecting and coordinating these capabilities across different scenarios, not just one static terminal layout.

The outcome requested is structured documentation, with sources, examples and open-source references, in Agents. The owner has not requested runtime implementation, a new namespace, default harness/model, specific pane geometry, or a particular storage engine.

## What was checked

The session read the Agents root README, wiki README, records index, STATE, the 2026-11-20 Control/Record/Audit proposal, the 2026-11-24 Conduct/session and Council record, and the autonomous workflow contracts research. The branch was created from observed main commit `7879714e1de6df42d46f60a468a5a433bb6faa8f`. A source survey consulted Herdr's official automation/CLI/socket documentation and public upstream documentation for candidate tools; see [research](research.md).

Earlier Control/Record/Audit research concerns standing responsibilities and independent audit workflows. This episode concerns interaction surfaces that can be used within such roles. A scratchpad pane is not necessarily a Record agent, a diagnostics view is not Audit, and a pane is not an execution or permission boundary. The earlier Control default of Agent above Shell remains intact; the three-surface profile is an additional candidate.

Conduct/session research separates portable session capabilities from products. Herdr is the immediate experiment backend; no backend name is proposed as a public namespace. Autonomous workflow research separates native events from verified outcomes and durable work from PRs. Apply those distinctions to scratchpad synchronization and context continuity.

## Decisions and questions

Owner direction: capture and research this pattern now; the operator, scratchpad and optional dashboard are the conceptual surfaces. Automated coordination and potential multi-agent context maintenance are desired directions, not blanket authorization for mutations.

Session proposals (not owner decisions):

- Separate note capture from explicit action intent; synchronization may be automatic without automatically executing prose.
- Make scratchpad source and derived context distinguishable. Reuse existing record and work-unit contracts; do not create a parallel wiki or universal store.
- Begin with one standing operator and optional on-demand workers. Keep one writer per shared authoritative record and maintain independent review.
- Treat the dashboard as a replaceable projection of operational evidence, not an orchestration or security authority.

Open questions for a follow-on design session: What content types and explicit submit gesture are most useful? Should the scratchpad be per workspace, per tab or per work unit? Which records are private and which can graduate to public wiki? Which operations may be automatically applied under an existing authorization? What offline and conflict behavior is required? Which profile variants and defaults fit daily use? How should a controller observe the workspace without becoming a second operator?

## Evidence

Observed source documents and external references support feasibility of a research prototype. No guest commands, Herdr version or live pane state were inspected; no upstream package was installed or benchmarked. Native API documentation is upstream-reported functionality, not proof that the installed Workbench backend supports it. Public records deliberately omit private paths, contents, identities and session handles.

## Proposals

See [workflow patterns](patterns.md) for a candidate lifecycle, responsibilities and examples, and [source survey](research.md) for experiment gates and ownership. Prefer a report-only prototype and existing Workbench lifecycle evidence before creating a service or new skill family. Capture failed trials and design revisions as dated records rather than silently rewriting this episode.

## What's next

Coordinate a Workstation design session and an Agents portable-method session. Agree on terms, interfaces, authority and evidence; prove a minimal local-first workspace with an editable scratchpad and read-only dashboard; then assess whether existing skills can compose the method or need a narrowly demonstrated extension. Do not cut over Conduct/session, change installed pins, edit live configurations or publish private notes as part of this record.
