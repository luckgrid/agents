# tool-output

Command output is context you pay for. Ask for what you need, bounded, and
keep the full text only where it can be found again without rerunning.

## Defaults

| Need | Ask for |
| --- | --- |
| What changed | `git status --short`, `git diff --stat`, then `git diff -- <path>` for the files that matter |
| History | `git log --oneline -n 20`, `git log --format='%h %s' <range>` |
| A build or test result | The tool's quiet or summary mode (`-q`, `--quiet`, `--summary`), then only the failures |
| A long listing | `head -n 40` or `tail -n 40`, or a count first (`wc -l`) |
| A search | `rg -n --max-count 5 <pattern> <path>`; `rg -l` when only file names are needed |
| Structured data | `jq` or the tool's own query flag to pick fields, not the whole document |

## On failure

1. Save the full output to a file the first time (`<command> > run.log 2>&1`),
   then read the relevant range from it (`rg -n error run.log`, `tail -n 60
   run.log`).
2. Never rerun a slow command just to see more of its output.
3. Quote the exact failing lines in the reply or handoff; link the log file if
   it must survive the session.

## Never hide what a gate needs

A filter must not drop the line that decides a check: the failure count, the
first error, the exit status, a warning the gate treats as fatal. When in
doubt, keep the summary and the first failure verbatim.

## rtk, when installed

rtk is a command proxy that filters and compresses common command output.
Use it only when it is already installed and admitted by the environment:

- Confirm it is the right tool first (`rtk gain` runs; another unrelated crate
  shares the name).
- Prefer its filtered form of a command over hand-written `head`/`tail`
  pipelines.
- If a filtered result looks incomplete, rerun the plain command into a file
  and read from that.
- Its savings figures are byte-based estimates of command output only; don't
  report them as total token savings.

Without rtk, the defaults above are the method.
