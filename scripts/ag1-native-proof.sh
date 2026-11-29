#!/usr/bin/env bash
# Prove --engine native does not exec check.sh or python3 for validation.
# Uses strace when available; also greps the native call path in source.
# Git subprocesses are allowed only at the shell-parity gitmodules call sites:
#   folder.rs  — git -C <root> -c core.fsmonitor=false rev-parse|ls-files
#   selftest.rs — fixture-only git -C <r> init|add
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

bin="${AGENTS_CHECK_BIN:-$root/target/debug/agents-check}"
if [[ ! -x "$bin" ]]; then
  echo "FAIL: missing $bin (cargo build -p agents-check)" >&2
  exit 1
fi

# Source-level: native arm must call run_native, not run_baseline.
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

# Spawn policy:
# - util.rs may type-mention std::process::Command for the shared 60s helper, but must not Command::new / python3
# - folder.rs / selftest.rs may Command::new("git") only
# - all other scanned modules: no Command / python3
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
  # folder/selftest: any Command::new must be git; python3 forbidden; use/type mentions OK
  if grep -nE 'python3' "$f" >/dev/null 2>&1; then
    echo "FAIL: python3 in $base:" >&2
    grep -nE 'python3' "$f" >&2 || true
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

# folder.rs: only rev-parse --show-toplevel and ls-files -z -- <name> via run_git
folder="$root/crates/agents-check/src/folder.rs"
if ! grep -q 'run_git(&\["rev-parse", "--show-toplevel"\])' "$folder"; then
  echo "FAIL: folder.rs missing allowed rev-parse probe call" >&2
  exit 1
fi
if ! grep -q 'run_git(&\["ls-files", "-z", "--", name\])' "$folder"; then
  echo "FAIL: folder.rs missing allowed ls-files probe call" >&2
  exit 1
fi
# No other run_git( call sites
rg_count="$(grep -c 'run_git(&' "$folder" || true)"
if [[ "$rg_count" -ne 2 ]]; then
  echo "FAIL: folder.rs expected exactly 2 run_git( call sites, got $rg_count" >&2
  exit 1
fi

# selftest.rs: fixture-only init and add argument vectors
selftest="$root/crates/agents-check/src/selftest.rs"
if ! grep -q 'vec!\["init", "-q", "--template="\]' "$selftest"; then
  echo "FAIL: selftest.rs missing fixture git init argv" >&2
  exit 1
fi
if ! grep -q 'vec!\["add", "-f", "--", ".gitmodules"\]' "$selftest"; then
  echo "FAIL: selftest.rs missing fixture git add argv" >&2
  exit 1
fi
# Exactly one Command::new("git") in selftest (fixture setup loop)
st_git="$(grep -c 'Command::new("git")' "$selftest" || true)"
if [[ "$st_git" -ne 1 ]]; then
  echo "FAIL: selftest.rs expected exactly 1 Command::new(\"git\"), got $st_git" >&2
  exit 1
fi
# Exactly one Command::new("git") in folder.rs
fd_git="$(grep -c 'Command::new("git")' "$folder" || true)"
if [[ "$fd_git" -ne 1 ]]; then
  echo "FAIL: folder.rs expected exactly 1 Command::new(\"git\"), got $fd_git" >&2
  exit 1
fi

echo "pass source: git only at folder probe + selftest fixture sites/argv"

# Runtime: strace execve while running native self-test.
trace="$root/target/ag1-native-proof.strace"
set +e
strace -f -o "$trace" -e trace=execve \
  env AGENTS_CHECK_ROOT="$root" "$bin" --engine native --self-test >/dev/null 2>&1
ec=$?
set -e
if [[ "$ec" -ne 0 ]]; then
  echo "FAIL: native --self-test exited $ec under strace" >&2
  exit 1
