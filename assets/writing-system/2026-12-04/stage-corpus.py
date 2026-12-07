#!/usr/bin/env python3
"""Stage selected Git blobs privately on an authenticated owner host.

Requires Python 3 and an already authenticated GitHub CLI. No guest access,
repository writes, archive extraction, uploads or installation.
"""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path, PurePosixPath
import re
import subprocess
import unicodedata


def api(endpoint):
    return json.loads(subprocess.check_output(["gh", "api", endpoint], text=True))


def unsafe_component(part):
    return unicodedata.normalize("NFD", part).casefold() in ("", ".", "..", ".git")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("--repo", required=True, help="Authorized owner/repo")
    parser.add_argument("--revision", required=True, help="Full commit SHA")
    parser.add_argument("--root", required=True, help="Required directory path")
    parser.add_argument("--root-tree", required=True, help="Expected directory tree SHA")
    parser.add_argument("--include", action="append", default=[],
                        help="Additional exact file or directory path; repeat")
    args = parser.parse_args()
    os.umask(0o077)
    if not re.fullmatch(r"[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+", args.repo):
        parser.error("invalid repository")
    for value in (args.revision, args.root_tree):
        if not re.fullmatch(r"[0-9a-f]{40}", value):
            parser.error("expected full lowercase Git SHA")
    prefixes = [args.root, *args.include]
    for path in prefixes:
        if not path or any(unsafe_component(p) for p in path.split("/")) or "\\" in path:
            parser.error("unsafe selection")
    dest = args.destination.expanduser().absolute()
    if dest.exists() or dest.is_symlink() or not dest.parent.is_dir():
        parser.error("choose a fresh directory in existing private storage")
    if ".." in dest.parts or dest.parent.resolve() != dest.parent:
        parser.error("use the physical path to private storage")
    for parent in dest.parents:
        if (parent / ".git").exists() or (parent / ".git").is_symlink() or (
            (parent / "HEAD").is_file() and (parent / "objects").is_dir()
        ):
            parser.error("choose private storage outside a Git repository")
    commit = api(f"repos/{args.repo}/git/commits/{args.revision}")
    if commit["sha"] != args.revision:
        raise SystemExit("STOP: commit mismatch")
    tree = api(f'repos/{args.repo}/git/trees/{commit["tree"]["sha"]}?recursive=1')
    if tree.get("truncated") or tree["sha"] != commit["tree"]["sha"]:
        raise SystemExit("STOP: incomplete or mismatched tree")
    entries = tree["tree"]
    roots = [e for e in entries if e["path"] == args.root]
    if len(roots) != 1 or roots[0]["type"] != "tree" or roots[0]["sha"] != args.root_tree:
        raise SystemExit("STOP: required tree mismatch")
    def matches(path, prefix):
        return path == prefix or path.startswith(prefix + "/")
    selected = [e for e in entries if e["type"] != "tree"
                and any(matches(e["path"], p) for p in prefixes)]
    if any(not any(matches(e["path"], p) for e in selected) for p in prefixes):
        raise SystemExit("STOP: empty or missing selection")
    # Reject aliases at every path prefix, including file/directory collisions.
    # NFD plus casefold is deliberately conservative for macOS owner storage.
    seen = {}
    for entry in selected:
        path = entry["path"]
        parts = path.split("/")
        if (any(unsafe_component(p) for p in parts)
                or "\\" in path
                or entry["type"] != "blob" or entry["mode"] not in ("100644", "100755")):
            raise SystemExit(f"STOP: unsafe or nonregular path {path!r}")
        for index in range(1, len(parts) + 1):
            prefix = "/".join(parts[:index])
            kind = "file" if index == len(parts) else "directory"
            key = unicodedata.normalize("NFD", unicodedata.normalize("NFD", prefix).casefold())
            previous = seen.get(key)
            if previous is not None and (previous != (prefix, kind) or kind == "file"):
                raise SystemExit(f"STOP: colliding path prefix {prefix!r}")
            seen[key] = (prefix, kind)
    dest.mkdir(mode=0o700)
    marker = dest / "INCOMPLETE"
    marker.write_text("Do not admit unless VERIFIED.json exists and this marker is absent.\n")
    rows = []
    for entry in sorted(selected, key=lambda e: e["path"]):
        blob = api(f'repos/{args.repo}/git/blobs/{entry["sha"]}')
        if blob["encoding"] != "base64":
            raise SystemExit("STOP: unexpected blob encoding")
        data = base64.b64decode("".join(blob["content"].split()), validate=True)
        git_sha = hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest()
        if not (git_sha == entry["sha"] == blob["sha"]
                and len(data) == entry["size"] == blob.get("size")):
            raise SystemExit(f'STOP: blob mismatch: {entry["path"]}')
        target = dest / "source" / PurePosixPath(entry["path"])
        target.parent.mkdir(parents=True, exist_ok=True)
        with target.open("xb") as handle:
            handle.write(data)
        rows.append({"path": entry["path"], "git_blob_sha": git_sha,
                     "sha256": hashlib.sha256(data).hexdigest(),
                     "bytes": len(data), "git_mode": entry["mode"]})
    receipt = {"classification": "private; owner-side only",
               "repository": args.repo, "commit": args.revision,
               "root": args.root, "root_tree": args.root_tree, "files": rows}
    with (dest / "VERIFIED.json").open("x") as handle:
        json.dump(receipt, handle, indent=2)
        handle.write("\n")
    marker.unlink()
    print(f"Staged {len(rows)} verified files. No guest transfer performed.")


if __name__ == "__main__":
    main()
