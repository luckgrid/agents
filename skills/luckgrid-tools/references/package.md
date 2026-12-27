# Contributing a package to the tools monorepo

Depth for the `package` mode: read before writing, branch, build, wire in, open
the draft pull request, and work a review in place. The rules that decide
acceptance are in the router.

## Read before writing

Read `README.md`, `wiki/conventions.md`, `packages/README.md`, `docs/catalog.md`
and the nearest package you will resemble. Copy that package's shape, not a new
one. A package with no seed, no catalog row and no consumer reads as "why does
this exist".

## Branch and worktree

- One job, one branch: `git switch -c feat/<name>` when the clone is free.
- If another branch of yours is already in flight in that clone, add a separate
  worktree so the two cannot mix:
  `git worktree add ../tools-<job> -b feat/<job> origin/main`.
- One writer on a branch at a time. Push by explicit refspec from the worktree:
  `git push origin HEAD:refs/heads/feat/<name>`. Remove the worktree once the
  branch is merged.

## Build the package

- Layout: `packages/<name>/` with `<name>.py` (or `.sh`), `README.md`,
  `tests/`, and `examples/` when the format is the point.
- Python 3.11+, standard library only, no model calls, no network in tests.
- Bash gets the same treatment: `check|plan` verbs that change nothing without
  `--apply`.
- Exit 0 on success, 2 on input or store error (nothing written), and make a
  refusal name what to do next.
- No private data in the tree: no real transcripts, vault notes, hostnames,
  addresses, account names, tokens or serial numbers. Examples and tests use
  made-up text, built inside the test where a scanner might flag it.

## Wire it in

- One row in `docs/catalog.md` (scope plus status: `Prototype`,
  `Bootstrap candidate`, `Proof`, …).
- Add the new test suite to the check task in `moon.yml`, next to the existing
  ones.
- Run the neighbour's suite too — `python3 -m unittest discover -s
  packages/relay/tests` (35 tests) is the baseline that proves you did not break
  the repository.

## Read your own diff before committing

Run `git diff --cached` and grep for local home paths, hostnames, emails and
long tokens. Nothing from the list of private data above may pass review.

## Draft pull request only, never merge

```sh
gh pr create --draft --base main --head feat/<name> \
  --title "feat(<area>): <what>" --body-file <file outside the repo>
```

- Body headings: **Summary**, **Changes**, **Verification**, **Not done**,
  **Refs**. Verification lists the exact commands and their results.
- End with `Next: review at <first 7 of the commit>`.
- `gh pr create` sometimes insists on `--head` even after a successful push —
  pass it rather than re-pushing.

## Fix a review in place

Work on the same branch, still draft. Read the review with
`gh pr view <n> --comments`, then go point by point: fix it and add the test
that would have caught it, or reply why you disagree and leave it. Reply as one
comment: what changed per point, what did not and why, then `Next: review at
<new sha>`. Never force-push over a review and never undraft on your own
initiative — the owner decides when a draft becomes a pull request. Merging is
the owner's call too: when told to merge without waiting on CI (an account-level
runner problem, for instance), merge on the conditions you can establish — a
review on another plan, the suites run here, one revert to undo — and write into
the pull request and the record which check did not run and why.

## Moving an existing working script into a package

When code already runs on one host and the goal is "the version in use is a
commit on main", the move is mechanical and the tests are the proof:

1. Copy the programs **byte-identical** (`cmp -s` each one against the original
   and say so); do not reformat, rename or "tidy" on the way in. Only imports
   and path expressions may change.
2. Move the tests with **only their import and path preamble touched**:
   `sys.path.insert(0, str(Path(__file__).resolve().parents[1]))` then
   `import <module>  # noqa: E402`, and
   `Path(__file__).resolve().parents[1] / "x.py"` where `with_name("x.py")` was.
   No assertion, fixture or name changes; the count must be the same before and
   after, and `diff` of old against new should show nothing but those lines.
3. One appended clause in `moon.yml`'s check and one row in `docs/catalog.md`,
   in the neighbours' shape — nothing else outside `packages/<name>/`.
4. Run the whole check line by hand (`moon` may be absent) and paste each
   suite's tail; if `rumdl` is missing the Markdown check did not run, so say
   that rather than reporting a pass.
5. After the merge, **make the host run from that commit**:
   `git archive <merge sha> | tar -x -C <live dir>/tools-<7 of the sha>`,
   repoint the launcher's comment and its `exec` path, add a launcher only for
   a command the owner will actually type, and prove each one from the frozen
   copy (a `--version`, a `status`, a real listing). Leave the previous live
   copy exactly where it is — nothing is deleted — and check that the host's
   own house check gained no fault.

## Pitfalls for this mode

- **Set the store path explicitly when a tool has a live default.** If a
  package gains a `*_HOME`-style variable whose default is the owner's live
  store, pass it in every command and print it first.
- **`relay` is already taken.** It means intent/brief/context records across
  providers and explicitly holds no leases or authorization. A delivery/queue
  tool needs its own name (`dispatch`, `intake`, …). Check `docs/catalog.md`
  and `wiki/seeds/` before naming anything.
- **Ship the consumer.** If a package has no consumer, put the consumer (an
  adapter between two packages, a caller) in the same PR, or say plainly in the
  body that it is a prototype awaiting one.