fi
if grep -E 'execve\("([^"]*/)?python3"' "$trace" >/dev/null; then
  echo "FAIL: strace saw python3 exec under --engine native" >&2
  grep -E 'execve\("([^"]*/)?python3"' "$trace" | head -5 >&2 || true
  exit 1
fi
if grep -E 'execve\("[^"]*check\.sh"' "$trace" >/dev/null; then
  echo "FAIL: strace saw check.sh exec under --engine native" >&2
  exit 1
fi
# Git execve argv must match one of the four allowed vectors exactly (path after -C free).
# folder:  git -C <root> -c core.fsmonitor=false rev-parse --show-toplevel
#          git -C <root> -c core.fsmonitor=false ls-files -z -- .gitmodules
# selftest: git -C <r> init -q --template=
#           git -C <r> add -f -- .gitmodules
python3 - "$trace" <<'PY'
import re, sys

def parse_c_string_argv(line: str):
    """Extract argv after execve(\"…git\", [ … ], by parsing quotes first."""
    m = re.search(r'execve\("([^"]*/)?git",\s*\[', line)
    if not m:
        return None
    i = m.end()
    args = []
    n = len(line)
    while i < n:
        while i < n and line[i] in " \t\n":
            i += 1
        if i < n and line[i] == "]":
            return args
        if i >= n or line[i] != '"':
            return None
        i += 1
        buf = []
        while i < n:
            ch = line[i]
            if ch == "\\" and i + 1 < n:
                buf.append(line[i + 1])
                i += 2
                continue
            if ch == '"':
                i += 1
                break
            buf.append(ch)
            i += 1
        else:
            return None
        args.append("".join(buf))
        while i < n and line[i] in " \t\n":
            i += 1
        # strace truncates long strings as: "prefix"...
        if i + 3 <= n and line[i : i + 3] == "...":
            i += 3
            while i < n and line[i] in " \t\n":
                i += 1
        if i < n and line[i] == ",":
            i += 1
            continue
        if i < n and line[i] == "]":
            return args
        return None
    return None

def allowed_argv(args):
    if not args:
        return False
    a = args[1:]  # drop argv0
    if len(a) >= 5 and a[0] == "-C" and a[2] == "-c" and a[3] == "core.fsmonitor=false":
        rest = a[4:]
        if rest == ["rev-parse", "--show-toplevel"]:
            return True
        if rest == ["ls-files", "-z", "--", ".gitmodules"]:
            return True
    if len(a) >= 2 and a[0] == "-C":
        rest = a[2:]
        if rest == ["init", "-q", "--template="]:
            return True
        if rest == ["add", "-f", "--", ".gitmodules"]:
            return True
    return False

trace = open(sys.argv[1], errors="replace").read().splitlines()
allowed = []
bad = []
for line in trace:
    if "execve(" not in line or "git" not in line:
        continue
    args = parse_c_string_argv(line)
    if args is None:
        continue
    if allowed_argv(args):
        allowed.append(args)
    else:
        bad.append(" ".join(args))
if bad:
    print("FAIL: strace git argv not in allowed set:", file=sys.stderr)
    for b in bad[:10]:
        print(b, file=sys.stderr)
    sys.exit(1)
if not allowed:
    print("FAIL: strace recorded no git execve (expected probes/fixtures)", file=sys.stderr)
    sys.exit(1)
print(f"pass strace git argv: {len(allowed)} allowed call(s)")
PY
echo "pass strace: no python3/check.sh; git argv vectors constrained"

# PATH containing the binary and git only (no python3): native self-test must still pass.
proof_path="$(mktemp -d)"
trap 'rm -rf "$proof_path"' EXIT
cp "$bin" "$proof_path/agents-check"
git_bin="$(command -v git)"
if [[ -z "$git_bin" || ! -x "$git_bin" ]]; then
  echo "FAIL: git not found on host PATH (required for gitmodules probe parity)" >&2
  exit 1
fi
ln -s "$git_bin" "$proof_path/git"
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
