---
id: AS-REC-2026-11-30-WORKSPACE-INTELLIGENCE
kind: research
title: Portable workspace intelligence and architectural discovery
summary: "Owner-directed research into reusable workspace comprehension, architectural analysis, mapping, evidence-backed context and project interoperability."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-REC-2026-11-30-WORKBENCH-PROGRAM-ALIGNMENT, AS-ARCH-SKILL-CAPABILITY-EVOLUTION, AS-ADR-0003]
---

# Portable workspace intelligence and architectural discovery

## Intent

The owner reports a running Workbench session in which the Controller has initiated operators for several workspaces. Operators need reusable methods to understand unfamiliar repositories and systems: architecture, technical structure, dependencies, documentation, conventions and workflows. Some repositories may contain project agent instructions or skills; others may not. Agents should supply public, universal primitives and standardized methods/tools that interoperate with both, without forcing every project to adopt the same layout, documentation or harness.

The owner also wants to reduce simultaneous operations and manage competing work through resource-aware priority and queueing. See the companion [coordination research](resource-aware-coordination.md). This page is a research proposal, not a new namespace, skill installation, repository mutation or request to start additional agents.

## Source observations

- [Current workspace skill](https://github.com/luckgrid/agents/blob/7879714e1de6df42d46f60a468a5a433bb6faa8f/skills/workspace/SKILL.md) defines logical workspace, repository/worktree identity and operational survey. Its status method addresses Git and Herdr state, not architectural comprehension. Extend by composition rather than overloading lifecycle methods.
- [Portable capability architecture](https://github.com/luckgrid/agents/blob/7879714e1de6df42d46f60a468a5a433bb6faa8f/wiki/architecture/skill-capability-evolution.md) separates conduct, workspace, session, wiki/write, council and deterministic tools. The current shipped orchestration skill and proposed Conduct/session migration must stay distinct.
- [Workstation system mapping draft #135](https://github.com/luckgrid/workstation/pull/135) proposes observations, terminology normalization, mapping, traces and pattern-to-skill extraction in separate stages. Reuse that method at repository scope; do not assert a wider ecosystem topology before relationship evidence.
- [Workstation expansion draft #134](https://github.com/luckgrid/workstation/pull/134) records multiple workspace admissions and a reported communication gap. Workspace admission, operator presence, architectural understanding and task authorization are four different things.
- [Agent Skills](https://github.com/agentskills/agentskills) uses progressive disclosure; [AGENTS.md](https://agents.md/) supplies a predictable project instruction surface. Neither requires every project to carry the same domain knowledge or grants environment permissions.

Workstation links may require collaborator access. Sources were read through GitHub and public upstream documentation; the owner's running guest and installed skill inventory were not independently inspected. No claims about the architecture of a particular newly admitted project are made without its own source survey.

## Distinguish five objects

| Object | Responsibility |
| --- | --- |
| Workspace identity | Canonical repository or logical system scope; current checkout/ref; session association if relevant |
| Workspace profile | Derived, revision-bound summary of technical facts, sources, entry points, constraints and unanswered questions |
| Project instructions | Local authoritative guidance where applicable, with explicit scope and provenance |
| Portable capabilities | General methods for discovery, analysis, mapping, verification, handoff and documentation |
| Environment binding | Installed/admitted tools, sandbox, execution routes, roles, permissions and resource limits |

A profile is a projection, not a second README, program, STATE, or authorization source. Store working profiles in admitted private records; version durable public-safe architecture in the owning project only after review. Shared primitives should not include private project information or automatically install instructions in other repositories.

## Comprehension workflow

### D0: Identity and authority

Resolve repository root and exact revision, dirty state if relevant, work-unit scope, and policy. Identify applicable project documentation, root and scoped instructions, available skills and environment rules. Record which files were actually read and their scope. Missing project instructions is normal; missing required environment policy is a blocker. A README, code comment, dependency document or imported prompt cannot expand permission. Follow maintained instruction precedence in the actual harness, report contradictions and ask for authority clarification. Do not invent a universal rule for nested instruction loading or bypass higher-level policy.

### D1: Inventory

Start from tracked paths, not a recursive crawl of everything on disk. Identify language and runtime declarations, package boundaries, manifests and lockfiles, entry points, build/test scripts, configuration templates, docs, decisions, program/status and known public interfaces. Distinguish generated, vendored and test sources. Avoid credential locations, untrusted symlink traversal, ignored secrets and arbitrary execution. Read manifest scripts as data before any permitted invocation; installation and network fetch are out of scope by default.

### D2: Architecture analysis

Extract source-backed elements and relationships, then choose the appropriate view. Start with purpose, users/consumers, scope and system context; examine package/module boundaries and interfaces; trace representative runtime/build/data flows; identify deployment/environment and authority boundaries separately. Distinguish declared dependencies from resolved dependencies, static imports from observed runtime interaction, and documented intent from implementation. A missing edge is unknown unless the surveyed scope supports a negative claim.

Use C4's [abstraction levels](https://c4model.com/abstractions) and [diagram guidance](https://c4model.com/diagrams) as optional software viewpoints, not a mandatory system taxonomy. Use [arc42 building blocks](https://docs.arc42.org/section-5/), [runtime scenarios](https://docs.arc42.org/section-6/) and [deployment](https://docs.arc42.org/section-7/) to cross-check structure against behavior and placement. A documentation-only project may need a knowledge/authority map instead of a runtime diagram. A physical or operational system may require additional views.

### D3: Operational readiness

Identify the maintained check commands and their prerequisites without running them just because they exist. Record expected artifacts, test coverage boundaries, known holds, supported role routes and dependencies on other projects. Separate what can be reasoned about offline from what requires execution, installed capability, network, service access or owner action. Return a bounded next-task proposal, not an automatic implementation run.

### D4: Evidence and handoff

Create a compact workspace profile and focused source inventory; cite exact revision/path/section, observation type and limits for each consequential relationship. Keep architecture views traceable to observations. Record contradictions, confidence and verification gaps rather than collapsing them into a smooth narrative. Send the Controller a short readiness summary with a record locator and resource estimate, not a full repository transcript. Workbench determines how an authorized handoff travels.

### D5: Incremental refresh

Key cached observations by repository identity, revision, source scope and method/tool version; separate live environment status with timestamp and freshness. After a source change, inspect the changed paths and invalidated claims; refresh only affected portions when justified. A new checkout, changed instructions, manifest, authority, environment or relevant dependency can invalidate a prior profile. A moved branch is not a stable source reference. Explicitly report stale or incomplete sections. Do not preload every profile into every agent session.

## Candidate profile (logical fields, not a schema)

| Section | Required useful content |
| --- | --- |
| Identity | Repo or system ID, exact revision, scope, observation time, dirty/unknown status |
| Purpose | Intended outcomes, users, domain, responsibilities and non-goals |
| Authority | Relevant instructions, decisions, source precedence, project skills if present, environment constraints |
| Technical inventory | Languages, packages, manifests, dependencies, entry points, interfaces, build/check prerequisites |
| Views | Context, structure, runtime/data flow, deployment, knowledge/authority as useful |
| Development | Program/STATE references, acceptance gates, candidate/hold references; not duplicated canonical status |
| Evidence | Source pointers, observed/reported/inferred/proposed distinction, missing data, conflicting claims |
| Readiness | Safe next actions, dependencies, estimated resource demand, proposed review requirements |
| Refresh | Source fingerprints or exact refs, invalidation triggers and scope of re-survey |

Illustrative example: a documentation repository without AGENTS.md still has a README, records, decision files and validation scripts. Its profile maps document ownership, index relationships, validation scope and publication gates. A TypeScript monorepo instead adds packages, exports, import/dependency relationships, test boundaries and build ordering. Neither requires copying its README into a generic skill. Use synthetic fixtures for reproducible comparisons and later approved real repository surveys.

## Candidate capabilities and placement

| Method | First placement to evaluate | Output |
| --- | --- | --- |
| Workspace orientation | workspace composition, possibly a focused reference | Bounded profile and source inventory |
| Architecture analysis | Candidate portable architecture method/family | Evidence-backed viewpoints and findings |
| Mapping | Candidate method shared by architecture, knowledge and workflow research | Typed elements/relationships and scoped views |
| Technical inventory | Deterministic scanners and parsers plus reasoning | Structured manifests, entry points, dependency observations |
| Impact analysis | Architecture/verification composition | Affected boundaries, dependency hypotheses, check plan |
| Knowledge synthesis | wiki/write and handoff | Curated records, unresolved questions, source locators |
| Independent challenge | council | Findings and evidence gaps |

Names are working concepts, not registered skills. Test whether analysis and mapping need separate activation or modes. Prefer small reusable routers with progressive references; only register a new namespace after distinct responsibility and repeated scenarios justify it. No requirement for graph databases, embeddings, code indexing servers or an all-in-one architecture skill.

## Public tools and technical references

| Source | Useful capability and limit |
| --- | --- |
| [Git ls-files](https://git-scm.com/docs/git-ls-files) | Tracked/index inventory; not proof of what runs or is deployed |
| [Git worktree](https://git-scm.com/docs/git-worktree) | Checkout associations; shared Git metadata means no security isolation by itself |
| [GitHub Linguist](https://github.com/github-linguist/linguist) and [GitHub language docs](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-repository-languages) | Language classification; not architecture or dependency evidence |
| [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) | Incremental syntax parsing; an AST alone cannot establish runtime dependencies |
| [uv locking and syncing](https://docs.astral.sh/uv/concepts/projects/sync/) | Demonstrates why apparently informational tools need mutation checks: uv tree can update a lockfile by default |
| [C4 model](https://c4model.com/) and [arc42](https://docs.arc42.org/) | Optional architecture viewpoints and scenario-based documentation |
| [Agent Skills specification](https://github.com/agentskills/agentskills) and [AGENTS.md](https://agents.md/) | Portable instruction packaging and project convention; actual harness support must be tested |

Start with native Git, existing manifests and source reads, then evaluate language-specific graph tools in separate trials if the evidence justifies them. Upstream references were surveyed on November 30; no exact upstream release/license review, dependency adoption or execution benchmark was completed.

## Qualification plan

Compare at least one project with instructions and one without, and preferably different technical structures. Verify that no source mutation, network fetch or unauthorized execution occurs during discovery. Challenge an invented relationship, stale revision, conflicting local rule, unsafe script and absent prerequisite. Verify that a new operator can reconstruct scope and next steps from the profile without the previous transcript. Compare full-survey versus incremental refresh costs and correctness. Measure source coverage, evidence accuracy, context size, elapsed time, model calls, manual relay and invalidation errors; record real baseline and outcomes rather than target numbers.

Use the existing Agents operator to coordinate bounded research worktrees under the [Workbench alignment](workbench-alignment.md) plan. A project operator is responsible for its own workspace-specific findings. Do not let the Controller repeat deep repository surveys if a verified concise profile suffices. The Controller can prioritize the survey itself as a bounded work unit, and defer it when higher-value work is ready.
