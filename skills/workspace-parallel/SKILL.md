---
name: workspace-parallel
description: >
  Keep every change on a branch in its own linked worktree off the trunk, so
  parallel hands cannot overwrite each other and every change has a diff to
  review. Use when a second session, worker or person could touch the same
  tree, when a change must be reviewed before it lands, or when initialising a
  tree that is edited but not versioned.
license: Apache-2.0
compatibility: Git and a shell. Optional herdr for a worktree-manager environment; the plain Commands section applies everywhere.
---

# worktree-per-job

## The model

A tree is either **the one that runs** or **a branch being prepared**. The trunk (`main`, or `develop`
when the repository keeps one) is the latest working state and is never where a change is written. A
change is made on a branch in a linked worktree, reviewed as a diff, merged, and the worktree retired.

- One worktree per job, **one writer per worktree**. Two worktrees of one repository are fine; two
  hands in one worktree is the fault this skill prevents.
- A worktree may be a full copy of the tree, so a trial is cheap: try it there, throw the branch away.
- The runner or the conductor commits; a worker changes files and reports the diff.
- When the repository holds a frozen copy that the machine executes (a pinned `live/` copy, an installed
  binary), the merge alone changes nothing that runs: freeze the new commit, repoint the launcher, and
  say so in the same breath.

## Commands

```sh
cd <repo>
git switch main && git pull --ff-only            # skip the pull for a local-only repository
git worktree add ../.worktrees/<repo>/<job> -b <job>/<slug>
# write only inside that folder
git -C ../.worktrees/<repo>/<job> status --short  # what changed
git -C ../.worktrees/<repo>/<job> diff            # the review reads this
git -C <repo> merge --no-ff <job>/<slug>
git -C <repo> worktree remove ../.worktrees/<repo>/<job>
git -C <repo> branch -d <job>/<slug>
```

Pick the base deliberately: `git branch -a` first. `develop` if the repository keeps one, else `main`.
Never invent a second long-lived branch for one job, and never branch from another job's branch unless
that job is merged.

## A tree that holds state or secrets

Some trees are edited constantly and not versioned at all — a harness's own skills and plugins, for
example. Version them **before** a second hand arrives, with a whitelist rather than `git add -A`:

```gitignore
/*                 # everything is state, secrets or a nested checkout...
!/.gitignore
!/skills/          # ...except the two trees that are content
!/plugins/
__pycache__/
# a folder that is its own checkout must be named here, or it lands as a gitlink
<checkout-a>/
<checkout-b>/
```

Then check before the first commit:

```sh
git diff --cached --name-only | wc -l        # a sane count, not the whole directory
git diff --cached -U0 | grep -nE 'sk-[A-Za-z0-9]{20,}|ghp_[A-Za-z0-9]{20,}|BEGIN .*PRIVATE KEY'
```

A local record needs no remote; publishing is a separate decision with its own review.

## What the diff buys

Without it, two hands in one hour leave no trace: one session's edit overwrites another's at the same
minute, a file one session is mid-way through using is deleted by another, and nothing records what was
lost. With a branch each, the second hand gets a conflict to resolve, or a merge to read — and the
reviewer sees exactly one change at a time.

## Pitfalls

- **A directory with its own `.git` stages as a gitlink, not as files.** `.gitignore` does not remove it
  once it is in the index; `git rm --cached <path>`, commit, and keep it ignored afterwards.
- **`git branch -d` refusing is the check working**: it means the branch was never merged. Use `-D` only
  for a branch you made and abandoned, never one holding someone's work.
- **`git worktree remove` refuses uncommitted work** — commit to the branch first, then remove.
- **Never `--force`, never a direct push to the trunk.** A worktree that will not open is a repository
  fact to report, not an obstacle to force past.
- **A branch merged while a worker is still in its worktree** leaves the worker on a stale copy; tell it
  to stop, or wait for it to report before merging.
- **A worktree is not a backup.** Removing it removes the folder; the branch is what survives.
