# Shared tool integration

Status: proposed. This is a placement and qualification plan, not a runtime, skill namespace, dependency or installation contract.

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

1. Inventory existing skills and standard tools; select a read-only pilot (Markdown lookup).
2. Map to the owning Tools interface, pin the version in the authorized environment and compare baseline and tool-assisted results.
3. Measure selected-context bytes, elapsed time and accepted output quality with Frugal's measurement method.
4. Extract generic implementation only where reuse and stable interface are proved. Keep domain validation with its owner.
5. Review source, qualify exact candidate, then separately approve distribution, installation and runtime admission.

Do not introduce a generic adapter framework or migrate the Agents checker wholesale before evidence.
