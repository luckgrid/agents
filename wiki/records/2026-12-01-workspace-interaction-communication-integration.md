---
id: AS-REC-2026-12-01-WORKSPACE-COMMUNICATION-INTEGRATION
kind: session
title: Integrating the workspace interaction research (#35) and the standing-agent communication lessons (#36)
summary: "Owner-authorized review, remediation, qualification and squash landing of Agents #35 then #36 (docs only). One index remediation on #35; #36 integrated after #35 with an index union. Source only: no skill, pin, install, guest or runtime change; the guest named-ref condition stays open. Issue #12 closed; STATE moved to the new tip."
status: active
created: 2026-12-01
updated: 2026-12-01
related: [AS-REC-2026-11-30-WORKSPACE-INTERACTION, AS-REC-2026-11-30-WORKSPACE-PATTERNS, AS-REC-2026-11-30-WORKSPACE-RESEARCH, AS-REC-2026-11-30-WORKBENCH-PROGRAM-ALIGNMENT, AS-REC-2026-11-30-WORKBENCH-OPERATOR-HANDOFF, AS-REC-2026-11-30-WORKSPACE-INTELLIGENCE, AS-REC-2026-11-30-RESOURCE-AWARE-COORDINATION, AS-REC-2026-11-30-INTELLIGENCE-COORDINATION-PROGRAM, AS-REC-2026-12-01-STANDING-AGENT-COMMUNICATION-PILOT, AS-REC-2026-11-24-MERGE-BATCH, AS-STATE]
---

# Integrating the workspace interaction research (#35) and the standing-agent communication lessons (#36)

## Intent

The owner authorized review, remediation within the existing PRs' scope, repository-native checks, pushes to the existing PR branches, integration between them, marking them ready, and squash-merging [#35](https://github.com/luckgrid/agents/pull/35) and then [#36](https://github.com/luckgrid/agents/pull/36) into `main`, recording the results. #35 goes first because #36 cites record IDs and sources that #35 introduces and both add a line to the records index. After being told the review route was a same-family alternative rather than the Sol/high policy reviewer, the owner directed the session to carry out the merges. Installed pins, U16, guest runtime, Conduct/session cutover, the registry, skills, the Controller queue, AG1.1/AG1.2/P11/DL0 and Workstation #133 were out of scope.

## What was checked

Starting state (read 2026-12-01; refreshed through GitHub's REST API before each mutation): `main` at `7879714e1de6df42d46f60a468a5a433bb6faa8f` (#34); #35 branch `docs/agent-workspace-interaction-patterns-20261130` at `c98d827ad81833c2af3b3c05e6adc04127935cc7` (10 files, 676 additions, all under `wiki/records/`); #36 branch `docs/standing-agent-communication-pilot-20261201` at `6656906b7fe16f5c343ebf28d8ff70b54571b210` (original `3201957ac71ed3eb73ea6a92625066a2379d255b` plus the companion-pinning remediation; 2 files, 127 additions). Both branched from `7879714…`; the only shared path is `wiki/records/README.md`.

The review read the root README, the wiki README's writing standard, STATE, the records index and `.rumdl.toml`; every page of both packages; the earlier autonomous-workflow, Control/Record/Audit, Conduct/session and capability-evolution pages they build on; and a sample of the external sources (Herdr's socket API, CLI and automation pages and its 0.9.0 socket document, the upstream Herdr skill, uv's locking page, Kueue admission fair sharing, Linux PSI, AGENTS.md). The sampled sources support the claims as worded. Workstation is private and was not readable by the review session, so the Workstation PRs (#103, #112–#137) and the #36 companion record at `38ff279643ca584470c158e9842a62ce9169e930` are cited as the PRs' authors reported them, not re-verified.

## Decisions

- **#35 remediation (one finding):** the records-index entry described only the first round of the package. Commit `fd6a908e90af9d9efd4b811e7d770fade8682082` extends that one line to the Workbench alignment, operator handoff, workspace intelligence, resource-aware coordination and comprehension/scheduling pages. No record text changed.
- **#36 remediation (review notes):** commit `5dd93db095a2bd450687877ea18392385059e45c` labels section 2 as owner-reported and not inspected in the guest, says in the Resume row that resume is not task admission, and adds the predecessor record, AS-ADR-0003 and AS-ARCH-CONDUCT-SESSION-MIGRATION to `related`. No chronology or evidence changed.
- **#36 integration:** after #35's squash, `main` was merged into the #36 branch (a merge commit, no rebase or force-push). The index conflict was resolved as an ordered union, and #36's link text became the file name like every other entry. The pilot record itself is byte-identical to `5dd93db…`, and its `related` IDs for workspace intelligence and resource-aware coordination now resolve.
- **Not changed:** #36's numbered sections differ from the session section order. Earlier session records (#24's merge batch, the Conduct/session specs) set a precedent, so restructuring a reviewed record was not justified. Historical statements (for example "#35 … open drafts") stay as dated observations.
- **The guest named-ref condition** (#36 §8: guest named ref at `c98d827…`, object reportedly present, named sync unverified) is recorded as a condition on guest-local documentation qualification and later operator work. No Agents STATE, program, architecture page or ADR makes it a prerequisite for source merge, and the owner authorized this source merge. It is **not** satisfied by this integration: no guest sync, named-ref check, guest check, pin change or runtime admission happened.
- **Review route:** a fresh-context, read-only reviewer (self-reported Claude Opus 5.5, same family as the integration session, so not the owner's Sol/high reviewer policy) reviewed `fd6a908…` and the rehearsal `628ac027d61513c08d1229c2265d2189edad280a` (a local commit on a simulated #35 squash, never pushed): no blocking defects, PASS WITH NOTES for both. Three #36 notes were remediated (above); the rest are non-blocking or concern private facts. A second fresh read-only reviewer of the same kind reviewed the exact final #36 head `2d4fc46e204bf64b9eb01a873789786bc5585aca`: PASS WITH NOTES, no blocking finding (two optional wording notes, and the section order as an existing baseline). The Sol/high policy reviewer did not run.
- **Dated note on the named ref (2026-12-01):** #36 §8 names the guest ref at `c98d827…`. #35 then merged from `fd6a908…`, whose record pages are byte-identical to `c98d827…` (only the index line differs). The guest condition now applies to the merged `main` revision, not the earlier branch tip.

## Evidence

Run by the review session in detached worktrees, with rumdl 0.3.2 from PyPI in an isolated environment and Python 3.13:

| Candidate | Command | Exit | Output |
| --- | --- | --- | --- |
| `fd6a908…` (#35) | `scripts/check.sh` | 0 | `ok: 12 skills checked` |
| `fd6a908…` (#35) | `scripts/check.sh --self-test` | 0 | `ok: self-test, 54 cases as expected` |
| `fd6a908…` (#35) | `rumdl check wiki/` | 0 | `Success: No issues found in 66 files` |
| `fd6a908…` (#35) | `rumdl fmt --check wiki/` | 0 | `Success: No issues found in 66 files` |
| `fd6a908…` (#35) | `git diff --check 7879714… fd6a908…` | 0 | (none) |
| `fd6a908…` (#35) | wiki integrity script (front matter, IDs, `related`, links and anchors, H1, fences, conflict markers, private-data patterns, index completeness) | 0 | `errors: 0` |
| `6656906…` (#36 alone) | same integrity script | 1 | two `related` IDs from #35 do not resolve (expected before integration) |
| `e6b9d4d…` local rehearsal (never pushed) of #36 (`5dd93db…`) on a simulated #35 squash; same tree as `2d4fc46…` | the six checks above | 0 each | `ok: 12 skills checked`; `54 cases`; `No issues found in 67 files`; `errors: 0` |
| `2d4fc46…` (#36 final head) | the six checks above | 0 each | `ok: 12 skills checked`; `54 cases`; `No issues found in 67 files`; `errors: 0` |
| `1b6e00a…` (final `main`) | the six checks above (diff check against `7879714…`) | 0 each | `ok: 12 skills checked`; `54 cases`; `No issues found in 67 files`; `errors: 0` |

The same checks passed on the unchanged base `7879714…` (no baseline lint failures). Neither candidate changes `skills/`, `scripts/`, `crates/`, `Cargo.*`, `.rumdl.toml`, STATE or the program, so skill and validator behaviour is unchanged by construction. AG1.1 shell/native parity was not re-run; it stays a separate held lane.

Merge sequence: #35 then #36, both squash merges through the REST API with an exact head-SHA guard, after being marked ready for review. Each squash's tree equals its qualified head (`git diff` empty). The repository deletes merged branches automatically; the qualified heads stay reachable as `refs/pull/35/head` and `refs/pull/36/head`. No branch protection or status checks were configured.

| PR | Source head | Qualified head | Squash on `main` |
| --- | --- | --- | --- |
| #35 | `c98d827ad81833c2af3b3c05e6adc04127935cc7` | `fd6a908e90af9d9efd4b811e7d770fade8682082` | `3ee2720226521526a420f19cfe971b69770e2d68` (parent `7879714…`) |
| #36 | `6656906b7fe16f5c343ebf28d8ff70b54571b210` → `5dd93db095a2bd450687877ea18392385059e45c` | `2d4fc46e204bf64b9eb01a873789786bc5585aca` (merge of `5dd93db…` and `3ee2720…`) | `1b6e00a29f4051ee21358315c0f772133c4eca09` (parent `3ee2720…`) |

## What's next

- Guest: synchronize the named refs through the existing owner-controlled route and verify them before any guest-local documentation qualification or operator work that relies on these pages. Source merge does not imply sync, pin, install or admission. The installed pin stays `44f44ca2da5e44582689e54c906c43cc9e635e94`.
- The existing Agents workspace operator can take the report-only intake in the [operator handoff](2026-11-30-agent-workspace-interaction/operator-handoff.md) (A0/WI0) when the owner admits it. Nothing here dispatches it.
- STATE records the new tip `1b6e00a…` and issue #12's closure in the same PR as this record. The research packages are proposed and stay out of STATE's status tables, except for one merged-PR row.
- [Issue #12](https://github.com/luckgrid/agents/issues/12) was closed on 2026-12-01 with an evidence comment (fix through #24; its named self-test cases re-verified at `1b6e00a…`). No other Agents PRs or issues were open apart from this closeout's own PR.
