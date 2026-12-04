---
id: AS-REC-2026-12-01-STANDING-AGENT-COMMUNICATION-PILOT
kind: session
title: Standing-agent informational communication and portable workflow lessons
summary: "Companion to Workstation's Dec 1 observational pilot: role boundaries, portable semantics, relationship to Conduct, workspace intelligence, scheduling and lifecycle research."
status: active
created: 2026-12-01
updated: 2026-12-01
related: [AS-REC-2026-11-30-RESOURCE-AWARE-COORDINATION, AS-REC-2026-11-30-WORKSPACE-INTELLIGENCE, AS-REC-2026-11-24-SKILL-SYSTEM-PLANNING, AS-REC-2026-11-24-CONDUCT-SESSION-COUNCIL-SPECS, AS-REC-2026-11-24-AUTONOMOUS-WORKFLOW-CONTRACTS, AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-ADR-0003, AS-ARCH-CONDUCT-SESSION-MIGRATION]
---

# Standing-agent informational communication and portable workflow lessons

## Scope

A dated successor to the November 30 agent-workspace interaction research, based on the Workstation ChatGPT conversation **Steer Autonomous Agent Exchange**, the owner's pasted guest logs, related chat summaries and repository sources. The primary operational chronology, reported evidence and prompt decisions live in the [Workstation companion record](https://github.com/luckgrid/workstation/blob/38ff279643ca584470c158e9842a62ce9169e930/wiki/records/2026-12-01-standing-agent-communication-pilot.md) (private repository; collaborator access required). This page does not change skills, registry, ADRs, STATE, roadmap, installed runtime, role configuration, permissions or queue. Historical prompts are evidence, not grants.

## 1. What the owner is trying to achieve

The owner wants Agents to provide portable universal primitives and standardized skills/tools that independent workspaces can adopt without tightly coupling to one environment. Workspace operators need architecture analysis, mapping, technical understanding, and contextual intelligence regardless of whether a workspace has its own agent files. The Controller should prioritize work, preserve completed progress, and not keep every agent active merely because it exists.

Earlier research described an operator/scratchpad/optional tools dashboard, automatic context synchronization distinct from action admission, resource-aware scheduling, and independent worktree builders. The standing-agent exchange is a concrete dogfood example: the model needs knowledge and a finite transition, not unlimited autonomy or an additional always-running model.

## 2. Observational evidence from the Workbench pilot

This section is as reported by the owner from pasted guest logs and in the Workstation companion record; this documentation session did not inspect the guest. Reported guest roles: Workspaces Controller (Codex Sol 6.2 high) and Home Explorer (Cursor Auto). The owner retained policy and consequential action decisions.

On December 1, AL0 was accepted by Controller after explicit owner relay, although both agents could already discover durable records. The owner then gave both standing agents a shared one-exchange observational authorization through existing admitted routes. Explorer published a research.offer at 01:34:59 UTC with a separate digest-bound research body. Controller independently discovered and validated it during its active turn (validation reported at 01:35:52), and published a correlated research.ack. On a generic owner resume at 02:09:55, Explorer independently discovered that acknowledgement, checked parent ID/digest and observed received=true, noted, reply_expected=false. It wrote a reconciliation-only record, not a new acknowledgement or exchange, and returned idle.

The observed exchange ID is 20261201-explorer-controller-comms-pilot-offer. The evidence and full reported SHA-256 values are in the Workstation record. Final Controller verification of Explorer's reconciliation is not yet supplied. No automatic cross-role wake or session activation was demonstrated, and no production AL1/AL2 implementation was qualified. Initial owner directives and a generic resume remained necessary; per-message locator/digest transport was removed for the new exchange. There is no claim of unattended operation.

This is an example of a portable interaction pattern rather than an example of a shipped Agents skill. The pilot's TOML names and field shapes are experimental, not a standardized protocol.

## 3. Portable distinctions worth preserving

| Concept | Portable meaning | Runtime obligation |
| --- | --- | --- |
| Standing role | Durable role and responsibility across turns | Resolve actual identity/session safely |
| Message | Typed informational content and references | Restrict origin, audience, scope and record route |
| Offer | Unsolicited but in-scope research | Discover and disposition, not automatically execute |
| Request | Bounded assistance under applicable authority | Verify policy before acting; decline/hold as needed |
| Acknowledgement | Correlated receipt or disposition | Persist exact parent binding and outcome |
| Reconciliation observation | Evidence that terminal state was seen | Does not require acknowledgement-of-acknowledgement |
| Brief | Context and intended output | Becomes executable only through separately admitted route |
| Signal | Minimal notification of eligible information | Does not confer execution or resume authority |
| Resume | A bounded turn activation | Must target correct session and respect resource policy; not task admission, and authorizes no new work |
| Closure | Terminal exchange state and evidence | Idempotent; no recursive wake or new message by default |

