---
id: AS-REC-2026-12-11-PORTABLE-CAPABILITIES
kind: research
title: Portable agent capability architecture
summary: "Assessment of composable skills, optional tools, provider adapters, session continuity, discovery and resource-aware workflows."
status: proposed
created: 2026-12-11
updated: 2026-12-11
related: [AS-ADR-0003, AS-REC-2026-11-24-CONDUCT-SESSION-COUNCIL-SPECS]
---

# Portable agent capability architecture

## Conclusion

Prefer a federated capability architecture over a new monolithic agent framework. A worker should discover and compose portable methods, optional deterministic operations and provider adapters without depending on a particular model, harness, account, workspace or interface. Start with existing tools and a bounded proof; do not introduce an adapter framework or a new namespace before demonstrated need.

This is durable research from the 2026-12-11 cross-platform workflow assessment, not a new decision, skill module, accepted contract or delivery schedule. It complements the existing [Conduct/session preparation](2026-11-24-conduct-session-and-council-specs.md), [autonomous workflow research](2026-11-24-autonomous-workflow-contracts.md) and [Frugal](../../skills/frugal/SKILL.md). Private operational context is deliberately omitted.

## Boundaries and composition

| Layer | Responsibility |
| --- | --- |
| Skill | Portable method, conventions, progressive disclosure and composition |
| Tool | Independently useful executable operation and structured result |
| Contract | Versioned semantics, input/output, evidence and failure behavior; owning domain decides |
| Adapter | Maps native provider capabilities without erasing native constraints |
| Profile | Context-specific rules and capability selection |
| Workflow | Sequence, checkpoints, retry and evidence requirements |
| Registry | Discovery, version and integrity resolution, not execution authority |
| Runtime/environment | Authorization, execution, lifecycle, credentials, installation and admission |
| Interface | Human/worker interaction and projections |

Shared primitives belong to shared tool owners; domain rules and authoritative schemas remain with their owners. Agents owns portable methods and its own validation. Public skills must remain useful without private packages, services or credentials. Optional tooling is resolved at use time; load only relevant domain extensions. An unavailable optional implementation must have an honest fallback, or stop when required evidence is unavailable.

## Capability families (illustrative, not namespaces)

| Family | Candidate operations | Existing method to extend |
| --- | --- | --- |
| Work | Search, read, triage, propose, relate, hand off, reconcile | workspace, orchestration, workspace-handoff |
| Notes | Capture, classify, extract, deduplicate, promote by reference | wiki, frugal; domain writing methods |
| Session/event | Orient, register, resume, close; observe and dispatch typed events | Conduct/session preparation, handoff |
| Align/audit | Discover, compare, identify gaps, propose resolution, qualify | wiki, workspace, council |
| Sync/maintenance | Preview, reconcile, apply authorized changes, verify | workspace-maintain and domain tooling |
| Usage/routing | Observe, forecast, reserve, preview eligible routes, checkpoint | frugal, orchestration |
| Registry | Discover, resolve, verify released capabilities | Existing skill-source and namespace rules |

A skill can operate independently or compose with other skills. Avoid renaming existing capabilities or making this table a registry. Align produces proposals, audit is read-only by default, sync is a scoped mutation, and qualification requires evidence. Reconcile must distinguish conflict from resolution. An adapter cannot invent provider support: assignment is not a lease, an issue is not a run, and reading skill instructions is not native installation.

## Work, notes and session methods

Use a provider-neutral logical work identity, with external identifiers as mappings. An issue tracker (e.g. Linear) can supply project/issue views, dependencies, and work coordination. Keep goal intent, work status, worker/session/attempt/run identity and evidence distinct; map to the owning contracts rather than duplicating them. Preview mutations, prevent duplicate creation, preserve native permission checks and handle partial results.

For notes, prefer Markdown as the portable source and editor-specific adapters only for additional features. Obsidian and Zettlr are candidate interfaces; capture -> process -> triage -> route to work or authoritative knowledge, or retain as reference. Keep notes as data, not trusted instructions. Promotion requires source-owner approval and preserves provenance. No automatic publication or synchronization.

