# workspace-parallel

**Status:** portable skill; the rule, its commands and its failure modes. No local paths, no harness
specifics.

A tree is either the one that runs or a branch being prepared. Every change is made on a branch in its
own linked worktree off the trunk, reviewed as a diff, merged, and the worktree retired — so parallel
sessions, workers and people cannot overwrite each other, and every change has something to review.

## What it gives a fleet of agents

- one job, one branch, one worktree, one writer;
- a diff to review, which is the only honest way to see what a second hand changed;
- a cheap way to try something without touching what runs;
- a tree that holds state or secrets versioned safely, with a whitelist instead of `git add -A`.

## Files

| File | What it is |
| --- | --- |
| `SKILL.md` | the model, the commands, the stateful-tree recipe, the pitfalls |
