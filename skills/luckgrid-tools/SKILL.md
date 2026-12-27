---
name: luckgrid-tools
description: >
  Add, change or review a package or crate in the LuckGrid tools monorepo
  (crates/, packages/, docs/catalog.md, moon.yml): conventions that decide
  acceptance, the branch/worktree and draft-PR routine, moving a working script
  in, operating packages/relay, Bash media and signature checks, provisioning
  sticks and review claims. Use for any work that ends in a pull request to
  luckgrid/tools.
license: Apache-2.0
compatibility: Git and an authenticated GitHub CLI (gh). Python 3.11+ standard library for packages. Optional, only if already installed - moon, rumdl, shellcheck, podman, qemu, systemd-analyze. Nothing is installed by this skill.
---

# luckgrid-tools

Work in the `luckgrid/tools` monorepo: a new package, a fix inside
`packages/*` or `crates/*`, reviewing a pull request there, or deciding whether
an idea belongs in that repository at all. The repository is private; the
conventions below are enforced by review rather than by CI.

## The repository in one screen

    crates/     Rust packages (board-snapshot, markdown-index, peripheral-plan,
                state-archive, workspace-utils)
    packages/   non-crate packages (relay, landing-gate, host-bootstrap,
                provisioning-media, workspace-utils) - Python/bash, one file each
    docs/       catalog.md (the discovery surface) + contracts/ (work-model,
                events, artifacts, retention, tracker-adapter, cloud-adapter)
    wiki/       conventions.md, lineage.md, seeds/, records/
    moon.yml    one check task; scripts/check.sh runs it
    sha256 object format, pinned toolchain in rust-toolchain.toml / .prototools

Clone it under the workspace root your environment reserves for repositories,
so any path-scoped Git identity your setup applies takes effect. Where there is
no SSH key for the organization, an HTTPS clone with the `gh` credential helper
works.

## Hard rules

From `wiki/conventions.md`; review enforces them:

- **Record the motivating symptom, evidence, inputs, outputs, safety boundary
  and verification criteria before building.** A package with no seed or catalog
  row is invisible.
- Read-only by default; never escalate privileges or change system state
  implicitly. Escalation belongs to a separately authorized workflow.
- Each tool must be independently useful. No shared framework, installer,
  registry or packaging convention without a concrete consumer.
- No private data in the tree: no real transcripts, vault notes, hostnames,
  addresses, account names, tokens or serial numbers. Examples and tests use
  made-up text, built inside the test where a scanner might flag it.
- Use the house vocabulary: work references are `owner/repo#N`, a tracker key
  like `ABC-12`, or an intent id — never a session name. Exit 0 success, 2
  input/store error (nothing written), and say which checks did not run rather
  than installing tools.
- **Draft pull request only, never merge.** Fix a review on the same branch,
  still draft; the owner decides when it is ready and when it merges.
- The physical and password steps are the owner's; a script stops and hands
  them a tick-list. The harness's unconditional blocklist is not bypassed.
- Never install a missing tool (`moon`, `rumdl`, QEMU, …). Run what is
  available and list the checks that did not run.

## Procedure in brief

1. Read `README.md`, `wiki/conventions.md`, `packages/README.md`,
   `docs/catalog.md` and the nearest package you will resemble.
2. One job, one branch; a separate worktree when another branch is in flight.
3. Build `packages/<name>/` with code, `README.md`, `tests/`, examples when the
   format is the point. Python 3.11+, stdlib only, no model calls, no network in
   tests; Bash `check|plan` verbs change nothing without `--apply`.
4. Wire in one row in `docs/catalog.md`, the test suite in `moon.yml`, and run
   the neighbour's suite too.
5. Read your own staged diff for private details before committing.
6. Open a draft PR (`gh pr create --draft --base main --head feat/<name>
   --title "feat(<area>): <what>" --body-file <file outside the repo>`), body
   headings Summary, Changes, Verification, Not done, Refs, ending with
   `Next: review at <first 7 of the commit>`.
7. Fix review points in place with the test that would have caught each, or say
   why you disagree; reply as one comment ending `Next: review at <new sha>`.

Details, body shape and the review loop are in `package`.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `package` | [package](references/package.md) | Contributing a package: read first, branch/worktree, build, wire in, draft PR, review in place, moving a working script in |
| `relay` | [relay](references/relay.md) | Operating `packages/relay`: `RELAY_HOME`, global `--json`, capture, answers, closing rules |
| `media` | [media](references/media.md) | Bash image/media step scripts: plan/apply contract, pure refusal functions, disk guards, terminal tests, Bash traps, Fedora/container runs |
| `signatures` | [signatures](references/signatures.md) | `gpgv` keybox traps, clearsigned checksum forms, confirming the key that signed |
| `server-sticks` | [server-sticks](references/server-sticks.md) | What the provisioning-media kit does and does not do, the two-stick rule, the publish gate |
| `review` | [review](references/review.md) | Verification traps: delegated greens, failing local trials, red CI that is an account problem, reviewer claims, ambient store overrides |

A reference is read on demand. If a referenced skill such as
`qemu-vm-test-bench` is not installed, follow the fallback named beside it in
the reference and say what could not be simulated.