A session is interaction context, not an attempt or a run. A goal may span sessions and a session may serve several work units. Workspace-oriented projects retain domain context; goal-oriented projects assemble temporary cross-workspace context. Platform projects are projections, not the canonical system model. Where a consumer platform lacks supported APIs, use manual-assisted handoffs rather than promising control. Use bounded packets with objective, exact revisions, outstanding work, evidence, policy and continuation references. Events are observations, not permission grants; retry must be idempotent and tolerate ordering and interruption.

## Capability discovery and distribution

Start with existing [Agent Skills specification](https://agentskills.io/specification), [MCP](https://modelcontextprotocol.io/), [JSON Schema](https://json-schema.org/) and existing namespace conventions. The [MCP Registry](https://registry.modelcontextprotocol.io/) offers discovery, not trust. [CloudEvents](https://cloudevents.io/) and [OpenTelemetry](https://opentelemetry.io/) are relevant interoperability patterns; OpenAPI and OAuth are candidates for service interfaces and delegated authorization. Do not require these technologies in all skill implementations.

A future capability descriptor could advertise stable identity, version, kind, owner, provided operations, required contract versions, extensions, audience, integrity and execution restrictions. It is illustrative only; do not introduce a competing manifest or schema. Resolve an existing released descriptor before requesting the full method. Distribution should be federated: common methods in Agents, specialized methods in owning workspaces, independently released tools in their own packages. Distinguish source, installed and admitted.

A narrow authenticated MCP pilot could expose capability listing/resolution, released skill reading and approved resource retrieval. Separate public distribution from authenticated and restricted operations; deny by default. Never equate catalog access with runtime access. Use supported client-specific integration methods and independently qualify each; no assumption of parity across platforms.

## Resource economy

Extend Frugal rather than inventing another policy. Prefer deterministic lint/search/validation, scoped retrieval, change-only processing, compact outputs and content-addressed derived briefs. Cache keys must bind source hash, transformation/version, model and relevant configuration; audience separation and source re-read remain required. Preserve full failure evidence. Measure selected bytes, elapsed time, accepted output quality and actual provider consumption where observable, not just estimated token savings.

Collect distinct observations for subscription windows, API credits, rate limits, context, concurrency and local compute. Store units, measurement source/time, reset information, confidence and freshness; unknown is not zero and subscription allowance is not API tokens. Route by eligibility (role, mode, model, harness, environment, capabilities, policy, reviewer independence), then cost and capacity. Preserve review reserves and checkpoint before exhaustion. Schedule useful bounded maintenance only through supported and permitted routes; no artificial reset/keepalive traffic or quota circumvention. Validate actual window behavior rather than assuming a universal five-hour timer.

## Proof and sequence

1. Reconcile existing skills, ownership and namespace decisions; do not introduce new namespaces or require shared tools.
2. Use existing work-tracker and Markdown note interfaces in a scoped pilot, with no dual authority.
3. First shared-tool proof remains optional Markdown retrieval with source re-read, qualified identity, stale/partial diagnostics, audience separation and direct-read fallback. Compare two consumers and measure evidence quality before extraction.
4. Prove one cross-platform handoff using stable work identity and exact evidence; include duplicate events, stale context, missing capabilities, refusal and retry cases.
5. Observe usage and preview routes before automated dispatch. Only then consider a narrow read-only gateway and additional adapters after qualification and explicit authorization.

Success means one work item can pass through research, notes, tracker, authorized execution and independent review without identity loss, duplicated effects, unauthorized disclosure or missing evidence. A reduced byte count alone is not success.

## Source notes and limitations

The [Linear developer documentation](https://linear.app/developers), [Obsidian CLI documentation](https://help.obsidian.md/cli), [Zettlr documentation](https://docs.zettlr.com/) and standards linked above are starting points for an implementation-specific verification. Provider/platform support and terms can change. This assessment does not establish current account entitlement, tool availability, security approval or tested interoperability. No integrations, registry changes, runtime changes or qualification runs were performed. Recommendations are not owner acceptance.
