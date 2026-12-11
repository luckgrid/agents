# agents-check (AG1.1)

CLI-compatible skill-module validator. Default engine is the **native Rust**
port of `docs/baseline-check.py` (extracted from `scripts/check.sh`).
`--engine baseline` still runs the embedded Python body for comparison.

`scripts/check.sh` remains the production baseline until independent parity
review and cutover.

```bash
cargo build -p agents-check
./target/debug/agents-check --self-test
./scripts/ag1-compare.sh
./scripts/ag1-native-proof.sh
```

## Size budgets

`--budget` checks file sizes, not module structure: every entry page named in
`budgets.toml`, and each skill's description, `SKILL.md` and references. It
prints each entry page, any skill file over a limit, and one summary line.
Sizes are UTF-8 bytes read in full; token figures are estimates (bytes / 4),
not provider-measured tokens. The method is the `frugal` skill's `skills` and
`records` modes. It does not replace the module check: run both.

```bash
cargo run -q -p agents-check -- --budget
cargo run -q -p agents-check -- --budget --budget-file <other repository>/budgets.toml
```

| Exit | Meaning |
| --- | --- |
| 0 | Every file within its `fail` limit (warnings allowed) |
| 1 | A file over its `fail` limit, or a configured input missing, of the wrong type, unreadable, or a `SKILL.md` without front matter or a description; also any folder-enumeration error |
| 2 | Budget file unreadable or invalid: malformed TOML, unknown keys, nothing to check, an entry or `[skills]` with no limit, a duplicate entry, `warn` above `fail`, an absolute or `..` path; or `--budget` combined with `--engine`, `--self-test`, `--namespaces` or a skills folder (and `--budget-file` without `--budget`) |

**Paths.** A relative `--budget-file` resolves against the working directory.
Paths inside the budget file are relative to the file's own folder and must
resolve inside it, after symlinks; inside the skills folder no symlink is
followed. So another repository can keep its own budgets (lower ones, by the
tightening rule) and run the same binary.

**Not measured, by design** (matching the module check): regular files directly
in the skills folder, and non-Markdown files in a `references` folder.

## Skill entry point

The default Agents folder requires `README.md` beside `SKILL.md`. Explicit external folders may use legacy `CREDITS.md` until their own migration. All validator engines share this rule; the self-test covers both acceptance and refusal of the legacy layout.
