# Writing System: layered processing and model allocation

Date: 2026-12-05
Status: research addendum / proposed, non-installed
Scope: Agents, Writing System and planned Frugal integration

This is a new follow-up to the [December 4 evidence record](../../../wiki/records/2026-12-04-writing-system.md), not the completed Deep Research article. The owner wants to preserve that article separately and investigate the gap between deterministic utilities and expensive generative reasoning. The report body was not available to the author of this addendum; its intake is pending. Do not attribute the proposals below to that report.

## Design objective

Spend expensive model capacity on work that benefits from it: resolving ambiguity, reasoning across evidence, producing high-quality writing and generating meaningful variation under approved contracts. Avoid using a generative model as a general-purpose parser, formatter, search engine, counter or schema validator. Equally, avoid forcing creative or interpretive tasks into a deterministic template merely to reduce token use.

Agents is a capability repository, not exclusively a skill collection. Skills may explain a method; tools, libraries, packages and services may implement reusable processing. Rust is the preferred implementation language for new code where appropriate; this does not mandate rewriting useful existing tools or selecting a model runtime before measurement.

## Proposed processing layers

| Layer | Responsibility | Example candidates | Output |
| --- | --- | --- | --- |
| L0 deterministic | Search, parse, normalize, deduplicate, resolve exact rules, check hashes and schemas, render | git/gh, ripgrep, jq, RTK when admitted, Rust libraries | Exact records, diagnostics, evidence references |
| L1 semantic | Retrieve, rank, cluster, identify candidate entities and relevant passages | QMD when admitted, embeddings, cross-encoders, small classifiers | Ranked evidence and uncertain annotations |
| L2 bounded decision | Classify intent, select candidate profiles, estimate difficulty, score relevance, suggest routing or review | Jev-style typed decisions, local classifiers, constrained small models | Typed decision, uncertainty, abstention, provenance |
| L3 reasoning | Resolve conflicting evidence, interpret requirements, develop a brief and argument, plan the composition | Task-adequate reasoning models, escalation to stronger models | Resolved brief, claim map, unresolved issues |
| L4 expression | Produce or revise technical prose, stories, copy and audience-specific variants | Task-adequate generative models, stronger models for difficult composition | Draft artifact and revision metadata |

Assurance crosses all layers. Deterministic checks can prove schema validity and exact invariants; semantic checks can suggest omissions and contradictions; domain reviewers decide claims and approvals. No score, model output or profile selection grants permission to publish, execute, transfer, install or modify a workspace. A task may skip layers, use several in parallel or return to retrieval. This is not a required five-call pipeline.

```mermaid
flowchart TD
    A[Request and authorized sources] --> B[Deterministic discovery and normalization]
    B --> C[Semantic retrieval and ranking]
    C --> D[Bounded decision and routing]
    D --> E[Reasoning and evidence reconciliation]
    E --> F[Profile-aware expression]
    F --> G[Validation and review]
    G --> H[Accepted artifact or explicit blocker]
    G -. missing evidence or quality failure .-> C
    P[Policy and profile authority] -. constrains .-> D
    P -. constrains .-> F
    P -. constrains .-> G
```

## A portable intermediate representation

Treat the writing brief and evidence packet as a versioned intermediate representation (IR), analogous to a compiler boundary, not a claim that language or meaning can be compiled without ambiguity. Separate exact source material, extracted observations, interpretations, proposed claims, resolved constraints and rendered prose. Do not replace the original source with an embedding or a lossy summary.

Illustrative Rust types (not an implemented crate or validated API):

```rust
enum Audience {
    Agent,
    Human,
    Mixed,
}

enum Decision<T> {
    Selected { value: T, evidence: Vec<EvidenceRef> },
    Abstain { reason: String },
    Conflict { alternatives: Vec<T> },
}

struct EvidenceRef {
    source_id: String,
    revision: String,
    locator: String,
    content_digest: String,
}

struct WritingBrief {
    schema_version: String,
    audience: Audience,
    profile_ids: Vec<String>,
    evidence: Vec<EvidenceRef>,
    required_claim_ids: Vec<String>,
    unresolved: Vec<String>,
}
```

A real design also needs authority and disclosure scope, immutable profile revisions, claim-to-evidence links, source rights, exact quoted spans where authorized, task budget, language/locale, artifact type, identity/channel, assurance level and mandatory constraints. The resolver must distinguish missing, conflicting, inferred and approved information. An explicit unknown is preferable to an invented default.

Rust's enums, pattern matching, ownership and typed error handling are useful for expressing these states and making unhandled cases visible. Serialization and schema validation are possible at boundaries; compile-time types alone cannot establish truth, calibrated confidence, semantic fidelity or voice quality. Candidate libraries include Serde for interchange, parser libraries for document structure, and local inference adapters only if the workload warrants them. No dependency is selected here.

Keep human-readable Markdown as a durable artifact and stable machine-readable data as an optional companion. Do not serialize all intermediate objects into every prompt. Pass references and only the necessary excerpts; retrieve the exact source on demand. Preserve commands, errors, identifiers, revision pins, numerical values, negations, exceptions and authority boundaries exactly. A human operator handoff retains guided steps, prerequisites, expected outcomes and recovery; an agent-only brief may be denser but must retain the same substantive evidence and constraints. Existing wiki and workspace-handoff contracts govern their respective outputs.

## Bounded decisions and alternatives

