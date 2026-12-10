# handoff

A handoff packet tells the next actor what to do and where the evidence is,
in as little as it takes to act safely. By default it travels in the commit
message body or the PR description. The packet sets the bounded form; where an
environment's handoff skill names where notes are published, which fields are
required or which evidence must be retained, those rules win (see the last
section).

## The packet

```text
Mission: <the goal and what counts as done, one or two sentences>
Refs:
- <repository> <branch> @ <full candidate SHA>
- Base: <base ref> @ <full SHA>; target: <integration branch>
- <PR, issue, thread or record locators the next actor needs>
Checks:
- <command or gate> -> <result> @ <the full SHA it covered>
- Not checked: <what wasn't run, and why>
Next: <the single next action, and who takes it>
```

Add these lines only when they hold something:

- `Open:` unresolved findings or questions, each with its locator.
- `Recovery:` an interrupted operation's state and what not to retry blindly.
- `Provenance:` who produced the work or the checks (role, harness, model,
  reviewer), when a review or the environment needs to judge it.
- `Evidence:` locators of retained receipts or run history the environment
  requires; durable copies, not links that can expire.

## Limits

- At most about 40 lines or 2 KiB. Over that, link out instead of adding text.
  The limit never drops a field the environment requires.
- Facts by locator: commits by full object ID (40 hex for SHA-1 or 64 hex for
  SHA-256, according to the repository's object format), PRs by number, files
  at that revision. Record the format when crossing repositories; a short ID
  is display only. This does not widen an installed publication route's
  accepted inputs. No absolute machine-specific paths (use `~/…` where the
  environment allows home-relative locators), hostnames or live pane and
  session IDs.
- Checks name the full revision they covered. A check on an older SHA is
  reported as stale, not passed.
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

## With `workspace-handoff` and environment rules

When `workspace-handoff` is installed, every field it requires, its durable
evidence field, its publication rules and its fallback stay in force; this
packet is only the bounded form they are written in. The same holds for an
environment's publication skill (in Workbench, `workbench-handoff`). Until an
environment admits a different relay, keep its installed handoff path. If
neither is installed, this packet is the whole note.
