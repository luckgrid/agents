---
id: AS-REC-2026-11-30-WORKBENCH-PROGRAM-ALIGNMENT
kind: planning
title: Workbench-aligned Agents development program
summary: "Successor research aligning the workspace interaction pattern with accepted progressive integration, standing Cursor operator coordination, current delivery holds and staged portable capability extraction."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-REC-2026-11-30-WORKSPACE-PATTERNS, AS-REC-2026-11-30-WORKSPACE-RESEARCH, AS-ADR-0003, AS-REC-2026-11-24-AUTONOMOUS-WORKFLOW-CONTRACTS]
---

# Workbench-aligned Agents development program

## Intent

Follow-up owner direction on November 30: review recent Workstation PRs and relate them to the workspace interaction research; make evidence-backed program recommendations. Agents development is to be coordinated inside Workbench by the standing Agents workspace operator, currently reported by the owner as Cursor CLI, using Herdr to orchestrate feature worktrees and integrate reviewed feature branches into guest-local develop. This is an operating direction, not authorization to bypass an installed helper, release gate or previously recorded hold.

The first episode was published as [Agents #35](https://github.com/luckgrid/agents/pull/35). This successor adds the Workstation basis and proposed dependency sequence without amending accepted decisions, historical session records, installed skill sources, STATE or roadmap. Workstation is private; the links below may require collaborator access. Keep private guest material out of this public record.

## What was checked

GitHub metadata for Workstation #112, #116 and #124–135 was read on November 30; selected maintained and draft documents were fetched at their exact revisions. The observed landed Workstation documentation baseline was `de6b054eb1dd4a6e95e826744f820f8f4fab6f10` (#132 squash). Agents #34 was verified merged at `7879714e1de6df42d46f60a468a5a433bb6faa8f`, the base of #35. No live guest inspection, independent code qualification or runtime tests were performed. The source review here is architectural synthesis, not an exact-head PR approval.

| Source | Observed GitHub state | Implication |
| --- | --- | --- |
| [WS #112](https://github.com/luckgrid/workstation/pull/112), [#116](https://github.com/luckgrid/workstation/pull/116) | Merged; decisions subsequently accepted Nov 27 | Standing operator integrates reviewed topics into develop; progressive release remains gated |
| [WS #124](https://github.com/luckgrid/workstation/pull/124), [#125](https://github.com/luckgrid/workstation/pull/125), [#126](https://github.com/luckgrid/workstation/pull/126) | Merged | Citation validation and sandbox details matter; first Agents pin and harness proof do not imply all roles are admitted |
| [WS #127](https://github.com/luckgrid/workstation/pull/127) | Merged Nov 28 | Persistent operator worktree ownership and one-event wake route, not arbitrary messaging |
| [WS #128](https://github.com/luckgrid/workstation/pull/128), [#129](https://github.com/luckgrid/workstation/pull/129) | Merged Nov 28 | Recovery of owned workspaces; distinguish idle restored shell from active jobs; live restart proof remains separate |
| [WS #130](https://github.com/luckgrid/workstation/pull/130) | Merged Nov 29; head 8d3746e2f957bfbd29f55ae49dbf8d7cd14efaac | Ordinary cleanup preserves history; final preview-only pruning, not destructive scratchpad retention policy |
| [WS #131](https://github.com/luckgrid/workstation/pull/131), [#132](https://github.com/luckgrid/workstation/pull/132) | Merged Nov 29 and 30 respectively | Roadmap-based owner actions and accepted infrastructure-first strategy; proposals not executable by editing Markdown |
| [WS #133](https://github.com/luckgrid/workstation/pull/133) | Open draft at 0a796fd6ff8c691cae945e65649855b295106ca7 | Cursor Controller route, not the existing Cursor operator; source review held, no admission inferred |
| [WS #134](https://github.com/luckgrid/workstation/pull/134) | Open draft at 44d977b06456776d60eb859cd06645b08eaae863 | Standing communications and finite autonomous loops, proposed; reuse conceptual boundaries, do not invent a second event service |
| [WS #135](https://github.com/luckgrid/workstation/pull/135) | Open draft at 8290e6e1657b48a9cbe529a52c94f709d609b816 | Separate terminology discovery, system mapping, operation tracing and pattern-to-skill extraction |

### Primary source basis

- [WS-ADR-0008](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/decisions/0008-progressive-integration-lines.md) and [GW-ADR-0020](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/groundwork/records/decisions/0020-progressive-integration-in-workbench.md): accepted Nov 27, with amendments, but build/install/admission gates remain. Sole writer of develop is the standing repository operator; target policy is squash per reviewed topic, exact provenance, fast-forward next and owner-approved main.
- [Workspace integration delivery](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/workbench/workspace-integration-delivery.md): one writer per checkout, no duplicate component plus aggregate PR by default, exact integrated qualification, host-controlled publication.
- [Guest rules](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/packages/workbench/guest/skills/workbench-guest-rules/SKILL.md), [role source](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/packages/workbench/guest/roles.toml) and [delivery plan](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-30-delivery-strategy/delivery-plan.md): source guest rules still describe Cursor realign only, while the later plan explicitly recognizes owner-authorized standing Cursor commit/merge scope. The role file still names family:luna for reviewer, while review policy requests concrete Sol high. Reconcile current installed route and explicit authority, not helper syntax or historical defaults. Do not change settings to make the discrepancy disappear.
- [Delivery closeout](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-30-delivery-strategy/closeout.md), [AG1.1 dossier](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-30-delivery-strategy/agents-review.md): narrow parity lane held after repeated CHANGES, incomplete transcript and numeric exits; no new pin. Preserve held candidate and recover evidence/design first, no automatic restart.
- [Owner actions](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-29-roadmap-driven-owner-actions.md): program, derived planning board, execution and evidence are different authorities.
- [Draft lifecycle research](https://github.com/luckgrid/workstation/blob/44d977b06456776d60eb859cd06645b08eaae863/wiki/records/2026-11-30-workbench-expansion-session/autonomous-lifecycle-loops.md), [draft communications research](https://github.com/luckgrid/workstation/blob/44d977b06456776d60eb859cd06645b08eaae863/wiki/records/2026-11-30-workbench-expansion-session/standing-agent-communication.md): event validation, acknowledgement vs acceptance, bounded transitions; no verified generic standing-agent inbox.
- [Draft coordinated system mapping](https://github.com/luckgrid/workstation/blob/8290e6e1657b48a9cbe529a52c94f709d609b816/wiki/records/2026-11-30-system-mapping-plan.md): discover, normalize, map, trace, extract patterns, design skills and pilot. This episode supplies participation/execution observations and candidate traces, not a wider adopted topology.

## Decisions and questions

Owner specifies the execution placement: existing standing Agents operator in Workbench, Herdr-managed guest worktrees, feature branches integrated into develop. No new standing orchestration agent is required. Controller remains cross-repository scheduler, not the Agents integrator. Independent reviewers remain read-only, with complete output captured by an authorized operator/owner route.

Proposed program direction: use the existing operator and local delivery mechanism to research Agents capabilities; move Workbench-specific implementation to a separately scoped Workstation request. Reuse existing role/skill/config ownership. Prioritize reliability and portable workflow method proof before a new TUI, service, namespace or permission change.

Questions for owner or live preflight: actual operator/role and installed helper admission; current develop and held topics; active queue and startup holds; whether a research-only run may start now; whether any future scratchpad data is per work unit or workspace; retention and scope; exact release migration stage. Do not assume the public cloud PR branch exists in the guest or that a sync imports arbitrary topic branches.

## Evidence-backed claims and consequences

1. Worktree lifecycle already has an operational owner. #127/#128 persist/reconcile ownership and account for restored shells; use Workbench's admitted Herdr MCP routes rather than a second launcher. Durable worktree identity and transient pane identity must remain distinct.
2. Results survive conversation loss only with durable evidence. #130 retains run folders; #132 shows that missing transcripts, numeric exits and mismatched citations still block qualification. Build context from verified locators and preserve full review before pane cleanup. Retention is not a guarantee of evidence completeness.
3. Automatic context sync is narrower than execution. #127 wake delivery is scoped to a sealed result; #134 proposes a broader informational message lifecycle. Start with read-only note locators and explicit action admission. No fabricated result envelopes or generic socket access.
4. Review and integration are separate. #132 requires available concrete model and effective effort, fresh read-only reviewer, full output and exact head, bounded remediation. The standing operator integrates only admitted reviewed work; a changed base or integration-only edits require requalification.
5. No PR per worker is needed. The accepted integration ADRs support batching publication instead of development. Until progressive release admission, use existing local helper and owner-controlled publication, not invented squash/push capability. The future next release must qualify the exact develop commit before owner-approved main.
6. Skills emerge from repeated input/output contracts, not screen geometry. #135's term and trace method aligns with [Agents capability evolution](../../architecture/skill-capability-evolution.md), existing workspace/handoff, orchestration and proposed Conduct/session. Do not rename or add modules on discovery alone.

External references checked November 30: [Herdr automation](https://herdr.dev/tui/docs/agent-automation/), [socket API](https://herdr.dev/tui/docs/socket-api/) and [0.9.0 socket documentation](https://github.com/herdrdev/herdr/blob/master/docs/versions/0.9.0/website/src/content/docs/socket-api.mdx) document native worktree/agent operations and occupant-bound waits. They establish candidate backend behavior, not installed MCP permission. [Git worktree](https://git-scm.com/docs/git-worktree) documents shared repository resources with separate working trees; a worktree is not a security sandbox. [Agent Skills upstream](https://github.com/agentskills/agentskills) documents progressive disclosure; keep modules small and references task-specific. [Git merge](https://git-scm.com/docs/git-merge) distinguishes squash from merge history; preserve source-topic identity in receipts rather than infer ancestry after squash (reference for follow-on verification). Upstream links are not pinned dependencies.

## Proposed dependency-driven program

Local labels below are planning aids, not new roadmap IDs. No work is automatically dispatched by this document. The operator should map each proposal to the current program/STATE and obtain scope before implementation.

| Package | Scope and owner | Dependencies and gate |
| --- | --- | --- |
| A0: Reconcile | Agents operator report-only: active sessions, exact refs, pin, installed skills, holds and admitted routes | Reuse existing operator; confirm one integration writer, protected develop, no stale request replay |
| A1: Delivery baseline | Workstation delivery infrastructure I1–I4; Agents AG1.1 separate held repair | Evidence recovery/design first; no bypass of current holds; reviewer, evidence and citation contracts proven independently |
| A2: Trace discovery | Agents operator coordinates read-only participation/workflow/session discovery workers; uses #135 trace schema | A0; owner-approved scope; can proceed as research without waiting for new runtime, do not duplicate wider mapping |
| A3: Portable contracts | Agents method docs, terms, scenario cards, overlap matrix for current skills and proposed Conduct/session | A2 artifacts; compare at least two contrasting traces and failure case; agree invariants and unknowns |
| A4: Workspace pilot | Workstation operator owns test layout, manual scratchpad and read-only status projection; Agents operator dogfoods | A0/A3; separate Workstation authority; report-only then disposable test workspace; no installed settings edit |
| A5: Context sync | Workstation prototype uses existing storage/receipt boundaries; Agents defines portable classification and handoff method | A4; revise/dedup/recover; no auto-dispatch; proof of conflict, privacy and stale-revision behavior |
| A6: Intent/diagnostics | Explicit submit, existing admitted work request, dashboard projections; optional read-only context workers | A5 and relevant A1 gates; reject imported instructions and duplicate or stale requests; bounded pilot |
| A7: Method extraction | Agents skill specs or narrow extensions, validated and independently reviewed | A3–A6 empirical evidence; current namespace registry and P4/P5a disposition; no new skill just to mirror backend |
| A8: Release | Operator integrates eligible reviewed feature topics into guest develop; owner-controlled publication and future progressive release | Exact candidate checks, evidence and accepted authority; separate pin, U16 install and runtime qualification |

A1 is a reliability dependency for autonomous delivery, not a reason to block all read-only research. Preserve its narrower strategy: maintained harness admission, typed reviewer launch, evidence intake, citation preflight, then DL0 specification/implementation and owner inbox. AG1.1 correction remains an independent lane and held until successor scope is authorized. DG2 restart, Site System pilot, then Agents and Workstation migration stay under their existing gates.

### Feature-worktree operation

The standing Cursor operator is the coordination point. Main clone remains clean/read-only. Record base and develop tip, source SHA, task scope, dependencies, writer, allowed effects and evidence requirements before delegation. Choose independent or coupled delivery by acceptance boundary. Possible future topic names (not created): docs/workspace-pattern-traces, docs/session-capability-contracts, feat/portable-context-method. Actual branch names and bases belong to the operator after checking existing work.

Create worktrees through admitted Herdr MCP only. Assign one writer to each; a worker can return findings without being assigned a permanent pane. Use existing roles and validated launch commands. Independent reviewers inspect frozen exact candidates read-only and emit complete findings. Never require them to write a receipt. Capture full output, model/effort and sandbox evidence separately; use the installed citation contract, exact numeric exits and digest-bound artifacts. Missing or clipped required evidence holds the topic.

The operator alone serializes integration into guest develop via the currently admitted helper and verified role. If unavailable, route to an explicitly authorized compatible writer under current policy or stop; no raw Git bypass, no guest push. For a conflict, preserve evidence, resolve in authorized checkout and requalify new integration identity. Preserve held worktrees and run history. Do not conflate review, integration, publication, installation and live admission.

## What's next

Use the [operator handoff](operator-handoff.md) for read-only intake and an owner-ready execution proposal. Coordinate A2 with the wider system-mapping discovery without preempting its normalization/mapping stages. Treat the scratchpad and dashboard as interaction surfaces, not new standing roles. Record results in dated successor records with stable IDs and evidence; update program only by reviewed proposal. No live dispatch, merges, installs, or changes to the guest resulted from this research.
