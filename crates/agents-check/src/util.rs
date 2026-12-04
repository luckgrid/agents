//! Shared helpers and constants (parity with baseline-check.py).

use regex::Regex;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub const NAMESPACES: &[&str] = &[
    "council",
    "orchestration",
    "wiki",
    "workspace",
    "grill",
    "design-system",
    "frugal",
    "triage",
];

pub static FIELDS: LazyLock<std::collections::HashSet<&'static str>> = LazyLock::new(|| {
    [
        "name",
        "description",
        "license",
        "compatibility",
        "metadata",
        "allowed-tools",
    ]
    .into_iter()
    .collect()
});

pub static NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap());
pub static SCHEME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Za-z][A-Za-z0-9+.-]*:").unwrap());
pub static INLINE_LINK_RE: LazyLock<Regex> = LazyLock::new(|| {
    // Title opener is ", ', or ( — same as baseline INLINE_LINK_RE.
    Regex::new(r#"(?s)\]\(\s*(<[^>]*>|[^)\s]+)(?:\s+["'(][^)]*)?\s*\)"#).unwrap()
});
pub static REF_DEF_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s{0,3}\[[^\]]+\]:\s*(<[^>]*>|\S+)").unwrap());
pub static FENCE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s{0,3}(`{3,}|~{3,})").unwrap());
pub static MODE_CELL_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^`([^`]+)`$").unwrap());
pub static FIELD_LINE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^([A-Za-z0-9_-]+):(?:\s+(.*))?$").unwrap());
pub static BLOCK_SCALAR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[|>][+-]?$").unwrap());
pub static TABLE_SEP_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\|?\s*:?-+:?\s*(\|\s*:?-+:?\s*)*\|?$").unwrap()
});
pub const MAX_LINES: usize = 500;

/// Blank out Markdown code spans (parity with baseline CODE_SPAN_RE sub).
/// Keeps the outer backticks; replaces the interior with spaces.
pub fn blank_code_spans(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '`' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let mut n = 0;
        while i + n < chars.len() && chars[i + n] == '`' {
            n += 1;
        }
        // Find a closing run of exactly n backticks (non-greedy first match).
        let mut j = i + n;
        let mut found = None;
        while j + n <= chars.len() {
            if chars[j] == '`' {
                let mut m = 0;
                while j + m < chars.len() && chars[j + m] == '`' {
                    m += 1;
                }
                if m == n {
                    found = Some(j);
                    break;
                }
                j += m.max(1);
            } else {
                j += 1;
            }
        }
        if let Some(end) = found {
            let total = end + n - i;
            out.push('`');
            out.extend(std::iter::repeat(' ').take(total.saturating_sub(2)));
            out.push('`');
            i = end + n;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// Python-like `repr` for strings (prefer single quotes).
pub fn py_repr(s: &str) -> String {
    if !s.contains('\'') {
        format!("'{s}'")
    } else if !s.contains('"') {
        format!("\"{s}\"")
    } else {
        format!("'{}'", s.replace('\\', "\\\\").replace('\'', "\\'"))
    }
}

/// A path for output: relative to the repository root, else with ~ for home.
pub fn shown(path: &Path, root: &Path) -> String {
    let p = path.to_string_lossy();
    let root_s = root.to_string_lossy();
    if p.as_ref() == root_s.as_ref()
        || p.starts_with(&(root_s.to_string() + std::path::MAIN_SEPARATOR_STR))
    {
        return path
            .strip_prefix(root)
            .map(|r| r.to_string_lossy().into_owned())
            .unwrap_or_else(|_| p.into_owned());
    }
    let home = dirs_home();
    if let Some(home) = home {
        let home_s = home.to_string_lossy();
        if p.as_ref() == home_s.as_ref() {
            return "~".into();
        }
        if p.starts_with(&(home_s.to_string() + std::path::MAIN_SEPARATOR_STR)) {
            return format!("~{}", &p[home_s.len()..]);
        }
    }
    p.into_owned()
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

pub fn read_text(path: &Path, root: &Path, errors: &mut Vec<String>) -> Option<String> {
    match std::fs::read(path) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(s) => Some(s),
            Err(_) => {
                errors.push(format!("{}: not UTF-8", shown(path, root)));
                None
            }
        },
        Err(_) => {
            errors.push(format!("{}: not UTF-8", shown(path, root)));
            None
        }
    }
}

/// urllib.parse.unquote (percent-decode; `+` stays `+`).
pub fn unquote_url(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let h1 = from_hex(bytes[i + 1]);
            let h2 = from_hex(bytes[i + 2]);
            if let (Some(a), Some(b)) = (h1, h2) {
                out.push((a << 4) | b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn from_hex(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Normpath like Python's os.path.normpath (POSIX).
pub fn normpath(path: &str) -> String {
    let mut stack: Vec<&str> = Vec::new();
    let absolute = path.starts_with('/');
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if absolute {
                    let _ = stack.pop();
                } else if stack.last().map(|s| *s != "..").unwrap_or(false) {
                    let _ = stack.pop();
                } else {
                    stack.push("..");
                }
            }
            other => stack.push(other),
        }
    }
    let mut out = if absolute {
        format!("/{}", stack.join("/"))
    } else {
        stack.join("/")
    };
    if out.is_empty() {
        out = if absolute { "/" } else { "." }.into();
    }
    // Collapse // except leading
    out
}

pub fn path_is_under(resolved: &str, base: &str) -> bool {
    resolved.starts_with(&(base.to_string() + "/"))
}

pub fn lexists(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok()
}

/// True when the environment key begins with the ASCII bytes `GIT_`
/// (matches shell `k.startswith("GIT_")` on the raw key, including
/// non-UTF-8 suffixes after that prefix).
pub fn os_key_has_git_prefix(key: &std::ffi::OsStr) -> bool {
    use std::os::unix::ffi::OsStrExt;
    key.as_bytes().starts_with(b"GIT_")
}

/// Process environment with `GIT_*` keys removed (OsString-safe; no UTF-8 panic).
/// Matches `scripts/check.sh` stripping `GIT_` before probing Git.
pub fn env_without_git_prefix() -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
    std::env::vars_os()
        .filter(|(k, _)| !os_key_has_git_prefix(k))
        .collect()
}

/// Shell-parity launch / timeout diagnostic for a failed Git subprocess.
pub fn git_did_not_run(err: &std::io::Error) -> String {
    if err.kind() == std::io::ErrorKind::NotFound {
        return "git did not run: [Errno 2] No such file or directory: 'git'".into();
    }
    format!("git did not run: {err}")
}

pub fn git_timed_out() -> String {
    "git did not run: Command 'git' timed out after 60 seconds".into()
}

type PipeResult = Result<Vec<u8>, String>;

/// Wait for a pipe-reader result until `deadline`.
/// Disconnected without a sent value is incomplete capture (not silent empty).
fn recv_until(
    rx: &std::sync::mpsc::Receiver<PipeResult>,
    deadline: std::time::Instant,
) -> Result<Vec<u8>, String> {
    use std::sync::mpsc::TryRecvError;
    use std::time::Duration;
    loop {
        match rx.try_recv() {
            Ok(Ok(buf)) => return Ok(buf),
            Ok(Err(e)) => return Err(e),
            Err(TryRecvError::Disconnected) => {
                return Err("git did not run: pipe capture incomplete".into());
            }
            Err(TryRecvError::Empty) => {
                if std::time::Instant::now() >= deadline {
                    return Err(git_timed_out());
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Prefer a real capture I/O diagnostic over a stream timeout, regardless of
/// which stream reported first. A stdout deadline must not hide stderr I/O failure.
fn prefer_capture_diagnostic(
    first_out_err: Option<String>,
    first_err_err: Option<String>,
) -> Option<String> {
    let is_timeout = |e: &str| e.contains("timed out");
    match (first_out_err, first_err_err) {
        (Some(out_e), Some(err_e)) => {
            let out_to = is_timeout(&out_e);
            let err_to = is_timeout(&err_e);
            if out_to && !err_to {
                Some(err_e)
            } else if err_to && !out_to {
                Some(out_e)
            } else {
                // Same class: keep stream order only as a tie-breaker.
                Some(out_e)
            }
        }
        (out_e, err_e) => out_e.or(err_e),
    }
}

extern "C" {
    fn setpgid(pid: Pid, pgid: Pid) -> i32;
    fn kill(pid: Pid, sig: i32) -> i32;
}
type Pid = i32;

fn kill_process_group(child_pid: u32) {
    let pgid = child_pid as i32;
    unsafe {
        let _ = kill(-pgid, 9); // SIGKILL process group
    }
}

fn git_timeout_limit() -> std::time::Duration {
    std::time::Duration::from_secs(60)
}


/// Run `cmd` with a 60s deadline covering process wait **and** stdout/stderr
/// capture; kill the process group and join readers on timeout or when a
/// direct-child exit leaves descendant-held pipes open (AG-R8). Capture I/O
/// errors propagate. Launch failures use [`git_did_not_run`].
fn run_command_timeout_with_limit(
    mut cmd: std::process::Command,
    limit: std::time::Duration,
) -> Result<std::process::Output, String> {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    use std::process::{ExitStatus, Stdio};
    use std::sync::mpsc;
    use std::time::Instant;

    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // New process group so timeout can reap descendants holding pipe writers.
    unsafe {
        cmd.pre_exec(|| {
            if setpgid(0, 0) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| git_did_not_run(&e))?;
    let child_pid = child.id();
    let mut stdout = match child.stdout.take() {
        Some(p) => p,
        None => {
            kill_process_group(child_pid);
            let _ = child.kill();
            let _ = child.wait();
            return Err("git did not run: missing stdout pipe".into());
        }
    };
    let mut stderr = match child.stderr.take() {
        Some(p) => p,
        None => {
            kill_process_group(child_pid);
            let _ = child.kill();
            let _ = child.wait();
            return Err("git did not run: missing stderr pipe".into());
        }
    };
    let (tx_out, rx_out) = mpsc::channel::<PipeResult>();
    let (tx_err, rx_err) = mpsc::channel::<PipeResult>();
    let out_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let res = stdout
            .read_to_end(&mut buf)
            .map(|_| buf)
            .map_err(|e| format!("git did not run: stdout capture failed: {e}"));
        let _ = tx_out.send(res);
    });
    let err_reader = std::thread::spawn(move || {
        let mut buf = Vec::new();
        let res = stderr
            .read_to_end(&mut buf)
            .map(|_| buf)
            .map_err(|e| format!("git did not run: stderr capture failed: {e}"));
        let _ = tx_err.send(res);
    });
    let deadline = Instant::now() + limit;
    let mut status: Option<ExitStatus> = None;
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(s)) => {
                status = Some(s);
                break;
            }
            Ok(None) => {
                if Instant::now() >= deadline {
                    kill_process_group(child_pid);
                    let _ = child.kill();
                    let _ = child.wait();
                    timed_out = true;
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => {
                kill_process_group(child_pid);
                let _ = child.kill();
                let _ = child.wait();
                // Keep wait-error cleanup bounded; a surviving descendant can keep
                // pipe writers open outside the original process group.
                let _ = recv_until(&rx_out, deadline);
                let _ = recv_until(&rx_err, deadline);
                return Err(git_did_not_run(&e));
            }
        }
    }
    // Direct-child exit can leave descendants holding inherited pipe writers
    // (AG-R8). Bound the drain; on incomplete capture kill the process group
    // and join readers so nothing owned keeps running.
    let mut out_res = recv_until(&rx_out, deadline);
    let mut err_res = recv_until(&rx_err, deadline);
    let first_out_err = out_res.as_ref().err().cloned();
    let first_err_err = err_res.as_ref().err().cloned();
    let capture_incomplete = out_res.is_err() || err_res.is_err();
    if timed_out || capture_incomplete {
        kill_process_group(child_pid);
        let join_deadline = Instant::now() + std::time::Duration::from_millis(500);
        if out_res.is_err() {
            out_res = recv_until(&rx_out, join_deadline);
        }
        if err_res.is_err() {
            err_res = recv_until(&rx_err, join_deadline);
        }
    }
    if timed_out || capture_incomplete {
        // Bound cleanup: do not block waiting for reader joins if descendants keep
        // inherited writers open outside the original process group.
        // Prefer an underlying capture I/O diagnostic over a stream/process timeout,
        // regardless of which stream hit the deadline first.
        if let Some(e) = prefer_capture_diagnostic(first_out_err, first_err_err) {
            return Err(e);
        }
        if timed_out {
            return Err(git_timed_out());
        }
        return Err("git did not run: pipe capture incomplete".into());
    }
    let _ = out_reader.join();
    let _ = err_reader.join();
    let stdout = out_res?;
    let stderr = err_res?;
    let status = status.ok_or_else(|| "git did not run: missing exit status".to_string())?;
    Ok(std::process::Output {
        status,
        stdout,
        stderr,
    })
}



pub fn run_command_timeout_60s(
    cmd: std::process::Command,
) -> Result<std::process::Output, String> {
    run_command_timeout_with_limit(cmd, git_timeout_limit())
}

#[doc(hidden)]
pub fn run_command_timeout_for_test(
    cmd: std::process::Command,
    limit: std::time::Duration,
) -> Result<std::process::Output, String> {
    run_command_timeout_with_limit(cmd, limit)
}
#[cfg(test)]
mod git_launch_tests {
    use super::{git_did_not_run, os_key_has_git_prefix};
    use std::ffi::OsStr;
    use std::io::{Error, ErrorKind};
    use std::os::unix::ffi::OsStringExt;

    #[test]
    fn missing_git_matches_shell_errno_form() {
        let err = Error::new(ErrorKind::NotFound, "ignored");
        assert_eq!(
            git_did_not_run(&err),
            "git did not run: [Errno 2] No such file or directory: 'git'"
        );
    }

    #[test]
    fn git_prefix_matches_raw_bytes_including_non_utf8_suffix() {
        assert!(os_key_has_git_prefix(OsStr::new("GIT_INDEX_FILE")));
        assert!(!os_key_has_git_prefix(OsStr::new("PATH")));
        let weird = std::ffi::OsString::from_vec(b"GIT_\xff".to_vec());
        assert!(os_key_has_git_prefix(&weird));
    }
}
