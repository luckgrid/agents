#!/usr/bin/env bash
# Prove --engine native does not exec check.sh or python3 for validation.
# Git subprocesses are allowed only at shell-parity gitmodules call sites.
# AG-R6/R7: complete strace tokens (-s), exact successful git identity+argv coverage,
# execve+execveat; reject truncated/unresolved/unexpected records.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

bin="${AGENTS_CHECK_BIN:-$root/target/debug/agents-check}"
if [[ ! -x "$bin" ]]; then
  echo "FAIL: missing $bin (cargo build -p agents-check)" >&2
  exit 1
fi
bin_real="$(realpath "$bin")"
git_bin="$(command -v git)"
if [[ -z "$git_bin" || ! -x "$git_bin" ]]; then
  echo "FAIL: git not found on host PATH" >&2
  exit 1
fi
git_real="$(realpath "$git_bin")"

if ! grep -q 'Engine::Native' "$root/crates/agents-check/src/main.rs"; then
  echo "FAIL: Engine::Native missing from main.rs" >&2
  exit 1
fi
if ! grep -q 'run_native' "$root/crates/agents-check/src/main.rs"; then
  echo "FAIL: run_native not used in main.rs" >&2
  exit 1
fi

src_mods=(
  "$root/crates/agents-check/src/lib.rs"
  "$root/crates/agents-check/src/util.rs"
  "$root/crates/agents-check/src/frontmatter.rs"
  "$root/crates/agents-check/src/markdown.rs"
  "$root/crates/agents-check/src/skill.rs"
  "$root/crates/agents-check/src/folder.rs"
  "$root/crates/agents-check/src/selftest.rs"
)

for f in "${src_mods[@]}"; do
  base="$(basename "$f")"
  if [[ "$base" == "util.rs" ]]; then
    bad="$(grep -nE 'Command::new|python3' "$f" 2>/dev/null || true)"
    if [[ -n "$bad" ]]; then
      echo "FAIL: util.rs must not spawn or call python3:" >&2
      echo "$bad" >&2
      exit 1
    fi
    continue
  fi
  if [[ "$base" != "folder.rs" && "$base" != "selftest.rs" ]]; then
    hits="$(grep -nE 'Command::new|std::process::Command|python3' "$f" 2>/dev/null || true)"
    if [[ -n "$hits" ]]; then
      echo "FAIL: process spawn / python3 outside allowed modules ($base):" >&2
      echo "$hits" >&2
      exit 1
    fi
    continue
  fi
  if grep -nE 'python3' "$f" >/dev/null 2>&1; then
    echo "FAIL: python3 in $base" >&2
    exit 1
  fi
  news="$(grep -nE 'Command::new' "$f" 2>/dev/null || true)"
  bad="$(printf '%s\n' "$news" | grep -vE 'Command::new\("git"\)' || true)"
  if [[ -n "$bad" ]]; then
    echo "FAIL: non-git Command::new in $base:" >&2
    echo "$bad" >&2
    exit 1
  fi
done

folder="$root/crates/agents-check/src/folder.rs"
selftest="$root/crates/agents-check/src/selftest.rs"
grep -q 'run_git(&\["rev-parse", "--show-toplevel"\])' "$folder"
grep -q 'run_git(&\["ls-files", "-z", "--", name\])' "$folder"
test "$(grep -c 'run_git(&' "$folder")" -eq 2
grep -q 'vec!\["init", "-q", "--template="\]' "$selftest"
grep -q 'vec!\["add", "-f", "--", ".gitmodules"\]' "$selftest"
test "$(grep -c 'Command::new("git")' "$selftest")" -eq 1
test "$(grep -c 'Command::new("git")' "$folder")" -eq 1
echo "pass source: git only at folder probe + selftest fixture sites/argv"

trace="$root/target/ag1-native-proof.strace"
# Large -s avoids argv truncation (AG-R6: prefer collection over parser growth).
set +e
AGENTS_CHECK_ROOT="$root" strace -f -s 65536 -o "$trace" -e trace=execve,execveat \
  "$bin" --engine native --self-test >/dev/null 2>&1
