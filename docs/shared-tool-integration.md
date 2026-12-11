# Shared tool integration

Status: ownership and first pilot accepted by the owner, 2026-12-11. Interface details and qualification remain proposed; no runtime, new namespace, dependency or installation is authorized.

## Ownership

| Layer | Owns |
| --- | --- |
| Agents | Portable methods, skill contracts, harness-neutral composition and Agents-specific validation |
| Shared Tools | Independently useful deterministic processing, libraries and CLI packages |
| Resource and system contract owners | Resource identity, authoritative schemas, work/event/artifact contracts and retention policy |
| Workflow runtime | Resolve capabilities, sequence steps, retries, checkpoints and evidence |
| Environment | Credentials, execution, release installation, admission, sandbox and approvals |
| Domain workspaces | Applied profiles, domain rules, validators and authoritative content |

Prefer standard tools before custom code. Keep Agents public and independently usable: no private package import, hard-coded checkout path, provider credential or runtime dependency. Optional integration identifies an available capability by interface; the environment supplies its admitted implementation. Keep native semantics visible.

## Candidate integrations

| Capability | Consumer | First proof |
| --- | --- | --- |
| Markdown index and exact locator lookup | wiki, frugal | Read-only retrieval with source re-read; identify stale or partial results |
| Shared workspace preflight | workspace | Same read-only evidence across two repositories; no automatic mutation |
| Hash and manifest utilities | workspace-handoff, council | Exact candidate and digest match; reject missing, altered or ambiguous input |
| Budget and output measurement | frugal | Measure selected bytes and accepted-artifact quality; preserve full failure output |
| Skill validator | Agents | Keep local ownership; extract generic functions only after a second consumer and parity fixtures |
| Task, note and session adapters | orchestration, workspace | Optional provider mapping; preserve stable IDs and native permissions; no new namespace yet |

Use the owning Tools catalog and existing system capability, work, event and artifact contracts rather than duplicating schemas here. Reuse existing commands where admitted. The Tools workspace is private; absence of its packages must not make public skills unusable.

## Integration contract

- Trigger: a skill needs a bounded operation with measurable output, or a second consumer demonstrates reusable processing.
- Inputs: explicit operation, version/interface, scoped source or locator, parameters, authorization and required evidence.
- Outputs: structured result, status, diagnostics, exact input identity and evidence reference where applicable; use the owning contract.
- Failure: distinguish unavailable, unsupported, partial, invalid, refused and failed. Fail closed when a required input, permission or result is absent. Optional fallback must preserve semantics and disclose lost coverage.
- Fixtures: success, unavailable implementation, unsupported operation, malformed input, partial/stale result, permission refusal and deterministic replay. Compare two consumers before extraction.

## Delivery order

1. Inventory existing skills and standard tools; use the selected Markdown retrieval pilot.
2. Map to the owning Tools interface, pin the version in the authorized environment and compare baseline and tool-assisted results.
3. Measure selected-context bytes, elapsed time and accepted output quality with Frugal's measurement method.
4. Extract generic implementation only where reuse and stable interface are proved. Keep domain validation with its owner.
5. Review source, qualify exact candidate, then separately approve distribution, installation and runtime admission.

Do not introduce a generic adapter framework or migrate the Agents checker wholesale before evidence.

## First pilot: Markdown retrieval

Use `wiki` and `frugal` as two consumers of one admitted, optional Markdown index. The tool's own CLI and schema are authoritative; no duplicate index or search API is introduced. Start after the shared resource/index contract qualification gate, not in parallel with an unresolved contract change.

| Input | Requirement |
| --- | --- |
| Scope | One authorized, audience-separated source root per local index; no hidden worker state or mixed audiences |
| Candidate | Exact source revision, object format and namespace-qualified resource identity when resource mode is required |
| Tool | Exact version and declared interface; derived database outside the source tree |
| Query | Explicit ID, path, relationship or bounded retrieval question; a small selected context budget |

Compare ordinary file discovery and source reading with index-assisted lookup. Build the index in authorized scratch using the owning tool. Read the SQLite index in read-only mode; verify its schema and completeness. Reopen the exact source at its recorded revision and compare its digest before using an index result as evidence. Local projection keys are not resource identities. The index never decides authority. Do not sync or export derived databases.

| Fixture | Required result |
| --- | --- |
| Exact ID and related page | Both methods resolve the same source and preserve citations |
| Duplicate or absent ID | No invented or arbitrarily selected identity |
| Stale source digest | Refuse the stale result; rebuild only with authorization or read the authoritative source |
| Partial index | Non-zero by default; inspect partial metadata even if partial publication was explicitly allowed; never qualify incomplete coverage |
| Missing tool or unsupported schema | Fall back to direct source reads, disclose reduced coverage, stop if required evidence is unavailable |
| Unauthorized or mixed audience | Refuse indexing; never widen scope or export private data |

Record exact source/tool revisions, fixture results, selected-context bytes, elapsed time and accepted-output quality for both consumers. A faster or smaller output is not acceptance if the evidence or semantic result regresses. Run independent review before adoption; distribution, pinning, installation and admission remain separate.
