# Agents

Portable Agent Skills, shared agent configuration conventions and skill validation for workers and developers. Use the skills independently of any particular harness or workflow runtime.

## Start here

- [Skills](docs/skills.md): find a skill and read its `SKILL.md`.
- [Documentation](docs/README.md): module conventions, checks and integration boundaries.
- [Validator](crates/agents-check/README.md): native and baseline checks.

## Use and develop

Copy the complete `skills/<name>/` folder into a compatible harness's skill location. The harness and environment own installation, permissions and runtime policy. No installer is provided here.

Run from an authorized development environment:

```sh
python3 scripts/namespaces.py
./scripts/check.sh
./scripts/check.sh --self-test
cargo test --locked -p agents-check
cargo run --locked -q -p agents-check -- --budget
```

See [module conventions](docs/skill-modules.md) before adding or changing a skill.

## No secrets

Public source only. Never commit hostnames, user or account names, emails, IPs, credentials, tokens or private material. Use `~/…` for illustrative local paths.

## Licence

Apache-2.0; see [LICENSE](LICENSE). Skills are original; credit ideas without copying upstream text.
