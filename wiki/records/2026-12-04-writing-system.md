---
id: AS-REC-2026-12-04-WRITING-SYSTEM
kind: session
title: Writing System source reconciliation and skill planning
summary: "Owner direction, preliminary private-source audit, proposed public writing capability and P8–P10 handoff; no private corpus publication or runtime admission."
status: active
created: 2026-12-04
updated: 2026-12-05
related: [AS-ADR-0003, AS-REC-2026-11-24-SKILL-SYSTEM-PLANNING, AS-ARCH-WRITING-SYSTEM, AS-PROGRAM, AS-STATE]
---

# Writing System source reconciliation and skill planning

## Intent

The owner wants reusable writing primitives in Agents now, with a future Writing System workspace able to compose them. The work should address consistent but distinct brand voices, public technical writing, precise internal specs and prompts, and creative expression. Parent brands, endorsed products, concept brands and independent partners must retain distinct identity boundaries. The future workspace is an archetype, not a request to create or install it now. Unresolved ownership can be revisited through later migration or refactoring.

## What was checked

Authenticated GitHub inspection on 2026-12-04 located the historical Writing System corpus, read key foundation, communication-model, technical-specification and contract passages, and compared the November 24 citation against current main. Keyword searches for writing, pseudocode, brand voice and content writing were bounded to 25 results each. The recursive tree inventory was complete; not every document, template, historical branch or implementation was read.

| Source | Revision / observation |
| --- | --- |
| [Agents main](https://github.com/luckgrid/agents/tree/c72264df28e1bd5fc0a1a48936b21bf61512f05e) | D5/D6, P8–P10, existing wiki and handoff modes; twelve source skills, no write namespace |
| [Workstreams Writing System tree (private)](https://github.com/luckgrid/lg-workstreams/tree/40066385dd436743023d715c564416105adcd13c/Plan/bin/systems/writing-system) | Main at 40066385dd436743023d715c564416105adcd13c; root tree `467ec0937be087ce8bb8db2cef4e526a7dd2707f` |
| [Workstreams delta (private)](https://github.com/luckgrid/lg-workstreams/compare/c1c9ef09c56cbbda2ed2ca381561c082dd27a49e...40066385dd436743023d715c564416105adcd13c) | Exactly one newer main commit; two Workflow Factory research files changed, no Writing System path |
| [Wiki-nest structure (private)](https://github.com/luckgrid/wiki-nest/blob/392c3698eb4bc944f69cf03944c9f52987d4333c/wiki-structure.md) | Accepted local adaptation; older Workstreams structure and filename contracts are lineage, not overriding authority |
| [Luckgrid.net inherited content program (private-source lineage)](https://github.com/luckgrid/luckgrid.net/blob/d2880aea2f935fedc89cdccdaa922c3ce6b880fe/wiki/program/current-site-content-alignment.md) | Search-result revision, not verified latest; historical content migration is not new acceptance |

## Decisions and evidence

D5/D6 are accepted direction from the earlier ADR, not completed implementation. The owner's new direction supports primitive writing methods in Agents and a distinct future Writing System. Exact mode names, contract composition, consumer pair and evidence-gate split below are proposals from this session, not a new ADR.

Historical sources include a foundation, capability and adapter map, adaptive communication architecture, technical/brand/operations models, pseudocode and specification foundations, wiki and filename contracts, kernel and program templates, Build migration plans and archived research. The historical contracts are marked draft (wiki v0.4, filename v0.2). A resolved historical technical-editorial review provides an applied precedent for using stronger procedural rigor only where executable instructions need it, retaining readable explanatory prose elsewhere. This is not universal adoption. No private text, brand profile or private artifact is reproduced here.

No newer Writing System main-tree change was found after the planning citation. Other branches and repositories are not exhaustively reconciled. P8 still needs full template and authority review, actual uWiki Build/product and implementation behavior, wiki-reader behavior, current Workstation and local Agents rules, source rights and contradictions. Historical source metadata does not confer public clearance.

## Proposals

See the [architecture](../architecture/writing-system.md) for compositional taxonomy, technical expression, brand boundaries and the candidate six-mode router. A generic greenfield P9 draft may proceed with named gaps, subject to owner scope and qualification. Keep a hard gate on structural or source-derived normative claims and private disclosures. P10 waits for P8 and relevant P9 contracts.

The original session prepared a private corpus-staging utility, private operator packet and unqualified generic skill draft. The public repository retains only the sanitized [handoff](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/operator-handoff.md), [draft method outline](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/write-candidate.md) and [owner-side staging utility](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/stage-corpus.py). The script is not a skill or approved transfer route. Full private material remains outside this repository.

## December 5 follow-up

The owner requested preservation of the completed Deep Research article as a PR asset and identified an additional optimization direction: deterministic utilities, semantic and bounded decision models, and task-appropriate reasoning models can prepare information for high-quality profile-aware writing. Rust is preferred for reusable processing code where appropriate; Agents may contain tools, packages and services as well as skills. See the [layered processing research addendum](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/layered-processing-and-model-allocation.md). The completed article was not accessible to the follow-up session; [original report intake](https://github.com/luckgrid/agents/blob/04710f9059c44b36268353f36956030547ec47b4/assets/writing-system/2026-12-04/README.md) remains pending, with disclosure and rights review required before public inclusion. The addendum is original follow-up research, not a replacement for the article. No new dependency or runtime admission follows.

## What's next

Controller reconciles active work and assigns the admitted Agents Operator. Stage the exact private corpus via an authorized owner-side route, then complete P8. P9 needs P1 overlap analysis, two real consumer proofs, registry/validator agreement, exact-head checks and independent review. P10 requires the reconciled structural profile and regression fixtures. Preserve unrelated holds and do not install, dispatch or transfer from this record. The research session did not access the guest, execute the staging utility against GitHub, qualify the skill or deposit the corpus.

This documentation delivery records the session; it does not implement `write`, change the existing skill registry or authorize any runtime mutation.

**Migration note (2026-12-11):** the historical bundle is proposed for relocation to Writing System (private) in [PR #2](https://github.com/luckgrid/writing-system/pull/2); the links above retain the exact public source revision. No new skill or runtime is admitted.
