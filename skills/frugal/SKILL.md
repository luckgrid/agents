---
name: frugal
description: >
  Spend tokens on the work, not on ceremony: short answers with every fact
  kept, the smallest complete change, bounded tool output, search before
  reading, entry pages that hold only the current position, skills with a
  short core under a size budget, and bounded handoff packets carried by
  commits and PRs. Use when writing, reviewing or slimming any of these, or
  when measuring a token-saving change or tool.
license: Apache-2.0
compatibility: Optional tools, used only when already installed - rg, rtk, qmd, agents-check (this repository's crate).
---

# frugal

Tokens go to implementation and planning. Everything else (reading, output,
records, handoffs) gets the smallest form that loses no substance. Lean on
standard tools (git, Conventional Commits, PR descriptions, `rg`, the harness's
own progressive disclosure) before writing a custom method on top of them.

## Hard rules

- **Never cut substance.** Facts, code, commands, paths, SHAs, error text and
  check output stay exact. Trimming wording is allowed; dropping a condition,
  limit or caveat is not.
- **Never cut safety.** Validation at trust boundaries, error handling that
  prevents data loss, security, accessibility and approval gates stay, whatever
  they cost.
- **Durable text stays full prose.** Commit messages, PR descriptions, docs,
  decisions and records are written for readers who weren't there; terse chat
  style is for replies only.
- **Current position, not history.** Entry pages (README, STATE, the roadmap)
  say where things stand now, open gates and holds included. History lives in
  git and is linked, not copied.
- **Link, don't copy, unless retention requires it.** Evidence, check output
  and other records are cited by locator (commit, PR, file at a SHA). Git and
  PRs carry the narrative; they don't replace receipts, run history or private
  evidence that an environment requires, and a required copy is kept before a
  link can expire.
- **Tools only when installed.** rtk, qmd and similar tools are used if present
  and never installed by this skill; admitting one to an environment is that
  environment's decision. Without them, the same rule holds with standard
  commands.
- **No savings claims without a measurement.** Say what was measured, how, and
  on what; otherwise make no claim. See `measure`.
- **Environment rules win where more specific.** An environment or project may
  narrow these rules (a lower budget, a stricter packet, its own decision and
  publication conventions); it may not relax the hard rules.

## Budgets

Size limits are checked, not remembered. In this repository they live in
`budgets.toml` and run with `agents-check --budget`; another repository may
point the same check at its own file. Defaults: `SKILL.md` warns over 6 KiB
and fails over 8 KiB; each reference warns over 8 KiB and fails over 12 KiB;
STATE warns over 6 KiB and fails over 8 KiB. Without the tool, `wc -c` gives the
same bytes. See `skills` and `records`.

## Modes

| Mode | Reference | Use |
| --- | --- | --- |
| `output` | [output](references/output.md) | Replies and summaries: answer first, every fact kept |
| `code` | [code](references/code.md) | The smallest complete change, and what is never cut |
| `tool-output` | [tool-output](references/tool-output.md) | Quiet, bounded command output; full output to a file on failure |
| `context` | [context](references/context.md) | Search before reading; ranges, not whole files |
| `records` | [records](references/records.md) | Entry pages, archives, when a record is worth writing |
| `skills` | [skills](references/skills.md) | Short core, references on demand, the size budget |
| `handoff` | [handoff](references/handoff.md) | The bounded packet: mission, refs, checks, next action |
| `measure` | [measure](references/measure.md) | Measuring a token-saving change or tool before claiming it |