ec=$?
set -e
if [[ "$ec" -ne 0 ]]; then
  echo "FAIL: native --self-test exited $ec under strace" >&2
  exit 1
fi

python3 - "$trace" "$git_real" "$bin_real" <<'PY'
import os, re, sys

trace_path, git_real, bin_real = sys.argv[1:4]
git_real = os.path.realpath(git_real)
bin_real = os.path.realpath(bin_real)

OCT = re.compile(r"^[0-7]{1,3}$")

def decode_cstr(s: str) -> str:
    out = []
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
        return None, "missing ["
    i = start_idx + 1
    args = []
    n = len(line)
    while i < n:
        while i < n and line[i] in " \t":
            i += 1
        if i < n and line[i] == "]":
            return args, None
        if i >= n or line[i] != '"':
            return None, "expected quoted argv"
        i += 1
        buf = []
        while i < n:
            ch = line[i]
            if ch == "\\" and i + 1 < n:
                buf.append("\\"); buf.append(line[i + 1]); i += 2; continue
            if ch == '"':
                i += 1
                break
            buf.append(ch); i += 1
        else:
            return None, "unfinished argv string"
        try:
            args.append(decode_cstr("".join(buf)))
        except ValueError as e:
            return None, str(e)
        while i < n and line[i] in " \t":
            i += 1
        # AG-R6: never strip truncation; reject incomplete evidence
        if i + 3 <= n and line[i : i + 3] == "...":
            return None, "truncated argv token"
        if i < n and line[i] == ",":
            i += 1
            continue
        if i < n and line[i] == "]":
            return args, None
        return None, "ambiguous argv list"
    return None, "unfinished argv list"

def classify_git_argv(args):
    if not args:
        return None
    a = args[1:]
    if len(a) >= 5 and a[0] == "-C" and a[2] == "-c" and a[3] == "core.fsmonitor=false":
        rest = a[4:]
        root = a[1]
        if rest == ["rev-parse", "--show-toplevel"]:
            return ("probe-rev-parse", root)
        if rest == ["ls-files", "-z", "--", ".gitmodules"]:
            return ("probe-ls-files", root)
    if len(a) >= 2 and a[0] == "-C":
        root = a[1]
        rest = a[2:]
        if rest == ["init", "-q", "--template="]:
            return ("fixture-init", root)
        if rest == ["add", "-f", "--", ".gitmodules"]:
            return ("fixture-add", root)
    return None

def fixture_root_ok(path: str) -> bool:
    # Self-test fixtures live under temp_dir()/agents-check-selftest-*
    base = os.path.basename(os.path.dirname(path)) if path.endswith(".gitmodules") else os.path.basename(path)
    # -C root is the gitmodules-* or leftover case directory under agents-check-selftest-*
    parts = path.split(os.sep)
    return any(p.startswith("agents-check-selftest-") for p in parts) or path.startswith("/tmp/")

EXEC_RE = re.compile(
    r'(?P<call>execve|execveat)\("(?P<path>(?:\\.|[^"\\])*)",\s*(?P<argv>\[)'
)
RESULT_RE = re.compile(r'\)\s*=\s*(?P<rc>-?\d+)')

lines = open(trace_path, errors="replace").read().splitlines()
seen = {k: 0 for k in ("probe-rev-parse", "probe-ls-files", "fixture-init", "fixture-add")}
failed_path_lookups = 0
unexpected = []
parse_fail = []

