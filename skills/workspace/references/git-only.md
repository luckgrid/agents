# git-only

Do the workspace work with plain Git when the session doesn't run inside herdr. Git already owns refs, checkouts and worktree registration; only the attachments are missing. Nothing here needs herdr, and nothing here installs it.

## Which route

| Session | Reading | Changing |
| --- | --- | --- |
| `HERDR_ENV` is not `1`, or no `herdr` executable, whatever the variable says | Git only | Git only, by the steps below |
| Inside herdr, 0.9.5 or newer, query allowed | Both, reconciled | herdr |
| Inside herdr, but the version is too old, or a query is refused, fails or can't be read | Git only, report marked partial | **Stop.** Report the exact command and the reason |

The last row is the point of this table: a refusal inside herdr is an answer, not a missing tool. Never unset `HERDR_ENV` or use plain Git to get around it. Environment rules may narrow this further, for example by requiring herdr for every worktree. They win.

## What is not known

Without herdr nobody has told this session which panes, agents or other sessions use a checkout. Say "not known" for attachments, agents and activity, with the reason. Never write "none", "idle" or "unattached". Workspace IDs are `null`. If herdr may be running elsewhere on this machine, say that its attachments weren't read.

## Steps by skill

`<clone>` is the main checkout, confirmed by `git worktree list --porcelain`: its first entry is the main worktree. All rules of the base skill and of the named reference still apply. Only the commands differ. Quote every actual path.

**`workspace-open` `open`.** There is no attachment to find or create. Confirm the clone, resolve the base branch and its tip, and report. That is the whole result, not a failure.

**`workspace-status` `survey`.** Take the Git observations, the comparison and the grouping. Record the herdr source as `unavailable` or `not_queried`, with the reason, and set `partial`.

**`workspace-worktree` `create`.** After the same preflight:

```bash
git -C <clone> worktree add -b <branch> <destination> <base>
```

The destination comes from the environment's worktree root or the owner's word, and must not exist yet. **Root not known, but the job says create:** name the folder you would take and ask. If nobody can answer, take a free folder beside the clone and say so in the report. Adopting, moving and cleaning up still stop at an unknown root. Then check it: `git -C <destination> status -sb`, and its `HEAD` equals the recorded base tip. **A refused create can still leave the new branch behind.** Look for it, report it, and continue through `open` with a free destination. Don't delete or reset it.

**`workspace-worktree` `open`.** A registered checkout that exists is already open: verify path and branch, and use it. For an existing **local** branch without a checkout (confirm `refs/heads/<branch>` first: with a name that exists only on the remote, Git quietly creates a local branch):

```bash
git -C <clone> worktree add <destination> <branch>
```

A registered path that is gone (`prunable`) is a finding. Don't prune or recreate it to make the step succeed.

**`workspace-worktree` `adopt`.** Nothing to adopt: a plain registered worktree is complete here. Move one only when the move itself was approved, with `git -C <clone> worktree move <old path> <destination>`.

**`workspace-worktree` `remove`.** Every check in `remove` applies. A job that names the worktree allows the removal, not skipping this look. herdr can't tell you who works there, so read the processes:

```bash
lsof +D <path>
ls -l /proc/[0-9]*/cwd 2>/dev/null | grep -F -- <path>   # no lsof: working folders of your own processes
```

Both show only processes this account may see. If a process is there, stop. If neither can be read, it is still not known: get the word of whoever may give it that nobody uses the checkout, or stop. Then look for what Git won't warn about:

```bash
git -C <path> status --porcelain --ignored
git -C <clone> worktree remove <path>
```

**`git worktree remove` deletes ignored files without a word.** Every `!!` line has to be preserved or given up by name first, and the report names it before the removal, not after. Keep a rescued file outside the clone: the same ignore rule hides it there, and `git clean -xdf` deletes it. It refuses for changed and untracked files: then stop, and never add `--force`. The branch stays, as with herdr.

**`workspace-maintain` `sweep`.** Findings come from the Git-only survey. "No attachment" is not a finding here. Fixes follow the steps above.

## Changing over later

Worktrees made this way are ordinary linked worktrees. Inside herdr they can be opened or adopted later, and nothing has to be made again.
