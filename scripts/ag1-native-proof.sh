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
# Git execve must only use init|add|rev-parse|ls-files as the first real arg after options
# (best-effort: reject obvious unexpected subcommands if present).
if grep -E 'execve\("([^"]*/)?git"' "$trace" >/dev/null; then
  bad_git="$(
    grep -E 'execve\("([^"]*/)?git"' "$trace" \
      | grep -vE 'execve\("([^"]*/)?git".*"(init|add|rev-parse|ls-files)"' \
      || true
  )"
  # strace lines vary; also accept -C / -c before subcommand by checking the line contains one of the four
  if [[ -n "$bad_git" ]]; then
    filtered="$(
      printf '%s\n' "$bad_git" \
        | grep -vE '"(init|add|rev-parse|ls-files)"' \
        || true
    )"
    if [[ -n "$filtered" ]]; then
      echo "FAIL: strace saw git exec without allowed subcommand:" >&2
      echo "$filtered" | head -10 >&2
      exit 1
    fi
  fi
fi
echo "pass strace: no python3/check.sh; git subcommands constrained"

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
