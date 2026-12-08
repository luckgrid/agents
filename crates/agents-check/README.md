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

`--budget` checks file sizes instead of module structure: every entry page
named in `budgets.toml`, and each skill's description, `SKILL.md` and
references. It prints each entry page, any skill file over a limit, and one
summary line; it exits 1 when a file is over its `fail` limit and 2 when the
budget file can't be read. Sizes are UTF-8 bytes; token figures are estimates
(bytes / 4). The method is the `frugal` skill's `skills` and `records` modes.

```bash
cargo run -q -p agents-check -- --budget
cargo run -q -p agents-check -- --budget --budget-file <other repository>/budgets.toml
```

Paths in a budget file are relative to that file, so another repository can
keep its own budgets (lower ones, by the tightening rule) and run the same
binary.
