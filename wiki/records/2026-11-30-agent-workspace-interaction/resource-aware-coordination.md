---
id: AS-REC-2026-11-30-RESOURCE-AWARE-COORDINATION
kind: research
title: Resource-aware workspace and workflow coordination
summary: "Portable admission and prioritization methods aligned with Workbench's standing operators, durable per-repository FIFO and defer/resume semantics."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-REC-2026-11-30-WORKSPACE-INTELLIGENCE, AS-REC-2026-11-30-WORKBENCH-PROGRAM-ALIGNMENT, AS-REC-2026-11-24-AUTONOMOUS-WORKFLOW-CONTRACTS]
---

# Resource-aware workspace and workflow coordination

## Intent

The owner does not want every admitted workspace and operator working simultaneously. The Workspaces Controller should prioritize repositories and workflows, account for in-flight operations and limited resources, and defer or reorder pending work for dependency, urgency, quota and other reasons without wasting completed effort. Standing operator presence is not a reason to keep it continuously generating. Use the existing Controller as cross-repository scheduling authority and existing workspace operators as execution coordinators, not a second scheduling agent.

This proposes portable methods in Agents and concrete policy/projection work in Workstation. It grants no dispatch or interruption authority and does not change the current queue.

## Existing foundation and evidence

- [Workstation #103](https://github.com/luckgrid/workstation/pull/103) is merged at 8a3b9fcef7d87cfc5cbd90d4f133be4361d801fe. Its PR records durable defer/resume of unclaimed queued requests, preserved identity, run, enqueue order and receipts, atomic moves and refusal of ambiguous state. It was motivated by an older queued request blocking FW8. It does not provide a global resource admission scheduler.
- [Controller skill at Workstation #132 baseline](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/packages/workbench/guest/skills/workbench-control/SKILL.md) describes requests, status, dispatch, defer, resume, wait, usage and handle. Each repo reuses one standing operator; eligible pending requests retain FIFO order; defer cannot move claimed/running/completed requests. Resume restores original order. A completed request is never replayed. Usage reports optional owner-provided quota, with unknown or expired distinct from exhaustion. Check installed capability before use.
- [Owner action inbox](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-29-roadmap-driven-owner-actions.md) distinguishes program, derived planning, execution and evidence. Reuse its task identity and finite authorization.
- [Delivery infrastructure plan](https://github.com/luckgrid/workstation/blob/de6b054eb1dd4a6e95e826744f820f8f4fab6f10/wiki/records/2026-11-30-delivery-strategy/delivery-plan.md) keeps authorization, installed capability and availability separate. Review, exact-head evidence, and bounded remediation are required; do not bypass held candidates to improve utilization.
- [Workstation #134](https://github.com/luckgrid/workstation/pull/134) proposes finite lifecycle loops. A scheduling decision can be a bounded observe/reconcile/plan/admit transition; no always-running model is required.

Workstation is private; these source links may require access. GitHub source and PR metadata were read, not live runtime queues. The owner reports multiple active standing sessions, but their current task state, load, actual quotas and guest resource measurements were not verified.

## Distinguish presence, demand and execution

An admitted workspace may have no operator, an idle operator, an active run, a blocked run, or an uncertain session. A pending task may be planned, dependency-blocked, waiting for owner, ready, queued, deferred, claimed, running, held, or complete. Do not collapse these axes. An idle agent still may hold memory and context, but is not necessarily consuming inference quota. A blocked agent may still have child processes or live resource reservations.

The Controller selects eligible work, not which agent should be busy merely to appear productive. The operator manages its own bounded worker fan-out and reports estimated and actual demand. A single work request can involve more than one active inference session and expensive test processes. Counting workspaces or standing panes alone underestimates consumption.

## Admission model

Before ordering ready tasks, establish hard eligibility:

- Scope and explicit authority valid; source/target identity reconciled; dependencies accepted at required revisions; no unresolved hold or duplicate/completed request.
- Compatible installed operator and worker/reviewer routes available; fresh quota observation or an explicitly admitted unknown-availability policy. No silent weaker reviewer fallback.
- One standing operator per repository, one active repository request under the existing route, one writer per worktree and serialized shared-target writes.
- Capacity for the whole bounded package, including required verification, reviewer slots and a remediation allowance. Do not start builds that predictably cannot obtain their mandatory review.
- Required guest compute/storage and host responsiveness within owner-defined limits, if measured; treat missing measurements as unknown and choose conservative admission/report-only rather than fabricate capacity.

Resource dimensions are independent: number of active repository requests, active inference workers, per-provider/model quota and cost, CPU, memory, I/O, disk, external services and owner-attention gates. Estimates are ranges and observations, not hard guarantees. The trusted execution path must atomically reserve capacity before dispatch and reconcile it after refusal/interruption if automatic admission is later built. A planning board alone cannot enforce a cap; operator fan-out must honor its assigned budget as well.

## Priority policy (proposed)

Use explicit tiers before inventing a numerical score. Within an eligible tier prefer work that unblocks accepted dependencies, meets a real owner deadline, preserves valuable in-flight progress or can be completed and verified with available capacity. Keep a stable enqueue-order tie-breaker and a reason for any override. Age waiting eligible work or reserve an occasional maintenance/research opportunity to prevent starvation; never age an unauthorized or dependency-blocked task into eligibility.

| Tier | Example |
| --- | --- |
| Urgent | Authorized incident/recovery or critical owner deadline |
| Foundation | Approved prerequisite that unblocks multiple active deliveries |
| Product | Current owner-prioritized product milestone |
| Maintenance | Bounded reliability, debt, validation, documentation |
| Discovery | Research, exploratory mapping or speculative future capability |

The tier labels and precedence are proposals. Foundation is not inherently more important than a product deadline; owner policy chooses priorities. Record reason, authority, dependency impact, estimated resources and reconsideration trigger. Use a stable bounded ready-set rather than re-ranking on every small event. Avoid maximizing throughput at the expense of correctness, quiet development time or review capacity.

## Queue operations and switching

Keep global planning separate from native per-repository execution FIFO. The Controller should retain most unready work as planning proposals rather than eagerly dispatch everything. Select an eligible ready request only after verifying resource and authority conditions. For an already queued unclaimed older item that genuinely must wait, use existing defer and later resume by the same ID; record reason and reconsideration event in Controller-owned records. Resume preserves original enqueue order, so re-evaluate before resuming if the queue still has a conflicting priority. Never rewrite a dispatched brief, move queue files manually, fabricate runs or delete histories. Use a successor request for changed scope after appropriate disposition.

Defer reasons may include dependency pending, owner gate, quota shortage, resource budget, priority override, unavailable reviewer, stale evidence or workspace not ready. Reasons are scheduling metadata, not new runtime states or permissions. If a request is running, existing defer does not apply. Let it reach a safe boundary unless an existing authorized interruption route exists. Checkpointing, graceful pause/resume and cancellation are separate prospective capabilities requiring proof; never kill a pane or terminate an active writer just to reclaim capacity.

Release a logical slot only after verified completion or safe disposition, and resource reservations only when relevant processes/effects have been reconciled. Wake receipt is not result handling or acceptance. A Controller restart reconstructs inventory and reservations from durable evidence, holds ambiguous work and never automatically replays old requests.

## Initial operating policy to consider

Start with a human-readable, report-only admission plan using current Controller inventory and quota snapshots. For a conservative pilot, propose a maximum of two simultaneously active repository requests and three total actively generating agents across those requests, excluding idle standing sessions but including active reviewers and builders. Reserve one of the three slots for qualification or recovery when a package requires it. Measure Controller/Explorer inference separately and include it in a later explicit global budget; the suggested three-slot count is a delivery-worker pilot, not a claim of total guest concurrency. If an already active set exceeds the proposed cap, wait for safe completion; do not interrupt it. The actual numbers are deliberately not decided and require owner approval and measurement.

The existing per-run budget (60 minutes, three agents, two review rounds, one retry, subject to narrower briefs) is not a global budget. It must remain an independent constraint. Count active model sessions and compute-heavy checks separately; avoid starting redundant workers for small tasks. Ask whether a deterministic script, existing profile or direct operator action suffices before launching another model. Keep spare capacity for urgent tasks, independent review and owner product work.

## Example (synthetic, not live scheduling)

| Workspace | Situation | Proposed disposition |
| --- | --- | --- |
| Product A | Authorized implementation in progress | Keep running; reserve its reviewer capacity |
| Workstation | Approved reliability dependency, ready | Select if remaining capacity covers full package |
| Agents | Read-only architecture research ready | Queue in planning or admit only if spare bounded capacity |
| Product B | Awaiting external dependency | Hold; no inference or dispatch |
| Knowledge workspace | Idle operator, optional survey | Leave idle; defer until eligible and capacity exists |

If Product A's reviewer becomes unavailable, do not launch another builder merely because a pane is free. Mark the qualification constraint, preserve the candidate and review budget, and reconsider independent ready work. If the owner raises Agents research priority, defer an unclaimed eligible lower-priority request when necessary; do not preempt a running task. Report which work is displaced and why.

## Reference systems and transferable lessons

| Source | Transferable lesson | Limit |
| --- | --- | --- |
| [Kueue concepts](https://kueue.sigs.k8s.io/docs/concepts/) and [ClusterQueue](https://kueue.sigs.k8s.io/docs/concepts/cluster_queue/) | Distinguish waiting demand, quota reservation and admission; shared capacity budgets | Kubernetes-specific machinery is not a proposed dependency |
| [Kueue admission fair sharing](https://kueue.sigs.k8s.io/docs/concepts/admission_fair_sharing/) | Historical usage can inform allocation and reduce monopolization | Do not import cluster-specific fairness formulas or preemption |
| [Temporal task routing](https://docs.temporal.io/evaluate/understanding-temporal) and [worker performance](https://docs.temporal.io/develop/worker-performance) | Separate task routing, worker availability and concurrency; durable lifecycle recovery | Do not introduce Temporal or duplicate Workbench queues |
| [Linux PSI](https://docs.kernel.org/next/accounting/psi.html) and [cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html) | Observe CPU/memory/I/O pressure and resource accounting separately from model quota | Read-only observations first; no kernel/controller changes or new isolation authority |

These upstream documents were surveyed on November 30. Exact installed support, licensing for any reuse, benchmarks and implementation contracts were not verified. Use them as design precedents, not imported dependencies.

## Controller projection

For each workspace display identity, profile freshness, priority reason, active request and workers, verified progress, dependency/hold reason, estimated demand, observed capacity, reserved reviewer slot, next eligible action and reconsideration trigger. Separate ready planning backlog, native queued, deferred, running, blocked/uncertain and terminal history. Report global capacity usage and unknowns with timestamps. The board is a projection, not executable shell or authoritative source. The optional tools dashboard can render the same validated data.

## Program and tests

R0: inventory live requests and sessions read-only, correlate identities, reconcile unknowns and propose owner-approved limits. R1: report-only readiness and priority projection, manual use of existing defer/resume when explicitly authorized. R2: simulate global admission and per-run worker budgets, resource reservation/release, stable ordering, fairness and restart reconciliation; no live dispatch. R3: propose typed Workstation policy and atomic admission using existing queue authority, only after evidence contracts and owner approval. R4: qualify one finite pilot with synthetic requests and an owner-approved capacity envelope; expand only after review.

Prove cap compliance under simultaneous dispatch attempts, duplicate events, stale inventory, unknown/expired quota, blocked dependency, reviewer exhaustion, priority change, defer/resume order, completion race, restart, declined admission and ambiguous effect. Preserve every request identity and prior result; no replay of completed or held work. Verify that an idle standing agent is not counted as active inference yet active child processes are not ignored. Track time-to-ready, queue wait, completion/hold rates, duplicate launches, cost/model usage where available, resource pressure, manual interventions and starvation. Compare with existing operation; do not invent numerical savings.

Agents owns reusable prioritization, capacity planning, bounded delegation and handoff methods (existing orchestration/proposed Conduct first). Workstation owns actual Controller scheduling, trusted admission, queue transitions, runtime configuration and resource measurement. Project operators own task demand and local worker allocation; owners set priorities and limits. No new skill namespace, queue daemon, permission change, autonomous dispatch or stop action was made in this session.
