---
id: AS-REC-2026-11-30-WORKSPACE-RESEARCH
kind: research
title: Agent workspace interaction source survey and experiments
summary: "Upstream capability references, minimal prototype candidates, proof gates and cross-repository handoff."
status: proposed
created: 2026-11-30
updated: 2026-11-30
related: [AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-REC-2026-11-30-WORKSPACE-PATTERNS, AS-ARCH-CONDUCT-SESSION-MIGRATION]
---

# Agent workspace interaction source survey and experiments

Research checked 2026-11-30. Links refer to upstream documentation or repositories, not pinned imports. Capabilities below are upstream claims; no version, licensing compatibility, security review or runtime qualification is implied. Verify the exact release, licence and installed support before adoption or reuse. No dependency is added.

## Session and interaction backends

| Source | Observed capability | Application and limit |
| --- | --- | --- |
| [Herdr automation](https://herdr.dev/tui/docs/agent-automation/) | Workspace, tab and agent automation examples | Immediate experiment for locating and coordinating views; do not infer work authority from a pane |
| [Herdr CLI](https://herdr.dev/tui/docs/cli-reference/) | Pane/agent commands, session snapshots and manifest-defined plugin actions/panes/hooks | Candidate backend and extension mechanism; check installed version and supported flags |
| [Herdr socket API](https://herdr.dev/tui/docs/socket-api/) | Pane operations, snapshots and event-driven agent waits | Prefer structured observations to screen scraping; verify event semantics and reconnect behavior |
| [Herdr upstream skill](https://github.com/herdrdev/herdr/blob/master/skills/herdr/SKILL.md) | Product-specific guidance | Learn interface concepts, do not copy upstream skill or restore a Herdr namespace in Agents |
| [Kitty remote control](https://sw.kovidgoyal.net/kitty/remote-control/) | Scriptable terminal control | Alternative backend reference; remote-control permissions need explicit scoping |
| [tmuxp](https://github.com/tmux-python/tmuxp) | Declarative workspace files | Design precedent for reproducible layout profiles only; not a proposal to adopt tmux |

Herdr plugin surfaces may eventually host the scratchpad or dashboard; first validate basic external programs in panes. A manifest hook is not a workflow engine. A session snapshot does not establish permission or verified work completion.

## Scratchpad and context tools

| Source | Capability | Experiment |
| --- | --- | --- |
| [Helix](https://github.com/helix-editor/helix) | Terminal editor | Edit plain Markdown; evaluate navigation, save behavior and keyboard UX |
| [zk](https://github.com/zk-org/zk) | Markdown-based note assistant | Explore note IDs, links, search and local notebook organization without prescribing a knowledge authority |
| [Glow](https://github.com/charmbracelet/glow) | Terminal Markdown rendering | Read-only preview of notes, prompts and derived summaries |
| [Watchexec](https://github.com/watchexec/watchexec) | React to filesystem changes, including coalesced events | Trigger bounded re-indexing of a test scratchpad, not shell execution of note content |
| [dstask](https://github.com/naggie/dstask) | Git-oriented task and note management | Compare task identity, note attachment and status UX; do not introduce another authoritative task store |

A minimal pilot could use the owner's existing editor, Markdown, explicit submission and a deterministic watcher. A watcher cannot prove that a save is complete or an action authorized; re-read, debounce, validate and deduplicate. Avoid placing private working material in the public source checkout.

## Dashboard and tool development

| Source | Capability | Experiment |
| --- | --- | --- |
| [lnav](https://github.com/tstack/lnav) | Terminal log navigation | Inspect sanitized fixture events/logs without coupling log UI to the operator |
| [Ratatui](https://github.com/ratatui/ratatui) | Rust TUI library | Candidate custom dashboard or scratchpad UI after stable structured contracts emerge |
| [Herdr CLI](https://herdr.dev/tui/docs/cli-reference/) | JSON snapshot and plugin surfaces | Build a read-only projection of session health first; include freshness and unknown markers |

Prefer existing structured run/status/log interfaces and a simple text projection before building a custom TUI. Rust is a candidate for reusable native tools, not a requirement for the pilot.

## Broader architectural references

The [autonomous workflow contracts research](../2026-11-24-autonomous-workflow-contracts.md) already points to W3C PROV and OpenTelemetry for evidence vocabulary. Carry the existing work/run/candidate/evidence distinctions into note processing; a trace is an observation, not authority. Compare the existing Workbench durable queue and record interfaces before evaluating any database or event broker. Markdown plus a small append-only fixture ledger is sufficient to test the concept; actual durability, atomicity and retention need an environment-owned design.

## Experiment sequence

| Stage | Deliverable | Gate |
| --- | --- | --- |
| E0: Inventory | Installed backend/harness capabilities, current record/store interfaces and ownership map | Distinguish documented, observed, unsupported and unknown features; no live changes |
| E1: Layout | Disposable test workspace with operator, editable note and optional diagnostics | Idempotent provisioning; no duplicate operator; preserve unrelated sessions |
| E2: Context sync | Fixture notes, revision identifiers, watcher/reconciliation and read-only summary | Edits and missed/duplicate events converge; draft and quoted material never dispatch |
| E3: Intent admission | Explicit selection/submit, proposed request, validation and receipt in test scope | One request per submission; stale revision, unauthorized effects and ambiguous scope fail safely |
| E4: Continuity | Restart and alternate authorized harness; bounded delegated classification | Same admitted context recoverable; reviewer independence preserved; conflicts visible |
| E5: Dashboard | Structured status projection with optional native viewers | Stale and missing data labeled; view can close/reopen without affecting runs |
| E6: Method extraction | Scenario comparison, reusable skill composition, adapter gaps and handoff | Demonstrated portable gap before new namespace or dependency; independent review and owner acceptance |

Suggested measurements: note-to-context latency, duplicate deliveries/effects, missed-event recovery, lost edits, incorrect classifications, manual steps, model calls/context tokens, restart recovery, number of competing writers, and diagnostic time. Record baseline and observed results, not invented thresholds. Stop on unauthorized effects, corruption, leaked notes or uncertain authority. Use synthetic content and disposable workspaces first.

## Ownership and handoff

- Agents: portable terms, skills, examples, capability contracts and evidence conventions; record alternatives and uncertainty here.
- Workstation/Workbench: layout profiles, backend adapters, installed CLI proof, local storage, queue/hooks, access control, policy enforcement, dashboards and runtime qualification. [Workstation](https://github.com/luckgrid/workstation) is private.
- Related knowledge or workflow projects: coordinate authority before moving records or introducing a shared workflow engine. Do not presume graduation or migration from a reference.
- Owner: choose defaults, privacy/retention preferences, allowed autonomous effects and acceptance/release policy.

Follow-on brief: inspect existing Workbench interfaces read-only, compare them with the six experiments, and propose the smallest report-only implementation slice plus evidence gates. In a parallel Agents session, map the examples to current skills and candidate Conduct/session capabilities, preserving the distinction between portable method and backend. Reconcile findings into a later dated record; do not install, dispatch or amend a qualified unrelated candidate as part of this research.
