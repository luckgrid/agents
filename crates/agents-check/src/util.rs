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

type PipeResult = Result<Vec<u8>, CaptureErr>;

/// Typed capture failure so priority does not depend on error wording
/// (e.g. an I/O detail containing "Connection timed out").
#[derive(Debug, Clone, PartialEq, Eq)]
enum CaptureErr {
    Deadline,
    Io {
        stream: &'static str,
        detail: String,
    },
    Incomplete,
}

impl CaptureErr {
    fn is_io(&self) -> bool {
        matches!(self, CaptureErr::Io { .. })
    }

    fn into_message(self) -> String {
        match self {
            CaptureErr::Deadline => git_timed_out(),
            CaptureErr::Io { stream, detail } => {
                format!("git did not run: {stream} capture failed: {detail}")
            }
            CaptureErr::Incomplete => "git did not run: pipe capture incomplete".into(),
        }
    }
}

/// Wait for a pipe-reader result until `deadline`.
/// Disconnected without a sent value is incomplete capture (not silent empty).
fn recv_until(
    rx: &std::sync::mpsc::Receiver<PipeResult>,
    deadline: std::time::Instant,
) -> Result<Vec<u8>, CaptureErr> {
    use std::sync::mpsc::TryRecvError;
    use std::time::Duration;
    loop {
        match rx.try_recv() {
            Ok(Ok(buf)) => return Ok(buf),
            Ok(Err(e)) => return Err(e),
            Err(TryRecvError::Disconnected) => return Err(CaptureErr::Incomplete),
            Err(TryRecvError::Empty) => {
                if std::time::Instant::now() >= deadline {
                    return Err(CaptureErr::Deadline);
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}

/// Prefer a real capture I/O diagnostic over a stream/process deadline by type,
/// regardless of which stream reported first and regardless of error text.
fn prefer_capture_diagnostic(
    first_out_err: Option<CaptureErr>,
    first_err_err: Option<CaptureErr>,
) -> Option<CaptureErr> {
    match (first_out_err, first_err_err) {
        (Some(out_e), Some(err_e)) => {
            match (out_e.is_io(), err_e.is_io()) {
                (false, true) => Some(err_e),
                (true, false) => Some(out_e),
                // Same class: keep stream order only as a tie-breaker.
                _ => Some(out_e),
            }
        }
        (out_e, err_e) => out_e.or(err_e),
    }
}

extern "C" {
    fn setpgid(pid: Pid, pgid: Pid) -> i32;
    fn kill(pid: Pid, sig: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn poll(fds: *mut PollFd, nfds: LibcNfdsT, timeout: i32) -> i32;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
}
type Pid = i32;
type LibcNfdsT = usize;

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

const POLLIN: i16 = 0x1;
const POLLERR: i16 = 0x8;
const POLLHUP: i16 = 0x10;
const F_GETFL: i32 = 3;
const F_SETFL: i32 = 4;
const O_NONBLOCK: i32 = 0x800;

unsafe fn libc_fcntl(fd: i32, cmd: i32, arg: i32) -> i32 {
    fcntl(fd, cmd, arg)
}

unsafe fn libc_fcntl_get(fd: i32, cmd: i32) -> i32 {
    fcntl(fd, cmd)
}

fn kill_process_group(child_pid: u32) {
    let pgid = child_pid as i32;
    unsafe {
        let _ = kill(-pgid, 9); // SIGKILL process group
    }
}

fn git_timeout_limit() -> std::time::Duration {
    std::time::Duration::from_secs(60)
}

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

static ACTIVE_PIPE_READERS: AtomicUsize = AtomicUsize::new(0);

/// Test seam: live stdout/stderr capture reader threads.
#[doc(hidden)]
pub fn active_pipe_readers() -> usize {
    ACTIVE_PIPE_READERS.load(Ordering::SeqCst)
}

/// Cancel flag for a capture reader: checked between short poll intervals so
/// timeout cleanup can release the thread and then drop the read-end FD even
/// while an escaped descendant still holds the write end.
struct PipeReaderControl {
    cancel: Arc<AtomicBool>,
    once: OnceFd,
}

/// Close a capture-pipe read end at most once (after the reader has exited).
struct OnceFd {
    fd: i32,
    closed: Arc<AtomicBool>,
}

impl OnceFd {
    fn new(fd: i32) -> Self {
        Self {
            fd,
            closed: Arc::new(AtomicBool::new(false)),
        }
    }

    fn close(&self) {
        if !self.closed.swap(true, Ordering::SeqCst) {
            unsafe {
                let _ = close(self.fd);
            }
        }
    }
}

impl Clone for OnceFd {
    fn clone(&self) -> Self {
        Self {
            fd: self.fd,
            closed: Arc::clone(&self.closed),
        }
    }
}

impl Drop for OnceFd {
    fn drop(&mut self) {
        self.close();
    }
}

fn spawn_pipe_reader(
    pipe: impl std::os::fd::IntoRawFd,
    stream: &'static str,
    tx: std::sync::mpsc::Sender<PipeResult>,
) -> (std::thread::JoinHandle<()>, PipeReaderControl) {
    use std::io::{ErrorKind, Read};
    use std::fs::File;
    use std::mem::ManuallyDrop;
    use std::os::fd::FromRawFd;

    let fd = pipe.into_raw_fd();
    // Non-blocking reads paired with poll so cancel is observed promptly.
    unsafe {
        let flags = libc_fcntl_get(fd, F_GETFL);
        if flags >= 0 {
            let _ = libc_fcntl(fd, F_SETFL, flags | O_NONBLOCK);
        }
    }
    let once = OnceFd::new(fd);
    let cancel = Arc::new(AtomicBool::new(false));
    let once_reader = once.clone();
    let cancel_reader = Arc::clone(&cancel);
    let handle = std::thread::spawn(move || {
        ACTIVE_PIPE_READERS.fetch_add(1, Ordering::SeqCst);
        let _once_guard = once_reader;
        let mut file = ManuallyDrop::new(unsafe { File::from_raw_fd(fd) });
        let mut buf = Vec::new();
        let mut tmp = [0u8; 8192];
        let res = loop {
            if cancel_reader.load(Ordering::SeqCst) {
                break Err(CaptureErr::Incomplete);
            }
            let mut pfd = PollFd {
                fd,
                events: POLLIN | POLLHUP | POLLERR,
                revents: 0,
            };
            let pr = unsafe { poll(&mut pfd, 1, 50) };
            if cancel_reader.load(Ordering::SeqCst) {
                break Err(CaptureErr::Incomplete);
            }
            if pr < 0 {
                let err = std::io::Error::last_os_error();
                if err.kind() == ErrorKind::Interrupted {
                    continue;
                }
                break Err(CaptureErr::Io {
                    stream,
                    detail: err.to_string(),
                });
            }
            if pr == 0 {
                continue;
            }
            match file.read(&mut tmp) {
                Ok(0) => break Ok(buf),
                Ok(n) => buf.extend_from_slice(&tmp[..n]),
                Err(e) if e.kind() == ErrorKind::WouldBlock => continue,
                Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                Err(e) => {
                    break Err(CaptureErr::Io {
                        stream,
                        detail: e.to_string(),
                    })
                }
            }
        };
        let _ = tx.send(res);
        ACTIVE_PIPE_READERS.fetch_sub(1, Ordering::SeqCst);
    });
    (
        handle,
        PipeReaderControl {
            cancel,
            once,
        },
    )
}

fn cancel_and_release_readers(
    out: &PipeReaderControl,
    err: &PipeReaderControl,
    out_reader: std::thread::JoinHandle<()>,
    err_reader: std::thread::JoinHandle<()>,
    deadline: std::time::Instant,
) {
    out.cancel.store(true, Ordering::SeqCst);
    err.cancel.store(true, Ordering::SeqCst);
    wait_readers_quiet(deadline);
    // Readers have stopped using the FDs (or the wait bound elapsed); close.
    out.once.close();
    err.once.close();
    drop(out_reader);
    drop(err_reader);
}

fn wait_readers_quiet(deadline: std::time::Instant) {
    use std::time::Duration;
    while ACTIVE_PIPE_READERS.load(Ordering::SeqCst) > 0 {
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// Run `cmd` with a 60s deadline covering process wait **and** stdout/stderr
/// capture; kill the process group and release capture readers on timeout or
/// when a direct-child exit leaves descendant-held pipes open (AG-R8). Capture
/// I/O errors propagate with typed priority over deadlines. Launch failures use
/// [`git_did_not_run`].
fn run_command_timeout_with_limit(
    mut cmd: std::process::Command,
    limit: std::time::Duration,
) -> Result<std::process::Output, String> {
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
    let stdout = match child.stdout.take() {
        Some(p) => p,
        None => {
            kill_process_group(child_pid);
            let _ = child.kill();
            let _ = child.wait();
            return Err("git did not run: missing stdout pipe".into());
        }
    };
    let stderr = match child.stderr.take() {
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
    let (out_reader, out_ctl) = spawn_pipe_reader(stdout, "stdout", tx_out);
    let (err_reader, err_ctl) = spawn_pipe_reader(stderr, "stderr", tx_err);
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
                // Release readers even if a descendant retained a write end.
                cancel_and_release_readers(&out_ctl, &err_ctl, out_reader, err_reader, deadline);
                let _ = recv_until(&rx_out, deadline);
                let _ = recv_until(&rx_err, deadline);
                return Err(git_did_not_run(&e));
            }
        }
    }
    // Direct-child exit can leave descendants holding inherited pipe writers
    // (AG-R8). Bound the drain; on incomplete capture kill the process group,
    // close read ends so capture threads release FDs, then wait briefly.
    let out_res = recv_until(&rx_out, deadline);
    let err_res = recv_until(&rx_err, deadline);
    let first_out_err = out_res.as_ref().err().cloned();
    let first_err_err = err_res.as_ref().err().cloned();
    let capture_incomplete = out_res.is_err() || err_res.is_err();
    if timed_out || capture_incomplete {
        kill_process_group(child_pid);
        let join_deadline = Instant::now() + std::time::Duration::from_millis(500);
        // Cancel poll-loop readers, wait for them to exit, then drop read FDs.
        cancel_and_release_readers(&out_ctl, &err_ctl, out_reader, err_reader, join_deadline);
        // Drain any late sends; prefer diagnostics captured before cancel.
        if out_res.is_err() {
            let _ = recv_until(&rx_out, join_deadline);
        }
        if err_res.is_err() {
            let _ = recv_until(&rx_err, join_deadline);
        }
        let _ = (out_res, err_res);
        // Prefer an underlying capture I/O diagnostic over a stream/process
        // deadline by type, regardless of stream order or error wording.
        if let Some(e) = prefer_capture_diagnostic(first_out_err, first_err_err) {
            return Err(e.into_message());
        }
        if timed_out {
            return Err(git_timed_out());
        }
        return Err(CaptureErr::Incomplete.into_message());
    }
    let _ = out_reader.join();
    let _ = err_reader.join();
    let stdout = out_res.map_err(|e| e.into_message())?;
    let stderr = err_res.map_err(|e| e.into_message())?;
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

    #[test]
    fn stdout_deadline_does_not_mask_stderr_io_even_with_timed_out_wording() {
        use super::{prefer_capture_diagnostic, CaptureErr};
        let out = CaptureErr::Deadline;
        let err = CaptureErr::Io {
            stream: "stderr",
            detail: "Connection timed out".into(),
        };
        let chosen = prefer_capture_diagnostic(Some(out), Some(err)).expect("diag");
        assert!(chosen.is_io(), "typed I/O must beat deadline despite wording");
        let msg = chosen.into_message();
        assert!(msg.contains("stderr capture failed"), "{msg}");
        assert!(msg.contains("Connection timed out"), "{msg}");
    }
}
