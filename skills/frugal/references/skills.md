# skills

A skill is paid for in three layers. Keep each one as small as its job allows.

| Layer | Loaded | Keep it |
| --- | --- | --- |
| `name` and `description` | At startup, for every installed skill, every session | One or two sentences: what it does and when to use it. Warn over 640 bytes; the specification's limit is 1024 characters |
| `SKILL.md` body | Whenever the skill is used | A router: hard rules, the mode table, one-line fallbacks. Warn over 6 KiB, fail over 8 KiB |
| `references/*.md` | Only when a task needs that mode | One mode or workflow per file. Warn over 8 KiB, fail over 12 KiB |

## Core

The `SKILL.md` body must be enough on its own for the hard rules, because a
harness may load it without any reference. Everything else (procedures,
examples, edge cases, background) moves to a reference named for its mode.

Signs that the core is too big:

- a procedure longer than a few lines;
- an example or template;
- rules that only apply in one mode;
- background or rationale. Rationale belongs in the module's record or
  `CREDITS.md`, not in what loads every time.

## References

- One file per mode, flat, linked from the mode table.
- Load another reference by mode name, not by restating it.
- A reference over budget is two modes, or holds a template that could be
  generated or linked.

## Composition

A namespaced skill loads its base skill by name. Don't copy the base's rules
into it; name the base skill and give a one-line fallback for when it isn't
installed.

## Checking

Run `agents-check --budget` from the repository root. It reads `budgets.toml`,
reports every entry page and every skill over its warning, and fails on any
file over its hard limit. Another repository can run the same check with its
own budget file (`--budget-file <path>`, paths relative to that file). Without
the tool, `wc -c skills/*/SKILL.md skills/*/references/*.md` gives the same
bytes to compare by hand.

A budget may be lowered by an environment or project. Raising one is an owner
decision, recorded with the reason.
