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
# Give this proof private fixture scope (AG-R7).
proof_path="$(mktemp -d)"
trap 'rm -rf "$proof_path"' EXIT
export TMPDIR="$(realpath "$proof_path")"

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

export AG1_PROOF_LIB_DIR="$root/scripts"
python3 -B - "$trace" "$git_real" "$bin_real" "$root" <<'PY'
import os, sys
sys.path.insert(0, os.environ["AG1_PROOF_LIB_DIR"])
from ag1_native_proof_lib import evaluate_trace, missing_coverage

trace_path, git_real, bin_real, agents_root = sys.argv[1:5]
text = open(trace_path, errors="replace").read()
parse_fail, unexpected, seen, failed_path_lookups = evaluate_trace(
    text, git_real=git_real, bin_real=bin_real, agents_root=agents_root
)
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
missing = missing_coverage(seen)
if missing:
    print(f"FAIL: missing successful git coverage for {missing}; seen={seen}", file=sys.stderr)
    sys.exit(1)
print(
    f"pass strace: successful git coverage {seen}; "
    f"ignored_failed_lookups={failed_path_lookups}; git={os.path.realpath(git_real)}"
)
PY

echo "pass strace: execve/execveat identity+coverage; no python3/check.sh"

# PATH containing only agents-check + expected git (realpath target linked as git)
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

# R3-02: table-driven synthetic traces against the production classifier.
synth_dir="$(mktemp -d "$proof_path/synthetic.XXXXXX")"
export AG1_PROOF_LIB_DIR="$root/scripts"
python3 -B - "$git_real" "$bin_real" "$root" "$synth_dir" <<'SYN'
import os, sys
sys.path.insert(0, os.environ["AG1_PROOF_LIB_DIR"])
from ag1_native_proof_lib import evaluate_trace, parse_argv_list, parse_result_outside_quotes

git_real, bin_real, agents_root, synth_dir = sys.argv[1:5]
TEMP_ROOT = os.path.realpath(synth_dir)
FIX = os.path.join(TEMP_ROOT, "agents-check-selftest-synthroot")
os.mkdir(FIX)
probe_ok = agents_root

def check(body: str):
    pf, un, seen, _ = evaluate_trace(
        body,
        git_real=git_real,
        bin_real=bin_real,
        agents_root=agents_root,
        temp_root=TEMP_ROOT,
        require_coverage=False,
    )
    return (not pf and not un), pf, un, seen

native_launch = f'execve("{bin_real}", ["{bin_real}", "--engine", "native", "--self-test"], 0x0 /* 22 vars */) = 0\n'
cases = []
cases.append(("exact-bin", "12345 " + native_launch, True))
cases.append(("absolute-execveat", native_launch.replace("execve(", "execveat(AT_FDCWD, ").replace(") = 0", ", 0) = 0"), True))
cases.append(("repeat-native-launch", native_launch * 2, False))
cases.append(("wrong-engine", native_launch.replace('"native"', '"shell"'), False))
cases.append(("impostor-basename", 'execve("/tmp/evil/agents-check", ["/tmp/evil/agents-check"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("innocent", 'execve("/usr/bin/true", ["/usr/bin/true"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("wrong-argv0-as-git-path-ok-but-args-bad", f'execve("{git_real}", ["not-git", "-C", "{probe_ok}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("git-argv0-bare-basename", f'execve("{git_real}", ["git", "-C", "{probe_ok}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', True))
cases.append(("git-argv0-evil-path", f'execve("{git_real}", ["/tmp/evil/git", "-C", "{probe_ok}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("git-ok", f'execve("{git_real}", ["{git_real}", "-C", "{probe_ok}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', True))
cases.append(("probe-in-fixture", f'execve("{git_real}", ["{git_real}", "-C", "{FIX}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', True))
cases.append(("relative-probe", f'execve("{git_real}", ["{git_real}", "-C", ".", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("unfinished-true", 'execve("/usr/bin/true",  <unfinished ...>\n', False))
cases.append(("probe-outside-context", f'execve("{git_real}", ["{git_real}", "-C", "/tmp/repo", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("git-reordered", f'execve("{git_real}", ["{git_real}", "rev-parse", "-C", "{probe_ok}", "--show-toplevel"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("agents-check-argv0-evil-path", f'execve("{bin_real}", ["/tmp/evil/agents-check", "--engine", "native"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("wrong-agents-check-argv0", f'execve("{bin_real}", ["not-agents-check", "--engine", "native"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("git-extra", f'execve("{git_real}", ["{git_real}", "-C", "{probe_ok}", "-c", "core.fsmonitor=false", "rev-parse", "--show-toplevel", "--extra"], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("fixture-outside", f'execve("{git_real}", ["{git_real}", "-C", "/etc", "init", "-q", "--template="], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("truncated", f'execve("{git_real}", ["{git_real}", "-C", "/tmp", "rev-parse", ...], 0x0 /* 0 vars */) = 0\n', False))
cases.append(("unfinished", 'execve("/bin/git",  <unfinished ...>\n', False))
cases.append(("null-argv", 'execve("/bin/git", NULL, 0x0 /* 0 vars */) = 0\n', False))
cases.append(("execveat-rel", 'execveat(3, "git", ["git"], 0x0 /* 0 vars */) = 0\n', False))
quoted = f'execve("{bin_real}", ["{bin_real}", "weird=) = 0"], 0x0 /* 0 vars */) = -1 ENOENT\n'
_, argv_end, error = parse_argv_list(quoted, quoted.index("["))
assert error is None and parse_result_outside_quotes(quoted, argv_end) == (-1, None)
cases.append(("unresolved-failed-exec", 'execve("/usr/bin/true", NULL, 0x0) = -1 EFAULT\n', False))
cases.append(("resumed-success", 'execve resumed> ) = 0\n', False))
cases.append(("failed-then-ok", f'execve("/no/such/git", ["{git_real}"], 0x0 /* 0 vars */) = -1 ENOENT (No such file or directory)\n' + native_launch, True))
cases.append(("fixture-ok", f'execve("{git_real}", ["{git_real}", "-C", "{FIX}", "init", "-q", "--template="], 0x0 /* 0 vars */) = 0\n', True))

failed=[]
for name, body, expect_pass in cases:
    ok, pf, un, seen = check(body)
    if ok != expect_pass:
        failed.append((name, expect_pass, ok, pf[:3], un[:3]))

if failed:
    print("FAIL synthetic:", failed[:8], file=sys.stderr)
    sys.exit(1)
print(f"pass synthetic: {len(cases)} table-driven cases (production classifier)")
SYN

echo "ok: ag1-native-proof"
