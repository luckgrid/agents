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

/// Within one stream, a late cleanup I/O error beats an earlier deadline.
fn fold_stream_diagnostic(
    prior: Option<CaptureErr>,
    late: Option<CaptureErr>,
) -> Option<CaptureErr> {
    match (prior, late) {
        (Some(p), Some(l)) => {
            if l.is_io() && !p.is_io() {
                Some(l)
            } else {
                Some(p)
            }
        }
        (p, l) => p.or(l),
    }
}

/// Production cleanup path: receive any post-deadline reader results and fold
/// them into typed diagnostic selection. Discarding these receives would drop
/// late stream I/O (e.g. stderr "Connection timed out") behind a deadline.
fn drain_and_finalize_capture_errors(
    rx_out: &std::sync::mpsc::Receiver<PipeResult>,
    rx_err: &std::sync::mpsc::Receiver<PipeResult>,
    first_out_err: Option<CaptureErr>,
    first_err_err: Option<CaptureErr>,
    out_failed: bool,
    err_failed: bool,
    timed_out: bool,
    join_deadline: std::time::Instant,
) -> String {
    let late_out = if out_failed {
        recv_until(rx_out, join_deadline).err()
    } else {
        None
    };
    let late_err = if err_failed {
        recv_until(rx_err, join_deadline).err()
    } else {
        None
    };
    let out_diag = fold_stream_diagnostic(first_out_err, late_out);
    let err_diag = fold_stream_diagnostic(first_err_err, late_err);
    if let Some(e) = prefer_capture_diagnostic(out_diag, err_diag) {
        return e.into_message();
    }
    if timed_out {
        return git_timed_out();
    }
    CaptureErr::Incomplete.into_message()
}

extern "C" {
    fn setpgid(pid: Pid, pgid: Pid) -> i32;
    fn kill(pid: Pid, sig: i32) -> i32;
    fn poll(fds: *mut PollFd, nfds: LibcNfdsT, timeout: i32) -> i32;
    fn fcntl(fd: i32, cmd: i32, ...) -> i32;
    fn waitid(idtype: i32, id: u32, infop: *mut u8, options: i32) -> i32;
}
type Pid = i32;
type LibcNfdsT = usize;

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

// Hand-declared ABI values are only proven for these Linux targets (aarch64
// and x86_64 share the asm-generic fcntl/wait values); the unit tests below
// re-verify them against the running kernel. Any other target must not build
// with guessed constants.
#[cfg(not(all(
    target_os = "linux",
    any(target_arch = "aarch64", target_arch = "x86_64")
)))]
compile_error!("agents-check util ABI constants are verified for linux aarch64/x86_64 only");

const POLLIN: i16 = 0x1;
const POLLERR: i16 = 0x8;
const POLLHUP: i16 = 0x10;
const F_GETFL: i32 = 3;
const F_SETFL: i32 = 4;
const O_NONBLOCK: i32 = 0x800;
const P_PID: i32 = 1;
const WNOHANG: i32 = 1;
const WEXITED: i32 = 4;
const WNOWAIT: i32 = 0x0100_0000;
/// Byte offset of `si_pid` in Linux 64-bit `siginfo_t` for SIGCHLD.
const SI_PID_OFFSET: usize = 16;