for line in lines:
    if "execve" not in line:
        continue
    m = EXEC_RE.search(line)
    if not m:
        # unfinished / unreadable exec record mentioning git-like paths → fail closed if looks like exec of interest
        if re.search(r'execve(at)?\(', line) and ("git" in line or "python" in line or "check.sh" in line):
            if "ENOENT" in line or "= -1" in line:
                # may be truncated PATH search; still require parse of argv when path is git basename attempts
                if re.search(r'execve(at)?\("[^"]*git"', line):
                    # try to detect truncated: if '...' in argv region
                    if "..." in line:
                        parse_fail.append(("truncated-or-unparsed", line[:200]))
                continue
            parse_fail.append(("unparsed-exec", line[:200]))
        continue
    path_raw = m.group("path")
    try:
        path = decode_cstr(path_raw)
    except ValueError as e:
        parse_fail.append((str(e), line[:200]))
        continue
    args, err = parse_argv_list(line, m.start("argv"))
    if err:
        # PATH searches for git that fail may still be fully parsed; truncation is fatal for any git attempt
        if err == "truncated argv token" or "git" in path or path.endswith("/git"):
            parse_fail.append((err, line[:200]))
        continue
    rm = RESULT_RE.search(line[m.end():])
    if not rm:
        parse_fail.append(("missing-result", line[:200]))
        continue
    rc = int(rm.group("rc"))
    base = os.path.basename(path)

    if base in ("python3", "python") or path.endswith("check.sh"):
        unexpected.append(("forbidden", path, rc, args[:3]))
        continue

    if base == "git" or path == git_real or os.path.realpath(path) == git_real:
        if rc != 0:
            failed_path_lookups += 1
            continue
        # Successful git must be the expected realpath
        if os.path.realpath(path) != git_real:
            unexpected.append(("git-identity", path, rc, args[:4]))
            continue
        kind = classify_git_argv(args)
        if kind is None:
            unexpected.append(("git-argv", path, rc, args))
            continue
        name, croot = kind
        if name.startswith("fixture-") and not fixture_root_ok(croot):
            unexpected.append(("fixture-containment", croot, rc, args))
            continue
        seen[name] += 1
        continue

    # Successful non-git, non-agents-check executables are unexpected (dynamic linker etc. may appear;
    # allow the agents-check binary and ld-linux / loader patterns).
    if rc == 0:
        real = os.path.realpath(path) if os.path.exists(path) else path
        if real == bin_real or base == "agents-check":
            continue
        if base.startswith("ld-linux") or "ld-linux" in path or base == "locale-archive":
            continue
        # ignore memfd / trivial
        if path.startswith("/usr/lib") and ("libc" in path or "libgcc" in path):
            continue
        # Only flag clear surprise binaries with argv0 looking like tools
        if base in ("bash", "sh", "dash", "zsh", "env", "strace"):
            unexpected.append(("unexpected-exec", path, rc, args[:3]))

if parse_fail:
    print("FAIL: unresolved/truncated/ambiguous exec records:", file=sys.stderr)
    for e in parse_fail[:8]:
        print(e, file=sys.stderr)
    sys.exit(1)
if unexpected:
    print("FAIL: unexpected or unauthorized executions:", file=sys.stderr)
    for e in unexpected[:8]:
        print(e, file=sys.stderr)
    sys.exit(1)
missing = [k for k, v in seen.items() if v < 1]
if missing:
    print(f"FAIL: missing successful git coverage for {missing}; seen={seen}", file=sys.stderr)
    sys.exit(1)
print(
    f"pass strace: successful git coverage {seen}; "
    f"ignored_failed_lookups={failed_path_lookups}; git={git_real}"
)
PY

echo "pass strace: execve/execveat identity+coverage; no python3/check.sh"

# PATH containing only agents-check + expected git (realpath target linked as git)
proof_path="$(mktemp -d)"
trap 'rm -rf "$proof_path"' EXIT
cp "$bin" "$proof_path/agents-check"
ln -s "$git_real" "$proof_path/git"
set +e
env -i HOME="$HOME" PATH="$proof_path" AGENTS_CHECK_ROOT="$root" \
  "$proof_path/agents-check" --engine native --self-test >/dev/null 2>&1
ec=$?
set -e
if [[ "$ec" -ne 0 ]]; then
  echo "FAIL: native --self-test failed with PATH containing only agents-check+git (exit $ec)" >&2
  exit 1
fi
echo "pass PATH: native self-test with no python3 on PATH (git allowed)"

echo "ok: ag1-native-proof"
