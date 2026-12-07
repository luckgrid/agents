#!/usr/bin/env python3
"""Shared AG1 native-proof strace classifier (production + synthetic)."""
from __future__ import annotations

import os
import re
from typing import Dict, List, Optional, Tuple

OCT = re.compile(r"^[0-7]{1,3}$")
EXECVE_RE = re.compile(r'execve\("(?P<path>(?:\\.|[^"\\])*)",\s*(?P<argv>\[)')
EXECVEAT_RE = re.compile(
    r'execveat\((?P<dirfd>AT_FDCWD|-?\d+)\s*,\s*"(?P<path>(?:\\.|[^"\\])*)",\s*(?P<argv>\[)'
)
REQUIRED = ("probe-rev-parse", "probe-ls-files", "fixture-init", "fixture-add")


def decode_cstr(s: str) -> str:
    out: List[str] = []
    i = 0
    while i < len(s):
        if s[i] == "\\" and i + 1 < len(s):
            n = s[i + 1]
            if n == "n":
                out.append("\n"); i += 2; continue
            if n == "t":
                out.append("\t"); i += 2; continue
            if n == "r":
                out.append("\r"); i += 2; continue
            if n == "\\":
                out.append("\\"); i += 2; continue
            if n == '"':
                out.append('"'); i += 2; continue
            if n in "01234567":
                j = i + 1
                while j < len(s) and j < i + 4 and s[j] in "01234567":
                    j += 1
                out.append(chr(int(s[i + 1 : j], 8))); i = j; continue
            raise ValueError(f"unknown escape \\{n}")
        out.append(s[i]); i += 1
    return "".join(out)


def parse_argv_list(line: str, start_idx: int):
    """Parse C argv array starting at '['. Reject truncation (...)."""
    if start_idx >= len(line) or line[start_idx] != "[":
        return None, start_idx, "missing ["
    i = start_idx + 1
    args: List[str] = []
    n = len(line)
    while i < n:
        while i < n and line[i] in " \t":
            i += 1
        if i < n and line[i] == "]":
            return args, i + 1, None
        if i >= n or line[i] != '"':
            return None, start_idx, "expected quoted argv"
        i += 1
        buf: List[str] = []
        while i < n:
            ch = line[i]
            if ch == "\\" and i + 1 < n:
                buf.append("\\"); buf.append(line[i + 1]); i += 2; continue
            if ch == '"':
                i += 1
                break
            buf.append(ch); i += 1
        else:
            return None, start_idx, "unfinished argv string"
        try:
            args.append(decode_cstr("".join(buf)))
        except ValueError as e:
            return None, start_idx, str(e)
        while i < n and line[i] in " \t":
            i += 1
        if i + 3 <= n and line[i : i + 3] == "...":
            return None, start_idx, "truncated argv token"
        if i < n and line[i] == ",":
            i += 1
            continue
        if i < n and line[i] == "]":
            return args, i + 1, None
        return None, start_idx, "ambiguous argv list"
    return None, start_idx, "unfinished argv list"


def parse_result_outside_quotes(line: str, start: int):
    """Syscall result '= N' only after argv, outside quoted/bracketed fields."""
    i = start
    n = len(line)
    depth_brack = 0
    in_str = False
    while i < n:
        ch = line[i]
        if in_str:
            if ch == "\\" and i + 1 < n:
                i += 2; continue
            if ch == '"':
                in_str = False
            i += 1; continue
        if ch == '"':
            in_str = True; i += 1; continue
        if ch == "[":
            depth_brack += 1; i += 1; continue
        if ch == "]":
            depth_brack = max(0, depth_brack - 1); i += 1; continue
        if ch == ")" and depth_brack == 0:
            m = re.match(r"\)\s*=\s*(?P<rc>-?\d+)", line[i:])
            if m:
                return int(m.group("rc")), None
            return None, "missing-result"
        i += 1
    return None, "missing-result"


def match_exec(line: str):
    m = EXECVEAT_RE.search(line)
    if m:
        return "execveat", m
    m = EXECVE_RE.search(line)
    if m:
        return "execve", m
    return None, None


def classify_git_argv(args):
    if not args:
        return None
    a = args[1:]
    if len(a) >= 5 and a[0] == "-C" and a[2] == "-c" and a[3] == "core.fsmonitor=false":
        rest = a[4:]; root = a[1]
        if not root.startswith("/"):
            return None  # relative -C is not evidence of context
        if rest == ["rev-parse", "--show-toplevel"]:
            return ("probe-rev-parse", root)
        if rest == ["ls-files", "-z", "--", ".gitmodules"]:
            return ("probe-ls-files", root)
    if len(a) >= 2 and a[0] == "-C":
        root = a[1]; rest = a[2:]
        if not root.startswith("/"):
            return None
        if rest == ["init", "-q", "--template="]:
            return ("fixture-init", root)
        if rest == ["add", "-f", "--", ".gitmodules"]:
            return ("fixture-add", root)
    return None


def fixture_root_ok(path: str, temp_root: str) -> bool:
    try:
        rp = os.path.realpath(path)
    except OSError:
        return False
    if not (rp == temp_root or rp.startswith(temp_root + os.sep)):
        return False
    rel = os.path.relpath(rp, temp_root)
    if rel == "." or rel.startswith(".."):
        return False
    return rel.split(os.sep, 1)[0].startswith("agents-check-selftest-")


