---
id: AS-ARCH-WRITING-SYSTEM
kind: architecture
title: Writing System and portable writing capabilities
summary: "Proposed boundary between portable writing methods, applied communication profiles, wiki governance and a future Writing System workspace; P8–P10 evidence gates."
status: proposed
created: 2026-12-04
updated: 2026-12-05
related: [AS-ADR-0003, AS-ARCH-SKILL-CAPABILITY-EVOLUTION, AS-PROGRAM, AS-REC-2026-12-04-WRITING-SYSTEM]
---

# Writing System and portable writing capabilities

The accepted direction is [AS-ADR-0003 D5/D6](../records/decisions/0003-portable-skill-capabilities.md). This page retains the original capability proposal, not a shipped skill or runtime. The private Writing System workspace now exists; the historical assets move there in [PR #2](https://github.com/luckgrid/writing-system/pull/2). Portable methods remain with Agents. See the [research record](../records/2026-12-04-writing-system.md) and [program](../program.md#writing-capability-development-p8p10).

## Ownership

| Layer | Responsibility |
| --- | --- |
| Agents | Portable writing, revision, review, logical expression and contextual methods; reusable tools, libraries, packages and services where justified |
| Wiki | Knowledge structure, identity, metadata, links, records, state and local governance |
| Workspace handoff | Operational artifact schema, exact candidate identity, evidence, recovery and publication constraints |
| Future Writing System | Applied contracts, profile composition, authoring resources, document operations, assurance and rendering interfaces |
| Brand and domain owners | Identity, terminology, facts, approved claims, audience and channel policies |
| Site System and Design System | Publishing integration and presentation respectively |
| Workstation | Environment, credentials, transfer, execution, installation and admission |

```mermaid
flowchart TD
    D[Domain and brand authority] --> B[Resolved writing brief]
    B --> W[Agents write]
    W --> K[Wiki structure]
    W --> H[Operational handoff]
    W --> O[Other authored outputs]
    S[Future Writing System] -. supplies profiles and assurance .-> B
    S -. composes .-> W
    O --> P[Publishing and presentation adapters]
    E[Environment policy] -. bounds .-> W
    E -. bounds .-> P
```

Arrows show responsibilities, not runtime imports. Agents may hold small reusable methods while the future system takes shape; record migration candidates rather than creating a new repository now.

## Context and taxonomy

Style, audience and output are independent axes, not a closed cross-product of skill names. Resolve purpose, identity, channel, subject authority and required assurance alongside them. Apply an authorized identity profile only in its scope, including section-level composition where appropriate.

| Axis | Examples |
| --- | --- |
| Purpose | Inform, instruct, specify, persuade, entertain |
| Style | Technical, creative, editorial, formal, conversational |
| Audience | Public reader, customer, practitioner, engineer, agent, decision maker |
| Output | Guide, article, specification, brief, prompt, handoff, product copy, policy |
| Identity | Parent brand, endorsed product, separate concept brand, independent partner |
| Channel | Site, product interface, social, internal records, contractual communication |
| Authority | Verified sources, local rules, approved claims, domain obligations |
| Assurance | Editorial review, procedural checks, requirement traceability, specialist review |

Do not assume a parent brand's voice is a subsidiary's or partner's voice. Explicit approval is required for inheritance. A neutral draft with named gaps is appropriate when voice is missing and the task allows it; do not invent a brand profile. Public-facing technical material may combine approved voice with accurate readable explanation; internal specs, briefs and prompts need task-specific precision instead. Creative writing covers narrative, marketing, product and branding; creative license never authorizes invented factual claims. Legal and safety-critical material requires separate domain authority and review.

## Technical expression

Proposed assurance levels: clear explanatory prose; executable procedures; verifiable requirements; separately governed regulated or safety-critical communication. Select per section, not per document by default. In procedures, specify prerequisites, actions, warnings before hazards, expected outcomes and recovery. In specifications, identify actors, state, inputs, outputs, constraints, failure, effects and acceptance tests. Distinguish required behavior from suggestions and observed results.

Pseudocode can bridge domain intent and implementation without pretending to be executable:

```text
REQUIRE authorized request and known target revision
IF required evidence is missing:
    RETURN blocked with missing evidence
IF reviewed revision differs from target:
    RETURN review required
RETURN eligible for the separate approval gate
```

Trace logic to requirements and tests. No compiler, semantic lowering, runtime or formal verification claim follows from pseudocode. Actual executable code remains subject to the implementation's language, tests and policy.

## Candidate skill design

Start with one `write` router. Proposed modes: `brief` (resolve context), `draft` (compose), `revise` (preserve meaning while editing), `technical` (explain, instruct, specify and express logic), `creative` (develop expression) and `review` (assess fidelity and suitability). Split independently invocable leaves only when observed use justifies it. See the [handoff asset](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/operator-handoff.md) for draft method details.

Prove composition with wiki writing and workspace handoffs before introducing required cross-folder loads. Those consumers retain all their existing contracts. P11 shared resource packaging has its own gate; these P9 examples do not change it.

## Layered processing and model allocation (proposed)

The December 5 owner follow-up expands the design beyond skills: use deterministic tools for exact processing, semantic retrieval for relevance, bounded decision models for typed judgments, reasoning models for synthesis and generative models for expression. A versioned evidence/brief representation can bridge these layers without replacing the underlying sources. Prefer Rust for new reusable processing code where appropriate; strong types enforce structural invariants, not factual truth or editorial quality.

See the [research addendum](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/layered-processing-and-model-allocation.md) for candidate layers, Jev-style decisions, routing alternatives, proposed IR and benchmark design. Model routing and Frugal integration are experimental; no required dependencies, new runtime, service or model provider are selected. Keep permission and assurance independent of probabilistic judgments. The objective is cost per accepted artifact subject to fidelity and quality floors, not minimum token count. The original Deep Research article is pending separate intake; see the [asset index](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/README.md).

## Evidence and adoption gates

- Accepted: D5/D6 direction. Proposed: exact modes, taxonomy, ownership details and future workspace.
- Hard gate for historical normative claims, Luckgrid-specific wiki profiles, template or topology migration, and private profile disclosure. Missing authority blocks the affected claim, not unrelated work.
- Recommended bounded path: original generic P9 drafting with synthetic examples and explicit gaps; no historical conformity claim. P1 duplication audit, two consumer proofs, owner review and source qualification remain required.
- Environment policy and local authoritative rules constrain generic methods. No profile overrides facts, permissions or higher-authority rules.
- Keep private evidence and credentials outside public assets. Source merge, pin, install, transfer and runtime admission are distinct.
