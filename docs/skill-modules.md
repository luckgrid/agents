# Skill modules

A module is a self-contained folder `skills/<name>/`. Its human entry point is `README.md`; its machine-discoverable router remains `SKILL.md`.

## Shape

- `README.md`: short purpose, link to the router and a Credits section with provenance (repository, revision, licence and ideas learned).
- `SKILL.md`: YAML `name` equal to the folder name; `description` describes when to use it (at most 1024 characters). Include trigger, inputs, outputs, hard rules, failures and mode table where references exist.
- `references/`: flat Markdown files, read on demand; each linked from the router and named for its mode.
- Fixtures: prove normal and failure behavior as appropriate. Do not ship private data.

## Rules

- Write in original words; credit ideas, not copied upstream text. A required tool is declared in `compatibility`; check availability and never install it as a side effect.
- Names are `<namespace>` or `<namespace>-<name>`, in full words, with one owning repository per namespace. Register a new namespace with its first actual skill using the [registry](namespaces.md).
- Invocation is `<prefix><skill> [<mode>] [args]` (Codex uses `$`; Claude Code and Cursor use `/`). The mode table's first cell is the literal mode word in backticks.
- Rules only tighten downward: public methods, environment rules, then project rules. Skills cannot override harness instructions, permissions or sandbox enforcement.
- Reference another module by skill and mode name, with a one-line fallback. Stop if a required prerequisite or rule is unavailable.
- Record durable decisions, research and incidents as appropriate; routine changes use commits and PR descriptions. Preserve required environment evidence separately.

## Checks

Run `python3 scripts/namespaces.py` to verify all generated registry projections. Edit `namespaces.json` and use `--write` to regenerate them. Existing reserved names are preserved; adding a new namespace needs its first skill and owning repository.

Run `scripts/check.sh` and `scripts/check.sh --self-test` with Python 3.9+. For the native checker, run `cargo test --locked -p agents-check`, `cargo run --locked -q -p agents-check -- --self-test`, `scripts/ag1-compare.sh` after the locked build, and `cargo run --locked -q -p agents-check -- --budget`. See the [validator](../crates/agents-check/README.md) and [budgets](../budgets.toml).

Every validated skill folder requires `README.md`, including explicit external folders. The coordinated source migration has no legacy acceptance in the new validator. Keep old validator and installed pins unchanged until all consumer candidates and the installer are qualified together. Only skill directories belong directly under `skills/`; its index lives in [docs](skills.md).

No check proves semantic correctness, runtime admission or authorization. The public disclosure rule in the [repository README](../README.md#no-secrets) applies throughout.

## Coordinated cutover

The owner selected immediate coordinated source migration on 2026-12-11. External owners must migrate their skill entrypoints and qualify the strict validator against their exact heads before the source cutover is accepted. Do not use a temporary legacy bypass, change installed pins or install skills as part of the source migration. The installer must accept the directory-only skill root and preserve ownership and rollback checks.