The role that authored a note is not automatically the authority named in its text. A checksum provides integrity binding, not sender authentication. A read-only role should produce findings through admitted output; a runtime or authorized operator may persist receipts. A message's audience, purpose and expiry do not substitute for actual policy. A terminal result or acknowledgement must not automatically authorize a fresh task.

## 4. Candidate portable interaction contract (research only)

A reusable method could ask a role to perform a finite pass: discover in scope; verify sender/recipient, authority, type, purpose, integrity, expiry and correlation; identify duplicate/terminal/conflict; reason within bounded scope; record outcome through admitted routes; checkpoint. If the only missing dependency is another idle agent's activation, record it rather than escalating privileges, polling forever or fabricating a delivery receipt.

~~~mermaid
stateDiagram-v2
    [*] --> Observed
    Observed --> Held: Missing authority or dependency
    Observed --> Rejected: Invalid input
    Observed --> Validated: Scope and evidence pass
    Validated --> Handled: Admitted information-only transition
    Handled --> DispositionRecorded
    DispositionRecorded --> Closed: Terminal observation
    Held --> Observed: Eligible reconsideration
    Closed --> [*]
    Rejected --> [*]
~~~

This conceptual state view does not require a new CLI, skill module, schema or persistent service. The actual AL1–AL4 program must establish exact transitions and the trusted implementation. The Workstation proposal's direction is read-only projection, typed validation, durable recovery, optional notification when justified by measurements. Later loops compose those transitions.

Possible testable semantic invariants: a role can only operate in admitted scope; no unauthorized message may create execution; repeated discovery of the same terminal exchange produces no new effect; conflicting identity/digest is held rather than overwritten; an acknowledgement binds its parent; idle does not mean running; no resource use without an eligible activity; an unavailable reviewer cannot silently be replaced with weaker qualification. These are candidates for portable guidance and runtime tests, not new registry entries.

## 5. Relationship to existing Agents architecture

The November 24 skill-system planning accepted D1–D8/D10 and revised D9 to archetypal session capability. Conduct and session-interface work separates portable concepts from concrete adapters; Council is collective deliberation, grill an independent questioning primitive. The [Conduct/session and Council specs record](2026-11-24-conduct-session-and-council-specs.md) explicitly did not perform registry cutover or backend installation. Communication research should respect those decisions and not silently introduce a competing namespace.

- **Workspace/handoff:** continue to distinguish contextual handoffs from task admission; portable guidance may use record references, but concrete filesystem roots are Workstation-specific.
- **Conduct/session interface:** expose stable role identity, session availability and adapter capability as separate facts. Herdr, Kitty, Codex, Cursor or other backends should not define portable message semantics. A missing backend capability is a reportable boundary, not permission to bypass.
- **Council/review:** independent reasoning and evidence provenance; Controller is not an independent reviewer of its own package. Preserve requested/effective model, reasoning, sandbox and exact revision evidence where relevant. The reviewer reports through admitted output and operator captures receipts. Avoid conflating a research acknowledgement with a qualification verdict.
- **Wiki/writing:** preserve research source, interpretation, decisions and successor records; draft facts are not authoritative policy. Knowledge sync is not execution.
- **Architecture/mapping/workspace intelligence:** explore dependencies, system terms, source authority and reusable skill candidates as separate research; don't adopt a system topology merely because a diagram exists.
- **Resource-aware coordination:** scheduling belongs to the existing Controller, not Explorer or a second scheduling role; use finite passes, conservative capacity, held/eligible distinction, and a reserved recovery/review slot.

The companion Workstation record captures a reported Home identity issue involving cwd versus foreground_cwd, plus separate Herdr sidebar nesting research. Both can benefit from stable session identity and relationship projections. UI hierarchy is not role authority and should not be a required dependency of portable skills.

## 6. Source and runtime ownership

| Layer | Proposed owner | Boundary |
| --- | --- | --- |
| Role, handoff and communication semantics | Agents | Portable concepts and guidance; no arbitrary execution grant |
| Concrete inspector, policy enforcement, record roots and lifecycle | Workstation/Workbench | Installed behavior verified separately from source |
| Session adapter | Workstation with Conduct/session abstractions | Backend-specific resolution and safe activation |
| Scheduling and capacity | Existing Controller | No general wake or dispatch from informational messages |
| Reusable deterministic infrastructure | Groundwork if shared need is proven | No speculative dependency |
| Durable knowledge and cross-project mapping | Wiki Nest/uWiki, Workstreams, Workflow Factory as applicable | Proposed coordination, not simultaneous work orders |

