# handoff

A handoff packet tells the next actor what to do and where the evidence is,
in as little as it takes to act safely. It travels in the commit message body
or the PR description, not in a separate file.

## The packet

```text
Mission: <the goal and what counts as done, one or two sentences>
Refs:
- <repository> <branch> @ <full commit SHA>
- <PR, issue, thread or record locators the next actor needs>
Checks:
- <command or gate> -> <result> @ <the exact SHA it covered>
- Not checked: <what wasn't run, and why>
Next: <the single next action, and who takes it>
```

Add these lines only when they hold something:

- `Open:` unresolved findings or questions, each with its locator.
- `Recovery:` an interrupted operation's state and what not to retry blindly.

## Limits

- At most about 40 lines or 2 KiB. Over that, link out instead of adding text.
- Facts by locator: commits by full SHA, PRs by number, files at a SHA. Never
  machine-specific paths, hostnames or live pane and session IDs.
- Checks name the revision they covered. A check on an older SHA is reported
  as stale, not passed.
- No narrative of the session. The diff, the commits and the PR thread already
  hold it.

## Where it goes

| Carrier | How |
| --- | --- |
| Commit | Subject in Conventional Commits form; the packet as the body; trailers last (for example `Goal: <slug>`) |
| PR description | Summary first, then the packet; update it in place as the work moves rather than appending |
| A thread or tracker item | A link to the PR or commit, plus the `Next:` line |

## Receiving

Before acting, check that the refs still resolve and the branch tip still
equals the packet's SHA. If anything moved, the checks are stale: re-run them
or report and stop. A packet never authorizes more than its environment's rules
already allow.

## With `workspace-handoff`

When `workspace-handoff` is installed, its notes use this packet as their
bounded form and add the workspace fields it requires. If it isn't installed,
this packet is the whole note.