def probe_root_ok(path: str, agents_root: str) -> bool:
    try:
        rp = os.path.realpath(path)
        ar = os.path.realpath(agents_root)
    except OSError:
        return False
    return rp == ar or rp.startswith(ar + os.sep)


def argv0_identifies(args, permitted_real: str) -> bool:
    """argv[0] must identify the permitted executable.

    Accept the exact permitted path, a realpath that resolves to it, or the
    bare basename of that path (no directory components). Reject other path
    forms that merely share the basename (e.g. /tmp/evil/git).
    """
    if not args:
        return False
    a0 = args[0]
    if a0 == permitted_real:
        return True
    try:
        if os.path.exists(a0) and os.path.realpath(a0) == permitted_real:
            return True
    except OSError:
        pass
    permitted_base = os.path.basename(permitted_real)
    if a0 == permitted_base and "/" not in a0 and a0 not in (".", ".."):
        return True
    return False


def evaluate_trace(
    text: str,
    *,
    git_real: str,
    bin_real: str,
    agents_root: str,
    temp_root: Optional[str] = None,
    require_coverage: bool = True,
) -> Tuple[list, list, Dict[str, int], int]:
    git_real = os.path.realpath(git_real)
    bin_real = os.path.realpath(bin_real)
    agents_root = os.path.realpath(agents_root)
    if temp_root is None:
        temp_root = os.path.realpath(os.environ.get("TMPDIR") or "/tmp")
    else:
        temp_root = os.path.realpath(temp_root)

    seen = {k: 0 for k in REQUIRED}
    failed_path_lookups = 0
    unexpected: list = []
    parse_fail: list = []

    for line in text.splitlines():
        if "execve" not in line:
            continue
        call, m = match_exec(line)
        if not m:
            if (
                "unfinished" in line
                or "<unfinished" in line
                or re.search(r"execve(at)?\(", line)
                or re.search(r"execve(at)? resumed>", line)
            ):
                open_idx = line.find("(")
                rc, rerr = parse_result_outside_quotes(line, max(open_idx + 1, 0))
                if "unfinished" in line or "<unfinished" in line or rerr:
                    parse_fail.append(("unresolved-or-unfinished", line[:200]))
                    continue
                if rc == 0:
                    kind = (
                        "unparsed-success-execveat"
                        if "execveat" in line
                        else "unparsed-success-execve"
                    )
                    parse_fail.append((kind, line[:200]))
                    continue
                # Failed unparsed attempts are ignored only when clearly non-success;
                # truncated git attempts remain fatal.
                if "git" in line or "python" in line or "check.sh" in line:
                    if rc is not None and rc != 0:
                        if re.search(r'execve(at)?\([^)]*"[^"]*git"', line) and "..." in line:
                            parse_fail.append(("truncated-or-unparsed", line[:200]))
                        continue
                    parse_fail.append(("unparsed-exec", line[:200]))
            continue
        try:
            path = decode_cstr(m.group("path"))
        except ValueError as e:
            parse_fail.append((str(e), line[:200]))
            continue
        if call == "execveat" and not path.startswith("/"):
            parse_fail.append(("unresolved-dirfd-path", line[:200]))
            continue
        args, argv_end, err = parse_argv_list(line, m.start("argv"))
        if err:
            rc_any, _ = parse_result_outside_quotes(line, m.end())
            if rc_any == 0:
                parse_fail.append(("successful-record-with-argv-parse-failure", line[:200]))
                continue
            if err == "truncated argv token" or "git" in path or path.endswith("/git"):
                parse_fail.append((err, line[:200]))
            continue
        rc, rerr = parse_result_outside_quotes(line, argv_end)
        if rerr:
            parse_fail.append((rerr, line[:200]))
            continue
        base = os.path.basename(path)

        if base in ("python3", "python") or path.endswith("check.sh"):
            unexpected.append(("forbidden", path, rc, args[:3]))
            continue

        if base == "git" or path == git_real or os.path.realpath(path) == git_real:
            if rc != 0:
                failed_path_lookups += 1
                continue
            if os.path.realpath(path) != git_real:
                unexpected.append(("git-identity", path, rc, args[:4]))
                continue
            if not argv0_identifies(args, git_real):
                unexpected.append(("git-argv0", path, rc, args[:4]))
                continue
            kind = classify_git_argv(args)
            if kind is None:
                unexpected.append(("git-argv", path, rc, args))
                continue
            name, croot = kind
            if name.startswith("fixture-") and not fixture_root_ok(croot, temp_root):
                unexpected.append(("fixture-containment", croot, rc, args))
                continue
            if name.startswith("probe-") and not (
                probe_root_ok(croot, agents_root)
                or fixture_root_ok(croot, temp_root)
            ):
                # Probes are authorized under the agents root or declared
                # self-test fixture trees; everything else is out of context.
                unexpected.append(("probe-context", croot, rc, args))
                continue
            seen[name] += 1
            continue

        if rc == 0:
            real = os.path.realpath(path) if os.path.exists(path) else path
            if real == bin_real:
                if not argv0_identifies(args, bin_real):
                    unexpected.append(("agents-check-argv0", path, rc, args[:3]))
                    continue
                continue
            unexpected.append(("unauthorized-success", path, rc, args[:3]))

    _ = require_coverage
    return parse_fail, unexpected, seen, failed_path_lookups


def missing_coverage(seen: Dict[str, int]) -> List[str]:
    return [k for k, v in seen.items() if v < 1]
