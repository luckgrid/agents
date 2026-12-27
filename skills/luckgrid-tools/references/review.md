# Reviewing and verifying claims

Pitfalls that decide whether a change in the tools monorepo is judged proven or
merely reported as proven. They apply to a builder's own work as much as to a
reviewer's.

- **A delegated builder's green is a claim, not evidence.** Re-run both suites
  and read the full diff yourself before committing: a builder that hits its
  budget mid-report can still have left a complete tree, and only your own run
  says it passes.
- **Run the brief's local trial even when it will fail, and report the
  mismatch.** A package can pass its own suite while the real artifact it must
  consume has a different shape (a prototype writing different frontmatter than
  the tool parses). Run it against the real thing, quote the refusal, and put
  it under **Not done** — fixtures must never be presented as a trial.
- **A red CI run is not (always) a code failure.** Read the annotation before
  chasing logs: `gh run view <id>` (or the check's details) naming a payment,
  spending limit or disabled runner means the workflow never started. Report it
  as an account problem in the pull request body with the exact annotation;
  "fixing" code to satisfy a runner that did not run wastes the session.
- **A reviewer's findings are claims too.** A review written by another model
  (a cloud session, a peer harness) is a hypothesis: reproduce each point
  against the tree before editing, and say which ones did not reproduce instead
  of silently dropping them.
- **`moon` and `rumdl` may be missing on a host; the briefs forbid installing
  them.** Run what is available (`python3 -m unittest`, `shellcheck`,
  `systemd-analyze`) and list the checks that did not run in the pull request
  body.
- **A suite that only redirects HOME is not isolated.** A package may patch
  HOME but honour an ambient `*_STATE` / `*_VAULT` variable it documents as a
  host override: run its tests with either set and it can overwrite that queue
  with broken content, leave it unreadable and write fixture notes into the
  vault. Unset both before any suite run, and check a new package's tests for
  every environment variable its store honours, not just HOME.
- **The tests are the reviewable artifact.** A package whose suite uses a
  temporary HOME, a stub boundary and made-up text gets reviewed in minutes;
  one that reaches the real store does not.
- **Verify an external format against the real artifact before believing the
  fixtures.** Recipe and the format-specific traps are in
  [signatures](signatures.md).