The owner supplied a [Hugging Face community guide to Jev](https://huggingface.co/blog/sora-2/how-to-use-the-jev-ai-model-a-step-by-step-develop). The [provider site](https://thejevai.com/) describes a typed decision API for classification, scoring and proposition judgments, with probabilities and shared state. It advertises a pinned model and a moving alias, plus agent integration. These are provider claims, not an independent performance, security or licensing audit. The community guide is older than the currently advertised model and should not be treated as the API contract. Jev is not the same thing as JEPA (joint-embedding predictive architecture).

| Approach | Investigate for | Main limitation / gate |
| --- | --- | --- |
| Explicit rules and schemas | Exact profile constraints, deterministic routing, required fields | Cannot infer ambiguous intent; maintain rule coverage |
| Embeddings and cross-encoders | Evidence retrieval and reranking | Similarity is not entailment or authority; retain source spans |
| Small task-specific classifier | Intent, audience, relevance, risk signals | Requires representative evaluation and drift monitoring |
| Jev-like typed decision API | Multiple bounded questions on one state | External data boundary, versioning, calibration, pricing and vendor dependency |
| Small constrained generative model | Extracting structured candidates and simple transformations | Schema-valid output can still be false; validate and abstain |
| Learned router or cascade | Allocate reasoning or writing models by task | Routing and retry overhead; false cheap-model acceptance |
| Local inference harness | Private-data workloads, predictable interfaces | Hardware, memory, maintenance, model licenses and throughput |
| Latent semantic architectures | Longer-term representation/decoding experiments | Research maturity and lack of proven writing-contract fidelity |

Candidate implementation resources (not admitted or selected): [Sentence Transformers cross-encoders](https://sbert.net/docs/package_reference/cross_encoder/model.html), [Candle](https://github.com/huggingface/candle), [llama.cpp](https://github.com/ggml-org/llama.cpp), [Serde](https://serde.rs/), and [Jev agent skill](https://github.com/jev-ai/jev-agent-skill) (provider-advertised; repository not audited). Inspect exact versions, model cards, licenses, dependencies, telemetry, network access and operational requirements before evaluation. Use local or synthetic data first; do not send private corpus material to a hosted decision or embedding service without separate authorization.

[FrugalGPT](https://arxiv.org/abs/2305.05176) studies prompt adaptation, approximation and cascades. [RouteLLM](https://arxiv.org/abs/2406.18665) studies learned strong/weak model routing. Both motivate comparison with simple rules and single-model baselines, not a promised savings percentage. [VL-JEPA](https://arxiv.org/abs/2512.10942) is a vision-language research example of separating representation prediction and selective text decoding; it is a longer-term conceptual reference, not a drop-in writing engine.

## Routing, contracts and evaluation

A proposed routing policy starts with exact deterministic checks, then selects the least costly capable path for the actual task and assurance requirement. Uncertain or conflicting results request evidence, abstain or escalate. Strong models may be selected directly when complexity or risk warrants it. Repeated failure stops with a useful blocker. A lower-cost model must not overrule a hard rule or authoritative fact. Keep independent approval separate from automated review.

Start with reproducible offline fixtures for the two proposed P9 consumers (wiki and workspace handoff), plus synthetic creative variants. Include difficult negative cases: conflicting profiles, unapproved brand inheritance, missing citations, stale revisions, contradictory evidence, injected instructions in retrieved text, omitted exceptions, malformed output and a command altered during compaction. Test multilingual and audience variation when relevant. Use blinded human editorial review for expression, and deterministic checks for hard invariants.

Compare (A) a capable model with ordinary tools and the full necessary context, (B) deterministic preprocessing and selective retrieval, (C) B plus bounded decision/small-model routing, and (D) C plus escalation and specialized composition. Run the same fixture set with pinned versions, policy, budgets, hardware and repeated trials. Record cache state and failure/retry counts. Measure input/output and cached tokens per model, total cost including retrieval and retries, local compute and latency, acceptance rate, claim/evidence fidelity, exact-field preservation, routing false acceptance, escalation rate, and blinded voice/quality scores. Report cost per accepted artifact and quality by task class, not just average tokens. Establish acceptable quality floors and zero tolerance for designated hard-invariant violations before comparing costs. No measured savings are available from this addendum.

## Relationship to existing work

- P8: preserve the completed research as a separate, rights-reviewed asset; reconcile authority, historical contracts, private evidence and current implementation before making structural claims.
- P9: keep the initial portable writing method model-agnostic; prove the two consumers before introducing required tool or model dependencies. Use the IR and evaluation ideas as candidate fixtures, not prerequisites for the first generic draft.
- P10: only after the existing evidence gates, consider typed profile selection and validation without changing default wiki behavior.
- M8 Frugal: reuse its existing search-before-read, bounded output and exactness principles. This proposal extends resource allocation, not its current rules; in particular, durable docs and records must not be reduced to terse chat output. RTK and QMD admission remain separate Workbench decisions.
- Future tool/package/service experiments: start with a small offline fixture runner or typed evidence/profile library only after duplication review and owner scope. A shared model gateway, service, new workspace, runtime hooks and latent-model integration are later options, not authorized implementation.

The public repository retains original synthesis and source links, not private corpus bytes, private profiles or copied proprietary standards. No model, tool, skill, service, dependency, credentials, external API call or installation is authorized by this document. All new architectural details remain proposed pending review.