/// Put `fd` in nonblocking mode; any failure is returned, never ignored.
fn set_nonblocking(fd: i32) -> std::io::Result<()> {
    unsafe {
        let flags = fcntl(fd, F_GETFL);
        if flags < 0 || fcntl(fd, F_SETFL, flags | O_NONBLOCK) < 0 {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

fn owned_pgid(pid: u32) -> Option<i32> {
    match i32::try_from(pid) {
        Ok(p) if p > 1 => Some(p),
        _ => None,
    }
}

/// SIGKILL the process group only with positive ownership evidence:
/// - `child.id()` is a usable pgid (>1), and
/// - `waitid(WNOWAIT)` still sees that pid (running or exited-unreaped).
///
/// ECHILD / other ownership loss: no signal; returns Err. Never signals a
/// numeric group after the leader has been reaped (no post-reap helper).
fn kill_owned_group(child: &std::process::Child) -> Result<(), String> {
    let pid = child.id();
    let Some(pgid) = owned_pgid(pid) else {
        return Err(format!("refusing group signal: invalid owned pid {pid}"));
    };
    match leader_exited_unreaped(pid) {
        Ok(_) => {
            // Ok(true): zombie pins pgid. Ok(false): still running under Child.
            let kr = unsafe { kill(-pgid, 9) };
            if kr != 0 {
                let err = std::io::Error::last_os_error();
                // ESRCH: group already empty after unreaped confirm — still Ok
                // only when waitid just saw the leader; otherwise report.
                if err.raw_os_error() == Some(3) {
                    // ESRCH
                    Ok(())
                } else {
                    Err(format!("group SIGKILL failed for pgid {pgid}: {err}"))
                }
            } else {
                Ok(())
            }
        }
        Err(e) => {
            let code = e.raw_os_error();
            if code == Some(10) {
                // ECHILD: no owned child remains; do not signal a recycled id.
                Err("child ownership lost (ECHILD); refusing group signal".into())
            } else if e.kind() == std::io::ErrorKind::Interrupted {
                Err(format!("waitid interrupted while confirming ownership: {e}"))
            } else {
                Err(format!("waitid ownership check failed: {e}"))
            }
        }
    }
}

#[repr(C, align(8))]
struct SigInfo([u8; 128]);

/// True once the direct child has exited but is still unreaped (WNOWAIT), so
/// its PID (and therefore its process group id) cannot be recycled yet.
fn leader_exited_unreaped(pid: u32) -> std::io::Result<bool> {
    let mut si = SigInfo([0; 128]);
    // Bound EINTR retries so ownership probes cannot spin past the caller's budget.
    const EINTR_BOUND: u32 = 64;
    let mut eintr = 0u32;
    loop {
        let rc = unsafe { waitid(P_PID, pid, si.0.as_mut_ptr(), WEXITED | WNOHANG | WNOWAIT) };
        if rc < 0 {
            let err = std::io::Error::last_os_error();
            if err.kind() == std::io::ErrorKind::Interrupted {
                eintr += 1;
                if eintr >= EINTR_BOUND {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::Interrupted,
                        format!("waitid EINTR exceeded {EINTR_BOUND} retries"),
                    ));
                }
                continue;
            }
            return Err(err);
        }
        let mut raw = [0u8; 4];
        raw.copy_from_slice(&si.0[SI_PID_OFFSET..SI_PID_OFFSET + 4]);
        return Ok(i32::from_ne_bytes(raw) == pid as i32);
    }
}

/// Kill the owned group and direct child, then reap under a bound (no
/// unbounded `wait`). Err means ownership could not be confirmed released.
fn kill_and_reap_bounded(
    child: &mut std::process::Child,
    bound: std::time::Duration,
) -> Result<std::process::ExitStatus, String> {
    let ownership = kill_owned_group(child);
    let _ = child.kill();
    match reap_bounded(child, bound) {
        Ok(s) => {
            ownership?;
            Ok(s)
        }
        Err(e) => {
            if let Err(o) = ownership {
                Err(format!("{e}; {o}"))
            } else {
                Err(e)
            }
        }
    }
}

fn reap_bounded(
    child: &mut std::process::Child,
    bound: std::time::Duration,
) -> Result<std::process::ExitStatus, String> {
    let start = std::time::Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(s)) => return Ok(s),
            Ok(None) => {
                if start.elapsed() >= bound {
                    return Err(format!("child not reaped within {bound:?}"));
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            Err(e) => return Err(format!("try_wait: {e}")),
        }
    }
}

const REAP_BOUND: std::time::Duration = std::time::Duration::from_secs(2);

#[cfg(test)]
mod reader_hold_gate {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    struct Hold {
        done_set: Arc<AtomicBool>,
        release: Arc<AtomicBool>,
    }

    static GATE: Mutex<Option<Hold>> = Mutex::new(None);

