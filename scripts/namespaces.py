#!/usr/bin/env python3
"""Generate and check the namespace registry's local projections."""
import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parent.parent
NAME = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
PY_PATTERN = r"(?m)^# Generated from namespaces\.json by scripts/namespaces\.py\.\nNAMESPACES = \([^\n]*\)"
RUST_PATTERN = r"(?m)^// Generated from namespaces\.json by scripts/namespaces\.py\.\npub const NAMESPACES: &\[&str\] = &\[\n[\s\S]*?^\];"


def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError("duplicate JSON key: " + key)
        result[key] = value
    return result


def validate(data):
    if not isinstance(data, dict) or set(data) != {"schema", "namespaces"} or type(data["schema"]) is not int or data["schema"] != 1:
        raise ValueError("invalid namespace registry schema")
    rows = data["namespaces"]
    if not isinstance(rows, list) or not rows:
        raise ValueError("empty or invalid namespace list")
    seen = set()
    for row in rows:
        if not isinstance(row, dict) or set(row) != {"name", "owner", "tier", "lineage", "status"} or not all(isinstance(v, str) for v in row.values()):
            raise ValueError("invalid namespace row")
        name = row["name"]
        if len(name) > 64 or not NAME.fullmatch(name) or name in seen:
            raise ValueError("invalid or duplicate namespace: " + name)
        if any(name.startswith(other + "-") or other.startswith(name + "-") for other in seen):
            raise ValueError("overlapping namespaces: " + name)
        seen.add(name)
        if not re.fullmatch(r"luckgrid/[a-z0-9]+(?:-[a-z0-9]+)*", row["owner"]):
            raise ValueError("invalid owner: " + name)
        if row["tier"] not in {"public", "environment", "project"} or row["status"] not in {"source", "reserved"}:
            raise ValueError("invalid tier or status: " + name)
        if not re.fullmatch(r"M[0-9]+|project", row["lineage"]):
            raise ValueError("invalid lineage: " + name)
    if not any(row["owner"] == "luckgrid/agents" for row in rows):
        raise ValueError("no Agents namespaces")
    return rows


def projections(rows):
    names = [row["name"] for row in rows if row["owner"] == "luckgrid/agents"]
    quoted = [json.dumps(name) for name in names]
    py = "# Generated from namespaces.json by scripts/namespaces.py.\nNAMESPACES = (" + ", ".join(quoted) + ("," if len(quoted) == 1 else "") + ")"
    rust = "// Generated from namespaces.json by scripts/namespaces.py.\npub const NAMESPACES: &[&str] = &[\n" + "".join("    " + q + ",\n" for q in quoted) + "];"
    doc = (
        "# Skill namespaces\n\n"
        "Generated from [namespaces.json](../namespaces.json). Change the registry and regenerate with `python3 scripts/namespaces.py --write`.\n\n"
        "`source` means the owning repository has skill source, not that it is pinned or installed. `reserved` preserves earlier planned names; no new namespace is reserved by this change.\n\n"
        "| Namespace | Owner | Tier | Lineage | Status |\n"
        "| --- | --- | --- | --- | --- |\n"
    )
    for row in rows:
        doc += "| `{name}` | {owner} | {tier} | {lineage} | {status} |\n".format(**row)
    return py, rust, doc


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="regenerate projections")
    args = parser.parse_args()
    try:
        rows = validate(json.loads((ROOT / "namespaces.json").read_text(encoding="utf-8"), object_pairs_hook=unique_pairs))
        py, rust, doc = projections(rows)
        expected = {}
        for path, pattern, block in [
            ("scripts/check.sh", PY_PATTERN, py),
            ("crates/agents-check/docs/baseline-check.py", PY_PATTERN, py),
            ("crates/agents-check/src/util.rs", RUST_PATTERN, rust),
        ]:
            current = (ROOT / path).read_text(encoding="utf-8")
            updated, count = re.subn(pattern, lambda _: block, current)
            if count != 1:
                raise ValueError("missing or ambiguous generated block: " + path)
            expected[path] = updated
        expected["docs/namespaces.md"] = doc
        drift = [path for path, content in expected.items() if not (ROOT / path).is_file() or (ROOT / path).read_text(encoding="utf-8") != content]
        if args.write:
            for path in drift:
                (ROOT / path).write_text(expected[path], encoding="utf-8")
        elif drift:
            raise ValueError("stale projections: " + ", ".join(drift))
    except (OSError, ValueError) as exc:
        print("FAIL namespaces: " + str(exc), file=sys.stderr)
        return 1
    print("PASS namespaces: generated projections " + ("updated" if args.write else "match"))
    return 0


if __name__ == "__main__":
    sys.exit(main())
