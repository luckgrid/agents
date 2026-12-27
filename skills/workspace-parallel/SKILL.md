---
name: workspace-parallel
description: >
  The rule that lets several hands work one tree: the trunk is what runs and is
  never where a change is written; each job gets a branch in its own linked
  worktree, one writer, a diff to review, then a merge and the worktree retired.
  Use when a second session, worker or person could touch the same tree, or when
  a tree that is edited constantly has no version control yet.
license: Apache-2.0
compatibility: Git and a shell. The commands belong to the workspace skills; this module states the policy that ties them, and the recipe for versioning a stateful tree.
---

# workspace-parallel

Load the `workspace` skill first for the model, environment policy and hard rules.
**This module adds one policy and one recipe; it does not re-teach the commands.** For the mechanics of
creating, opening, adopting and retiring a worktree — under whatever manager the environment uses — load the
`workspace-worktree` skill; to resolve a clone first, load `workspace-open`.

## The policy

A tree is either **what runs** or **a change being prepared**. The trunk (`main`, or `develop` when the
repository keeps one) is what runs, and no change is written there directly.

1. **One job, one branch, one worktree, one writer.** Several worktrees of one repository are fine;
   two hands in one worktree is the fault this policy prevents.
2. **The conductor merges; a worker never does.** A worker changes files in its worktree and reports the
   diff. Whoever holds the role that may land work reviews that diff and merges it — locally when the
   tree is local, by pull request when it is published.
3. **What runs is separate from what was merged.** A tree that also feeds a frozen copy (a pinned
   `live/` directory, an installed binary, a loaded plugin) is not updated by a merge: the copy is
   refreshed, the launcher repointed, and both said in the same breath.
4. **A repository without version control gets it before a second hand arrives.** See the recipe below.
5. **Nothing is forced.** No `--force`, no `worktree remove` that could take another hand's work, no
   deleting a branch that was never merged. A branch that refuses to be deleted is the check working —
   it also refuses for reasons other than "not merged" (still checked out, `HEAD` moved, a squash merge),
   so read the message rather than reaching for `-D`.

## The diff is the point

Without it, two hands in one hour leave no trace: one session's edit overwrites another's in the same
minute; a file one session is mid-way through using is removed by another; nothing records what was
lost. With a branch each, the second hand gets a conflict to resolve or a merge to read, and a reviewer
sees exactly one change at a time.

## Recipe: versioning a tree that holds state

Some trees are edited constantly and versioned never — a harness's own skills and plugins being the
common case. Version them with a **whitelist**, never `git add -A`, because the same directory usually
holds secrets, session databases and nested checkouts:

```gitignore
/*                 # everything is state, secrets or a nested checkout...
!/.gitignore
!/<content-dir>/   # ...except the trees that are content
!/<other-content-dir>/
__pycache__/
```

Check before the first commit:

```sh
git diff --cached --name-only | wc -l   # a sane count, not the whole directory
git diff --cached -U0 | grep -nE 'sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,}|BEGIN .*PRIVATE KEY'
```

A local record needs no remote; publishing is a separate decision with its own review. A directory that
is itself a checkout stages as a gitlink rather than as files — name it in the ignore file, and if it is
already in the index, `git rm --cached <path>` and commit. Ignoring it alone does not unstage it.

## Pitfalls

- **`worktree remove` refuses uncommitted *and* untracked files, and deletes ignored files without
  asking.** Commit to the branch, look for ignored leftovers you care about, then remove.
- **A branch merged while a worker is still in its worktree** leaves that worker on a stale copy; tell it
  to stop, or wait for it to report, before merging.
- **A worktree is a checkout sharing the object store, not a copy of the repository** — cheap to make,
  and not a backup. Removing it removes the folder; the branch is what survives.
- **A local merge into the trunk is still a trunk write.** It is allowed for the role that lands work,
  and never for a worker.