    /// Install a one-shot hold: after a reader stores `done`, it blocks until released.
    pub fn install() -> (Arc<AtomicBool>, Arc<AtomicBool>) {
        let done_set = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        *GATE.lock().expect("hold gate") = Some(Hold {
            done_set: Arc::clone(&done_set),
            release: Arc::clone(&release),
        });
        (done_set, release)
    }

    pub fn clear() {
        *GATE.lock().expect("hold gate") = None;
    }

    pub fn after_done() {
        let hold = {
            let mut g = GATE.lock().expect("hold gate");
            g.take()
        };
        let Some(hold) = hold else {
            return;
        };
        hold.done_set.store(true, Ordering::SeqCst);
        let start = Instant::now();
        while !hold.release.load(Ordering::SeqCst) {
            if start.elapsed() > Duration::from_secs(30) {
                break;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }
}

#[cfg(test)]
fn reader_hold_after_done_for_test() {
    reader_hold_gate::after_done();
}

/// Per-stream capture budget (R3-01b). Derived from permitted Git ops in
/// `scripts/check.sh` (rev-parse / ls-files / fixture init+add under 60s):
/// outputs are path-scale or empty placeholders. 1 MiB/stream is far above
/// those cases and still bounds runaway descendants. Overflow is explicit
/// failure — truncated validation data is never accepted as success.
pub const CAPTURE_MAX_BYTES: usize = 1_048_576;

/// Test seam: peek for an exited-but-unreaped child (see `leader_exited_unreaped`).
#[doc(hidden)]
pub fn leader_exited_unreaped_for_test(pid: u32) -> std::io::Result<bool> {
    leader_exited_unreaped(pid)
}

/// Test seam: bounded reap with the production bound.
#[doc(hidden)]
pub fn reap_bounded_for_test(
    child: &mut std::process::Child,
) -> Result<std::process::ExitStatus, String> {
    reap_bounded(child, REAP_BOUND)
}

fn git_timeout_limit() -> std::time::Duration {
    // Parity with scripts/check.sh subprocess.run(..., timeout=60).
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

/// Per-invocation reader handle: cancel only; the reader thread alone owns and
/// closes its pipe FD on exit (no shared OnceFd / cross-thread close).
struct PipeReader {
    cancel: Arc<AtomicBool>,
    done: Arc<AtomicBool>,
    /// Set when this reader ends with CaptureErr::Io (overflow, poll, etc.).
    io_failed: Arc<AtomicBool>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl PipeReader {
    fn cancel(&self) {
        self.cancel.store(true, Ordering::SeqCst);
    }

    fn finished(&self) -> bool {
        self.done.load(Ordering::SeqCst)
    }

    fn io_failed(&self) -> bool {
        self.io_failed.load(Ordering::SeqCst)
    }
}

fn spawn_pipe_reader<R>(
    pipe: R,
    stream: &'static str,
    tx: std::sync::mpsc::Sender<PipeResult>,
) -> PipeReader
where
    R: std::io::Read + std::os::fd::AsRawFd + Send + 'static,
{
    // Never enter the cancellation loop with a possibly blocking pipe.
    let nonblocking = set_nonblocking(pipe.as_raw_fd());
    spawn_pipe_reader_checked(pipe, stream, tx, nonblocking)
}

fn spawn_pipe_reader_checked<R>(
    mut pipe: R,
    stream: &'static str,
    tx: std::sync::mpsc::Sender<PipeResult>,
    nonblocking: std::io::Result<()>,
) -> PipeReader
where
    R: std::io::Read + std::os::fd::AsRawFd + Send + 'static,
{
    use std::io::ErrorKind;

    let fd = pipe.as_raw_fd();
    let cancel = Arc::new(AtomicBool::new(false));
    let done = Arc::new(AtomicBool::new(false));
    let io_failed = Arc::new(AtomicBool::new(false));
    let cancel_reader = Arc::clone(&cancel);
    let done_reader = Arc::clone(&done);
    let io_failed_reader = Arc::clone(&io_failed);
    let tx_fail = tx.clone();
    let handle = match std::thread::Builder::new().name(format!("pipe-{stream}")).spawn(move || {
        ACTIVE_PIPE_READERS.fetch_add(1, Ordering::SeqCst);
        let mut buf = Vec::new();
        let mut tmp = [0u8; 8192];
        let res = loop {
            if let Err(ref error) = nonblocking {
                break Err(CaptureErr::Io {
                    stream,
                    detail: format!("set nonblocking pipe: {error}"),
                });
            }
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
            match pipe.read(&mut tmp) {
                Ok(0) => break Ok(buf),
                Ok(n) => {
                    if buf.len().saturating_add(n) > CAPTURE_MAX_BYTES {
                        break Err(CaptureErr::Io {
                            stream,
                            detail: format!(
                                "capture overflow: exceeds {CAPTURE_MAX_BYTES} byte budget"
                            ),
                        });
                    }
                    buf.extend_from_slice(&tmp[..n]);
                }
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
        if matches!(&res, Err(CaptureErr::Io { .. })) {
            io_failed_reader.store(true, Ordering::SeqCst);
        }
        let _ = tx.send(res);
        // Sole ownership: dropping `pipe` closes this read end.
        drop(pipe);
        ACTIVE_PIPE_READERS.fetch_sub(1, Ordering::SeqCst);
        // done is the last signal before return; callers must not unbounded-join on it.
        done_reader.store(true, Ordering::SeqCst);
        #[cfg(test)]
        reader_hold_after_done_for_test();
    }) {
        Ok(h) => Some(h),
        Err(e) => {
            let _ = tx_fail.send(Err(CaptureErr::Io {
                stream,
                detail: format!("pipe reader thread spawn failed: {e}"),
            }));
            done.store(true, Ordering::SeqCst);
            None
        }
    };
    PipeReader {
        cancel,
        done,
        io_failed,
        handle,
    }
}

/// Join a reader handle without exceeding `deadline`.
///
/// Seeing `done` alone must not authorize an unbounded `JoinHandle::join`: the
/// worker can still be scheduled between storing the flag and exiting. A timed
/// rendezvous bounds the wait; on timeout the helper thread is detached and
/// release is reported unconfirmed.
fn join_handle_bounded(
    handle: std::thread::JoinHandle<()>,
    deadline: std::time::Instant,
) -> Result<(), String> {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = handle.join();
        let _ = tx.send(());
    });
    let remaining = deadline.saturating_duration_since(Instant::now());
    // Always allow a positive slice so a zero remaining does not block forever.
    let wait = if remaining.is_zero() {
        Duration::from_millis(1)
    } else {
        remaining
    };
    match rx.recv_timeout(wait) {
        Ok(()) => Ok(()),
        Err(_) => Err("capture reader join exceeded bound".into()),
    }
}

/// Cancel both readers for this invocation and wait for *their* completion
/// flags (not a process-global count alone) before returning.
/// Returns Err when a reader must be detached past the join bound (release
/// unconfirmed). Detached readers do not count as successful cleanup.
fn cancel_and_await_readers(
    out: &mut PipeReader,
    err: &mut PipeReader,
    deadline: std::time::Instant,
) -> Result<(), String> {
    use std::time::Duration;
    out.cancel();
    err.cancel();
    while !(out.finished() && err.finished()) {
        if std::time::Instant::now() >= deadline {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let mut detached = Vec::new();
    // Never unbounded-join on `done` alone; always bound the join itself.
    if let Some(h) = out.handle.take() {
        if out.finished() {
            if join_handle_bounded(h, deadline).is_err() {
                detached.push("stdout");
            }
        } else {
            drop(h);
            detached.push("stdout");
        }
    }
    if let Some(h) = err.handle.take() {
        if err.finished() {
            if join_handle_bounded(h, deadline).is_err() {
                detached.push("stderr");
            }
        } else {
            drop(h);
            detached.push("stderr");
        }
    }
    if detached.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "capture reader release unconfirmed (detached: {})",
            detached.join(",")
        ))
    }
}

/// Run `cmd` under `limit` covering: clock start → spawn return → child
/// execution → stdout/stderr capture → cancel/terminate → reap → reader
/// completion (R3-01a). Cleanup after the primary deadline may use an
/// additional explicit join bound (`REAP_BOUND`, 500ms reader join).
///
/// Platform limitation: Linux `fork`/`clone` inside `Command::spawn` is not
/// asynchronously cancellable from this process; the deadline is armed
/// *before* spawn and enforced immediately after spawn returns. A spawn that
/// never returns is outside the admitted interruptible surface.
///
/// Capture I/O errors propagate with typed priority over deadlines, including
/// I/O observed during cleanup. Launch failures use [`git_did_not_run`].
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
    // Arm the contract before spawn (spawn return is inside the budget).
    let deadline = Instant::now() + limit;
    let mut child = cmd.spawn().map_err(|e| git_did_not_run(&e))?;
    if Instant::now() >= deadline {
        return Err(match kill_and_reap_bounded(&mut child, REAP_BOUND) {
            Ok(_) => git_timed_out(),
            Err(e) => format!("{}; child ownership unconfirmed: {e}", git_timed_out()),
        });
    }
    let child_pid = child.id();
    let stdout = match child.stdout.take() {
        Some(p) => p,
        None => {
            let msg = match kill_and_reap_bounded(&mut child, REAP_BOUND) {
                Ok(_) => "git did not run: missing stdout pipe".into(),
                Err(e) => format!("git did not run: missing stdout pipe; {e}"),
            };
            return Err(msg);
        }
    };
    let stderr = match child.stderr.take() {
        Some(p) => p,
        None => {
            let msg = match kill_and_reap_bounded(&mut child, REAP_BOUND) {
                Ok(_) => "git did not run: missing stderr pipe".into(),
                Err(e) => format!("git did not run: missing stderr pipe; {e}"),
            };
            return Err(msg);
        }
    };
    let (tx_out, rx_out) = mpsc::channel::<PipeResult>();
    let (tx_err, rx_err) = mpsc::channel::<PipeResult>();
    let mut out_reader = spawn_pipe_reader(stdout, "stdout", tx_out);
    let mut err_reader = spawn_pipe_reader(stderr, "stderr", tx_err);
    let mut status: Option<ExitStatus> = None;
    let mut timed_out = false;
    let mut reap_err: Option<String> = None;
    loop {
        match leader_exited_unreaped(child_pid) {
            Ok(true) => {
                // Exited but unreaped: the zombie pins the pgid, so the group
                // signal reaches only our group. Then reap immediately.
                let observed_past_deadline = Instant::now() >= deadline;
                if let Err(e) = kill_owned_group(&child) {
                    reap_err = Some(e);
                }
                match reap_bounded(&mut child, REAP_BOUND) {
                    Ok(s) => {
                        if reap_err.is_none() && !observed_past_deadline {
                            status = Some(s);
                        }
                    }
                    Err(e) => {
                        reap_err = Some(match reap_err.take() {
                            None => e,
                            Some(o) => format!("{e}; {o}"),
                        });
                    }
                }
                if observed_past_deadline {
                    timed_out = true;
                }
                break;
            }
            Ok(false) => {
                if Instant::now() >= deadline {
                    if let Err(e) = kill_and_reap_bounded(&mut child, REAP_BOUND) {
                        reap_err = Some(e);
                    }
                    timed_out = true;
                    break;
                }
                // Capture Io (overflow, poll, etc.) while the leader still runs:
                // kill the group immediately so the peer reader cannot stall on a
                // write end held by the live child (R3 reader teardown).
                if out_reader.io_failed() || err_reader.io_failed() {
                    if let Err(e) = kill_and_reap_bounded(&mut child, REAP_BOUND) {
                        reap_err = Some(e);
                    }
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Err(e) => {
                let reaped = kill_and_reap_bounded(&mut child, REAP_BOUND);
                let readers = cancel_and_await_readers(&mut out_reader, &mut err_reader, deadline);
                let out_cap = recv_until(&rx_out, deadline);
                let err_cap = recv_until(&rx_err, deadline);
                let mut msg = git_did_not_run(&e);
                if let Err(re) = reaped {
                    msg = format!("{msg}; child ownership unconfirmed: {re}");
                }
                if let Err(rd) = readers {
                    msg = format!("{msg}; {rd}");
                }
                if let Err(c) = out_cap {
                    msg = format!("{msg}; {}", c.into_message());
                }
                if let Err(c) = err_cap {
                    msg = format!("{msg}; {}", c.into_message());
                }
                return Err(msg);
            }
        }
    }
    // Direct-child exit can leave descendants holding inherited pipe writers
    // (AG-R8). Bound the drain; cancel readers (sole FD owners) and fold any
    // I/O observed during cleanup into diagnostic selection.
    let out_res = recv_until(&rx_out, deadline);
    let err_res = recv_until(&rx_err, deadline);
    let first_out_err = out_res.as_ref().err().cloned();
    let first_err_err = err_res.as_ref().err().cloned();
    let capture_incomplete = out_res.is_err() || err_res.is_err();
    if timed_out || capture_incomplete {
        let join_deadline = Instant::now() + std::time::Duration::from_millis(500);
        let readers = cancel_and_await_readers(&mut out_reader, &mut err_reader, join_deadline);
        let out_failed = out_res.is_err();
        let err_failed = err_res.is_err();
        let _ = (out_res, err_res);
        let diag = drain_and_finalize_capture_errors(
            &rx_out,
            &rx_err,
            first_out_err,
            first_err_err,
            out_failed,
            err_failed,
            timed_out,
            join_deadline,
        );
        let mut msg = match reap_err {
            None => diag,
            Some(e) => format!("{diag}; child ownership unconfirmed: {e}"),
        };
        if let Err(rd) = readers {
            msg = format!("{msg}; {rd}");
        }
        return Err(msg);
    }
    // Bound success-path joins so a stuck reader cannot hang past REAP_BOUND.
    // Do not JoinHandle::join based on `done` alone (same rule as cancel path).
    let join_deadline = Instant::now() + REAP_BOUND;
    while !(out_reader.finished() && err_reader.finished()) {
        if Instant::now() >= join_deadline {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let readers = cancel_and_await_readers(&mut out_reader, &mut err_reader, join_deadline);
    if let Err(rd) = readers {
        return Err(format!(
            "git did not run: capture reader release unconfirmed on success path; {rd}"
        ));
    }
    let stdout = out_res.map_err(|e| e.into_message())?;
    let stderr = err_res.map_err(|e| e.into_message())?;
    if let Some(e) = reap_err {
        return Err(format!("git did not run: child ownership unconfirmed: {e}"));
    }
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

/// Deterministic exercise of the production cleanup receive path: initial
/// deadline on both streams, then a late stderr I/O result arrives and must be
/// selected. Fails if cleanup receives are discarded before finalize.
#[doc(hidden)]
pub fn cleanup_late_io_receive_for_test() -> String {
    use std::sync::mpsc;
    use std::time::{Duration, Instant};

    let (_tx_out, rx_out) = mpsc::channel::<PipeResult>();
    let (tx_err, rx_err) = mpsc::channel::<PipeResult>();

    let first_deadline = Instant::now() + Duration::from_millis(40);
    let first_out = recv_until(&rx_out, first_deadline);
    let first_err = recv_until(&rx_err, first_deadline);
    assert!(
        matches!(first_out, Err(CaptureErr::Deadline)),
        "expected initial stdout deadline, got {first_out:?}"
    );
    assert!(
        matches!(first_err, Err(CaptureErr::Deadline)),
        "expected initial stderr deadline, got {first_err:?}"
    );

    // Late I/O appears after the deadline observation (cleanup receive).
    tx_err
        .send(Err(CaptureErr::Io {
            stream: "stderr",
            detail: "Connection timed out".into(),
        }))
        .expect("late stderr send");

    let join_deadline = Instant::now() + Duration::from_millis(200);
    drain_and_finalize_capture_errors(
        &rx_out,
        &rx_err,
        first_out.err(),
        first_err.err(),
        true,
        true,
        true,
        join_deadline,
    )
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

    #[test]
    fn late_cleanup_io_beats_earlier_deadline_on_same_stream() {
        use super::{fold_stream_diagnostic, prefer_capture_diagnostic, CaptureErr};
        let out_diag = fold_stream_diagnostic(Some(CaptureErr::Deadline), None);
        let err_diag = fold_stream_diagnostic(
            Some(CaptureErr::Deadline),
            Some(CaptureErr::Io {
                stream: "stderr",
                detail: "Connection timed out".into(),
            }),
        );
        let chosen = prefer_capture_diagnostic(out_diag, err_diag).expect("diag");
        assert!(chosen.is_io(), "cleanup-path I/O must beat prior deadline");
        let msg = chosen.into_message();
        assert!(msg.contains("stderr capture failed"), "{msg}");
        assert!(msg.contains("Connection timed out"), "{msg}");
    }

    #[test]
    fn production_cleanup_receive_keeps_late_stderr_io() {
        use super::cleanup_late_io_receive_for_test;
        let msg = cleanup_late_io_receive_for_test();
        assert!(
            msg.contains("stderr capture failed"),
            "returned diagnostic must identify stderr stream, got {msg}"
        );
        assert!(
            msg.contains("Connection timed out"),
            "returned diagnostic must identify I/O cause, got {msg}"
        );
        assert!(
            !msg.contains("timed out after 60 seconds")
                || msg.contains("stderr capture failed"),
            "deadline must not win over late stderr I/O, got {msg}"
        );
    }

    #[test]
    fn nonblocking_flag_matches_kernel_abi() {
        use super::{set_nonblocking, O_NONBLOCK};
        use std::os::fd::AsRawFd;
        let (r, _w) = std::io::pipe().expect("pipe");
        let fd = r.as_raw_fd();
        let before = fdinfo_flags(fd);
        assert_eq!(before & O_NONBLOCK as u32, 0, "fresh pipe must block");
        set_nonblocking(fd).expect("set nonblocking");
        // /proc reports the kernel's own flag word (octal); the hardcoded
        // constant must be exactly the bit the kernel set.
        let after = fdinfo_flags(fd);
        assert_eq!(after, before | O_NONBLOCK as u32, "{before:o} -> {after:o}");
    }

    fn fdinfo_flags(fd: i32) -> u32 {
        let info = std::fs::read_to_string(format!("/proc/self/fdinfo/{fd}")).expect("fdinfo");
        let line = info.lines().find(|l| l.starts_with("flags:")).expect("flags");
        u32::from_str_radix(line["flags:".len()..].trim(), 8).expect("octal flags")
    }

    #[test]
    fn set_nonblocking_fails_on_invalid_fd() {
        assert!(super::set_nonblocking(-1).is_err());
    }

    struct NeverRead {
        fd: i32,
        read_called: std::sync::Arc<std::sync::atomic::AtomicBool>,
    }
    impl std::io::Read for NeverRead {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            self.read_called.store(true, std::sync::atomic::Ordering::SeqCst);
            Ok(0)
        }
    }
    impl std::os::fd::AsRawFd for NeverRead {
        fn as_raw_fd(&self) -> i32 {
            self.fd
        }
    }

    #[test]
    fn nonblocking_setup_failure_never_enters_read_loop_as_success() {
        use super::{spawn_pipe_reader, spawn_pipe_reader_checked, CaptureErr};
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::{mpsc, Arc};
        for use_real_setup in [false, true] {
            let called = Arc::new(AtomicBool::new(false));
            let pipe = NeverRead { fd: -1, read_called: Arc::clone(&called) };
            let (tx, rx) = mpsc::channel();
            let reader = if use_real_setup {
                spawn_pipe_reader(pipe, "stdout", tx)
            } else {
                let injected = Err(std::io::Error::from_raw_os_error(9));
                spawn_pipe_reader_checked(pipe, "stdout", tx, injected)
            };
            // Blocking recv: the reader always sends exactly one result.
            let res = rx.recv().expect("reader result");
            match res {
                Err(CaptureErr::Io { stream, detail }) => {
                    assert_eq!(stream, "stdout");
                    assert!(detail.contains("set nonblocking pipe"), "{detail}");
                }
                other => panic!("setup failure must be Io error, got {other:?}"),
            }
            assert!(!called.load(Ordering::SeqCst), "read loop was entered");
            let mut reader = reader;
            if let Some(h) = reader.handle.take() {
                h.join().expect("join");
            }
        }
    }
}

#[cfg(test)]
mod reader_join_bound_tests {
    use super::{
        cancel_and_await_readers, join_handle_bounded, reader_hold_gate, PipeReader, ACTIVE_PIPE_READERS,
    };
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    #[test]
    fn join_after_done_flag_stays_within_deadline() {
        // Reader sets done then stalls before exit; join must not block past deadline.
        let done = Arc::new(AtomicBool::new(false));
        let release = Arc::new(AtomicBool::new(false));
        let done_t = Arc::clone(&done);
        let release_t = Arc::clone(&release);
        let handle = std::thread::spawn(move || {
            done_t.store(true, Ordering::SeqCst);
            while !release_t.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(5));
            }
        });
        let wait_done = Instant::now() + Duration::from_secs(2);
        while !done.load(Ordering::SeqCst) {
            assert!(Instant::now() < wait_done, "done never set");
            std::thread::sleep(Duration::from_millis(5));
        }
        let start = Instant::now();
        let deadline = start + Duration::from_millis(80);
        let res = join_handle_bounded(handle, deadline);
        let elapsed = start.elapsed();
        assert!(res.is_err(), "expected join bound to fire while thread held");
        assert!(
            elapsed < Duration::from_millis(500),
            "join exceeded local bound: {elapsed:?}"
        );
        release.store(true, Ordering::SeqCst);
        // Give the helper join-thread a moment to finish after release.
        std::thread::sleep(Duration::from_millis(50));
    }

    #[test]
    fn cancel_and_await_does_not_unbounded_join_after_done() {
        reader_hold_gate::clear();
        let (done_set, release) = reader_hold_gate::install();
        let cancel = Arc::new(AtomicBool::new(false));
        let done = Arc::new(AtomicBool::new(false));
        let io_failed = Arc::new(AtomicBool::new(false));
        let cancel_t = Arc::clone(&cancel);
        let done_t = Arc::clone(&done);
        let handle = std::thread::spawn(move || {
            ACTIVE_PIPE_READERS.fetch_add(1, Ordering::SeqCst);
            // Simulate capture completing then holding after done (production order).
            let _ = cancel_t.load(Ordering::SeqCst);
            ACTIVE_PIPE_READERS.fetch_sub(1, Ordering::SeqCst);
            done_t.store(true, Ordering::SeqCst);
            reader_hold_gate::after_done();
        });
        let wait_done = Instant::now() + Duration::from_secs(2);
        while !done_set.load(Ordering::SeqCst) && !done.load(Ordering::SeqCst) {
            assert!(Instant::now() < wait_done, "reader never reached done hold");
            std::thread::sleep(Duration::from_millis(5));
        }
        // Ensure PipeReader.done matches the worker flag.
        // The worker stores into `done` then enter hold via install()'s one-shot gate.
        let mut out = PipeReader {
            cancel: Arc::clone(&cancel),
            done: Arc::clone(&done),
            io_failed,
            handle: Some(handle),
        };
        let mut err = PipeReader {
            cancel: Arc::new(AtomicBool::new(false)),
            done: Arc::new(AtomicBool::new(true)),
            io_failed: Arc::new(AtomicBool::new(false)),
            handle: None,
        };
        let start = Instant::now();
        let deadline = start + Duration::from_millis(100);
        let res = cancel_and_await_readers(&mut out, &mut err, deadline);
        let elapsed = start.elapsed();
        assert!(res.is_err(), "expected unconfirmed release while held after done");
        assert!(
            elapsed < Duration::from_millis(500),
            "cancel_and_await blocked past bound: {elapsed:?}"
        );
        release.store(true, Ordering::SeqCst);
        reader_hold_gate::clear();
        std::thread::sleep(Duration::from_millis(50));
    }
}