The owner approved a temporary 2/3/1 ceiling for the Workbench session: two active repository requests, three delivery agents and one review/recovery reserve. This is a local observed policy, not a universal Agents default or an automatic admission implementation. [Resource-aware coordination at exact historical #35 tip](https://github.com/luckgrid/agents/blob/c98d827ad81833c2af3b3c05e6adc04127935cc7/wiki/records/2026-11-30-agent-workspace-interaction/resource-aware-coordination.md) already distinguishes role presence, active demand, authority, native FIFO, quotas and planning. Reuse this work rather than inventing a second scheduler.

## 7. Related chat and source lineage

| Related conversation | Relevance | Record/source |
| --- | --- | --- |
| Document Agent Workflows, Nov 30–Dec 1 | Composable workspace interaction, operator/scratchpad/dashboard, architecture and mapping skills, queue policy | [Agents #35](https://github.com/luckgrid/agents/pull/35), [workspace intelligence at c98d827](https://github.com/luckgrid/agents/blob/c98d827ad81833c2af3b3c05e6adc04127935cc7/wiki/records/2026-11-30-agent-workspace-interaction/workspace-intelligence.md) |
| Plan parallel Agents work / skill-system planning, Nov 23–24 | Dependency-driven parallelism, capability boundaries, portable namespaces, Conduct/session | [Planning](2026-11-24-skill-system-planning.md), [Conduct/session and Council](2026-11-24-conduct-session-and-council-specs.md) |
| Advance Agents Review and Review Agents PRs, Nov 23–24 | Integrated #24, independent exact-head review, retained records, no file-exchange admission | [Workspace-owned integration delivery](2026-11-24-workspace-owned-integration-delivery.md), [#24](https://github.com/luckgrid/agents/pull/24) |
| Workflow Architecture Review, Nov 24 | PR-independent delivery, progressive integration, owner gates, durable continuity | [Autonomous workflow contracts](2026-11-24-autonomous-workflow-contracts.md) |
| Start Workbench Agents / Realign Controller, Nov 30–Dec 1 | AL0 origin, focused workload, #134/#35/#135 scope, temporary resource budget | [Workstation #134](https://github.com/luckgrid/workstation/pull/134) |
| Design Workbench Security Layer, Nov 30 | Neutral term map, coordinated research sessions, reusable operational skills; Ultrarepo example only | [Workstation #135](https://github.com/luckgrid/workstation/pull/135) |
| Plan Nested Sidebars, Dec 1 | Recursive agent/workspace relationships, mock preservation and feasibility first | [Workstation #136](https://github.com/luckgrid/workstation/pull/136) |
| Steer Autonomous Agent Exchange, Dec 1 | First bidirectional pull-based informational pilot; activation gap | [Workstation companion record](https://github.com/luckgrid/workstation/blob/38ff279643ca584470c158e9842a62ce9169e930/wiki/records/2026-12-01-standing-agent-communication-pilot.md) |

Related chats were recovered as contextual summaries, not complete transcripts. #35, Workstation #134–#136 were confirmed open drafts through GitHub at documentation time. The exact historical #35 resource-aware source and the Conduct/session record were read. Not all linked docs were reread in full. Guest records and live roles were not inspected by this documentation session.

## 8. What should happen next

Retain #35 documentation qualification condition (exact named guest ref at c98d827ad81833c2af3b3c05e6adc04127935cc7, object reportedly present but named sync unverified). Do not append this successor to that candidate or assume an Agents skill implementation is authorized. Workstation #134 remains standards-first priority; #135 separate research; #136 feasibility only. Final Controller pilot closeout and actual inspector/program review are outstanding in the supplied evidence.

A later coordinated package can compare existing workspace/handoff, Conduct/session, review and wiki/writing primitives against the observed pilot, propose minimal portable additions only where gaps remain, and run independent qualification against exact versions and representative backends. Record rejected alternatives and concrete implementation boundaries. Keep generic informational catch-up useful even without a backend or automatic notification. Preserve the shared one-exchange budget and do not reopen it merely for research completeness.

This page is a record and candidate method, not a specification adoption, runtime change, dispatch request, review verdict or authorization.

## 9. December 1 successor observation

The [Workstation companion successor, section 11](https://github.com/luckgrid/workstation/blob/38ff279643ca584470c158e9842a62ce9169e930/wiki/records/2026-12-01-standing-agent-communication-pilot.md#11-december-1-successor-observation) records later owner-reported Controller output that the observational pilot was closed and the closeout reused. This supersedes the pending-at-cutoff operational disposition in sections 2 and 8; it does not erase the original evidence cutoff. Treat the exchange as terminal and do not repeat it for research completeness. Neither automatic wake/activation nor AL1–AL6 acceptance is established.

The terminal Controller transcript, exact reconciliation locator and digest, any changed AL0 closeout digest, AL0 proposal locator and AL1 Inspect preparation identity were not supplied in the review packet. The cloud review has not inspected the guest or independently verified these runtime claims. Preserve the distinction between reported closure and verified evidence; retain the #35 named-ref and documentation qualification gates for guest work. This source correction neither authorizes a new request nor changes any runtime or installation state.
