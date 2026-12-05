//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.
//!
//! Fixture model (simplified):
//! - One test-only `current_exe` worker (`--exact __fixture_worker_entry`) with
//!   native sleeps and a finite lifetime.
//! - A test-owned `Child` is the sole canceller/reaper from spawn.
//! - Readiness and ACK use bounded polling of regular files.
//! - Registration stderr lands in a fixture-owned regular file.
//! - Retained-pipe: helper publishes FD identity; a finite holder dups both
//!   write ends, ACKs, and holds them while the helper exits and capture
//!   readers drain.
//! - Runners use shared revocable launch/cancel state with explicit start
//!   acknowledgement. Capture-path tests that touch the process-global reader
//!   count are serialized.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

const FIXTURE_ENV: &str = "AGENTS_CHECK_FIXTURE";
const WORKER_FILTER: &str = "__fixture_worker_entry";
const REAP_BOUND: Duration = Duration::from_secs(2);

/// Serialize tests that observe `active_pipe_readers()` (process-global).
static PIPE_READER_TEST_LOCK: Mutex<()> = Mutex::new(());

const PHASE_PENDING: u8 = 0;
const PHASE_RELEASED: u8 = 1;
const PHASE_CANCELLED: u8 = 2;

fn proc_exists(pid: i32) -> bool {
    Path::new("/proc").join(pid.to_string()).exists()
}

fn stamp(tag: &str) -> String {
    format!(
        "agents-check-{tag}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    )
}

fn poll_file_nonempty(path: &Path, bound: Duration) -> Result<String, String> {
    let start = Instant::now();
    while start.elapsed() < bound {
        if let Ok(s) = fs::read_to_string(path) {
            let t = s.trim();
            if !t.is_empty() {
                return Ok(t.to_string());
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Err(format!(
        "file {} not ready within {:?}",
        path.display(),
        bound
    ))
}

/// Kill + try_wait under an explicit deadline. Retains ownership in `child`
/// until exit is confirmed; never calls blocking `wait()`.
fn reap_child_deadline(
    child: &mut Option<std::process::Child>,
    bound: Duration,
) -> Result<(), String> {
    let Some(c) = child.as_mut() else {
        return Ok(());
    };
    match c.try_wait() {
        Ok(Some(_)) => {
            let _ = child.take();
            return Ok(());
        }
        Ok(None) => {}
        Err(e) => return Err(format!("try_wait before kill: {e}")),
    }
    match c.kill() {
        Ok(()) => {}
        Err(e) => match c.try_wait() {
            Ok(Some(_)) => {
                let _ = child.take();
                return Ok(());
            }
            Ok(None) => {
                return Err(format!("kill failed and child still running: {e}"));
            }
            Err(e2) => return Err(format!("kill failed ({e}); try_wait: {e2}")),
        },
    }
    let start = Instant::now();
    loop {
        match c.try_wait() {
            Ok(Some(_)) => {
                let _ = child.take();
                return Ok(());
            }
            Ok(None) => {
                if start.elapsed() >= bound {
                    return Err(format!("child not reaped within {bound:?} after kill"));
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => return Err(format!("try_wait after kill: {e}")),
        }
    }
}

fn fixture_command(mode: &str) -> Command {
    let mut cmd = Command::new(std::env::current_exe().expect("current_exe"));
    cmd.env(FIXTURE_ENV, mode)
        .args(["--exact", WORKER_FILTER, "--nocapture"]);
    cmd
}

#[test]
fn __fixture_worker_entry() {
    let Ok(mode) = std::env::var(FIXTURE_ENV) else {
        return;
    };
    let code = run_fixture_worker(&mode);
    std::process::exit(code);
}

fn run_fixture_worker(mode: &str) -> i32 {
    match mode {
        "sleeper" => worker_sleeper(),
        "regfail" => worker_regfail(),
        "retained_helper" => worker_retained_helper(false),
        "retained_helper_ignore_ack" => worker_retained_helper(true),
        "pipe_holder" => worker_pipe_holder(),
        other => {
            eprintln!("unknown fixture mode: {other}");
            2
        }
    }
}

fn worker_sleeper() -> i32 {
    let ready = std::env::var_os("READY_FILE").map(PathBuf::from);
    let delay_ms: u64 = std::env::var("READY_DELAY_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let life_ms: u64 = std::env::var("LIFE_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8000);

    if delay_ms > 0 {
        std::thread::sleep(Duration::from_millis(delay_ms));
    }
    if let Some(path) = ready {
        let pid = std::process::id().to_string();
        if let Err(e) = fs::write(&path, format!("{pid}\n")) {
            eprintln!("registration write failed: {e}");
            return 11;
        }
    }
    std::thread::sleep(Duration::from_millis(life_ms));
    0
}

fn worker_regfail() -> i32 {
    let ready = PathBuf::from(std::env::var_os("READY_FILE").expect("READY_FILE"));
    let pid = std::process::id().to_string();
    match fs::write(&ready, format!("{pid}\n")) {
        Ok(()) => {
            eprintln!("registration unexpectedly succeeded");
            10
        }
        Err(e) => {
            eprintln!("registration write failed: {e}");
            11
        }
    }
}

fn worker_retained_helper(ignore_ack: bool) -> i32 {
    let ready = PathBuf::from(std::env::var_os("READY_FILE").expect("READY_FILE"));
    let ack = PathBuf::from(std::env::var_os("ACK_FILE").expect("ACK_FILE"));
    let exit_marker = std::env::var_os("EXIT_MARKER").map(PathBuf::from);
    let ack_bound_ms: u64 = std::env::var("ACK_BOUND_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);
    let life_ms: u64 = std::env::var("LIFE_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8000);

    let pid = std::process::id();
    if let Err(e) = fs::write(&ready, format!("{pid}\n")) {
        eprintln!("ready publish failed: {e}");
        return 11;
    }

    if ignore_ack {
        // Deliberately ignore ACK: stay alive independently of the holder's ACK.
        std::thread::sleep(Duration::from_millis(life_ms));
        eprintln!("ignored ack; exited after independent lifetime");
        return 17;
    }

    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(ack_bound_ms) {
        if ack.is_file() {
            if let Ok(s) = fs::read_to_string(&ack) {
                if !s.trim().is_empty() {
                    if let Some(marker) = &exit_marker {
                        let _ = fs::write(marker, "acked_exit\n");
                    }
                    return 0;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    eprintln!("ack not observed within {ack_bound_ms}ms");
    14
}

fn worker_pipe_holder() -> i32 {
    let ready = PathBuf::from(std::env::var_os("READY_FILE").expect("READY_FILE"));
    let ack = PathBuf::from(std::env::var_os("ACK_FILE").expect("ACK_FILE"));
    let ready_bound_ms: u64 = std::env::var("READY_BOUND_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);
    let hold_ms: u64 = std::env::var("HOLD_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8000);

    let pid_s = match poll_file_nonempty(&ready, Duration::from_millis(ready_bound_ms)) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("missing readiness: {e}");
            return 13;
        }
    };
    let pid: i32 = match pid_s.parse() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("bad ready pid: {e}");
            return 13;
        }
    };

    let stdout_path = format!("/proc/{pid}/fd/1");
    let stderr_path = format!("/proc/{pid}/fd/2");
    let stdout_w = match File::options().read(true).write(true).open(&stdout_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("dup stdout failed: {e}");
            return 15;
        }
    };
    let stderr_w = match File::options().read(true).write(true).open(&stderr_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("dup stderr failed: {e}");
            return 15;
        }
    };

    if let Err(e) = fs::write(&ack, b"ok\n") {
        eprintln!("ack write failed: {e}");
        drop(stdout_w);
        drop(stderr_w);
        return 16;
    }

    std::thread::sleep(Duration::from_millis(hold_ms));
    drop(stdout_w);
    drop(stderr_w);
    0
}

#[derive(Clone, Debug)]
struct TeardownReceipt {
    writer_pid: Option<i32>,
    writers_gone: bool,
    note: String,
}

#[derive(Clone, Debug)]
struct LaunchOpts {
    ready_file: Option<PathBuf>,
    ready_delay_ms: u64,
    life_ms: u64,
    mode: &'static str,
    ack_file: Option<PathBuf>,
    exit_marker: Option<PathBuf>,
    ack_bound_ms: Option<u64>,
}

impl Default for LaunchOpts {
    fn default() -> Self {
        Self {
            ready_file: None,
            ready_delay_ms: 0,
            life_ms: 8000,
            mode: "sleeper",
            ack_file: None,
            exit_marker: None,
            ack_bound_ms: None,
        }
    }
}

/// Supervised fixture: sole `Child` owns cancel + reap from spawn.
struct LaunchHandle {
    child: Option<std::process::Child>,
    writer_pid: i32,
    ready_file: Option<PathBuf>,
    cleanup_log: PathBuf,
    stderr_path: PathBuf,
    cancel_confirmed: bool,
}

impl LaunchHandle {
    fn launch(opts: LaunchOpts, cleanup_log: PathBuf) -> Result<Self, String> {
        let stderr_path = cleanup_log.with_extension("stderr");
        let stderr_file = File::create(&stderr_path).map_err(|e| format!("stderr file: {e}"))?;

        let mut cmd = fixture_command(opts.mode);
        cmd.stdout(Stdio::null())
            .stderr(Stdio::from(stderr_file))
            .env("READY_DELAY_MS", opts.ready_delay_ms.to_string())
            .env("LIFE_MS", opts.life_ms.to_string());
        if let Some(path) = &opts.ready_file {
            cmd.env("READY_FILE", path);
        } else {
            cmd.env_remove("READY_FILE");
        }
        if let Some(path) = &opts.ack_file {
            cmd.env("ACK_FILE", path);
        }
        if let Some(path) = &opts.exit_marker {
            cmd.env("EXIT_MARKER", path);
        }
        if let Some(ms) = opts.ack_bound_ms {
            cmd.env("ACK_BOUND_MS", ms.to_string());
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("fixture spawn failed: {e}"))?;
        let writer_pid = child.id() as i32;

        Ok(Self {
            child: Some(child),
            writer_pid,
            ready_file: opts.ready_file,
            cleanup_log,
            stderr_path,
            cancel_confirmed: false,
        })
    }

    fn writer_pid(&self) -> i32 {
        self.writer_pid
    }

    fn is_running(&mut self) -> bool {
        let Some(child) = self.child.as_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(None) => true,
            Ok(Some(_)) => {
                let _ = self.child.take();
                false
            }
            Err(_) => false,
        }
    }

    fn read_stderr(&self) -> String {
        fs::read_to_string(&self.stderr_path).unwrap_or_default()
    }

    fn write_receipt(&self, receipt: &TeardownReceipt) {
        let pid = receipt
            .writer_pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "none".into());
        let line = format!(
            "cleanup note={} pid={} writers_gone={}\n",
            receipt.note, pid, receipt.writers_gone
        );
        let _ = fs::write(&self.cleanup_log, line);
    }

    fn wait_ready(&mut self, bound: Duration) -> Result<(), String> {
        let Some(path) = &self.ready_file else {
            return Ok(());
        };
        let path = path.clone();
        let start = Instant::now();
        while start.elapsed() < bound {
            if path.is_file() {
                if let Ok(s) = fs::read_to_string(&path) {
                    if !s.trim().is_empty() {
                        return Ok(());
                    }
                }
            }
            if !self.is_running() {
                return Err(format!(
                    "writer exited before readiness; stderr={}",
                    self.read_stderr()
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        Err(format!("readiness not observed within {bound:?}"))
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        let pid = self.writer_pid;
        reap_child_deadline(&mut self.child, REAP_BOUND).map_err(|e| {
            format!(
                "teardown reap failed: {e}; stderr={}",
                self.read_stderr()
            )
        })?;
        let writers_gone = !proc_exists(pid);
        let receipt = TeardownReceipt {
            writer_pid: Some(pid),
            writers_gone,
            note: note.to_string(),
        };
        self.write_receipt(&receipt);
        if !writers_gone {
            return Err(format!(
                "teardown incomplete: writer pid {pid} still alive; stderr={}",
                self.read_stderr()
            ));
        }
        self.cancel_confirmed = true;
        if let Some(path) = &self.ready_file {
            let _ = fs::remove_file(path);
        }
        Ok(receipt)
    }

    fn wait_exit_status(&mut self, expect: i32, bound: Duration) -> Result<String, String> {
        let start = Instant::now();
        loop {
            let child = self
                .child
                .as_mut()
                .ok_or_else(|| "no child to wait on".to_string())?;
            match child.try_wait() {
                Ok(Some(status)) => {
                    let _ = self.child.take();
                    self.cancel_confirmed = true;
                    let stderr = self.read_stderr();
                    let code = status.code();
                    if code == Some(expect) {
                        return Ok(stderr);
                    }
                    return Err(format!(
                        "expected exit {expect}, got {code:?}; stderr={stderr}"
                    ));
                }
                Ok(None) => {
                    if start.elapsed() >= bound {
                        let stderr = self.read_stderr();
                        let tear = self.teardown("regfail_timeout_reap");
                        return Err(match tear {
                            Ok(r) => format!(
                                "child did not exit {expect} within {bound:?}; teardown ok note={}; stderr={stderr}",
                                r.note
                            ),
                            Err(e) => format!(
                                "child did not exit {expect} within {bound:?}; teardown failed: {e}; stderr={stderr}"
                            ),
                        });
                    }
                    std::thread::sleep(Duration::from_millis(15));
                }
                Err(e) => {
                    let stderr = self.read_stderr();
                    let _ = self.teardown("try_wait_error_reap");
                    return Err(format!("try_wait: {e}; stderr={stderr}"));
                }
            }
        }
    }
}

impl Drop for LaunchHandle {
    fn drop(&mut self) {
        if !self.cancel_confirmed {
            let _ = reap_child_deadline(&mut self.child, REAP_BOUND);
        }
        if let Some(path) = &self.ready_file {
            let _ = fs::remove_file(path);
        }
    }
}

struct PipeWriterChild {
    child: Option<std::process::Child>,
    writer_pid: i32,
    cleanup_log: PathBuf,
    stderr_path: PathBuf,
    cancel_confirmed: bool,
}

impl PipeWriterChild {
    fn spawn(
        ready: &Path,
        ack: &Path,
        cleanup_log: PathBuf,
        ready_bound_ms: u64,
        hold_ms: u64,
    ) -> Result<Self, String> {
        let stderr_path = cleanup_log.with_extension("holder.stderr");
        let stderr_file = File::create(&stderr_path).map_err(|e| format!("holder stderr: {e}"))?;
        let mut cmd = fixture_command("pipe_holder");
        cmd.stdout(Stdio::null())
            .stderr(Stdio::from(stderr_file))
            .env("READY_FILE", ready)
            .env("ACK_FILE", ack)
            .env("READY_BOUND_MS", ready_bound_ms.to_string())
            .env("HOLD_MS", hold_ms.to_string());
        let child = cmd
            .spawn()
            .map_err(|e| format!("pipe_holder spawn failed: {e}"))?;
        let writer_pid = child.id() as i32;
        Ok(Self {
            child: Some(child),
            writer_pid,
            cleanup_log,
            stderr_path,
            cancel_confirmed: false,
        })
    }

    fn is_running(&mut self) -> bool {
        let Some(child) = self.child.as_mut() else {
            return false;
        };
        match child.try_wait() {
            Ok(None) => true,
            Ok(Some(_)) => {
                let _ = self.child.take();
                false
            }
            Err(_) => false,
        }
    }

    fn read_stderr(&self) -> String {
        fs::read_to_string(&self.stderr_path).unwrap_or_default()
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        let pid = self.writer_pid;
        reap_child_deadline(&mut self.child, REAP_BOUND).map_err(|e| {
            format!(
                "holder teardown reap failed: {e}; stderr={}",
                self.read_stderr()
            )
        })?;
        let writers_gone = !proc_exists(pid);
        let receipt = TeardownReceipt {
            writer_pid: Some(pid),
            writers_gone,
            note: note.to_string(),
        };
        let line = format!(
            "cleanup note={} pid={} writers_gone={}\n",
            receipt.note, pid, receipt.writers_gone
        );
        let _ = fs::write(&self.cleanup_log, line);
        if !writers_gone {
            return Err(format!(
                "pipe holder teardown incomplete; stderr={}",
                self.read_stderr()
            ));
        }
        self.cancel_confirmed = true;
        Ok(receipt)
    }
}

impl Drop for PipeWriterChild {
    fn drop(&mut self) {
        if !self.cancel_confirmed {
            let _ = reap_child_deadline(&mut self.child, REAP_BOUND);
        }
    }
}

#[derive(Debug)]
enum RunnerDone {
    CancelledBeforeLaunch,
    CancelledInFlight,
    Finished {
        result: Result<std::process::Output, String>,
        elapsed: Duration,
    },
}

struct SharedLaunch {
    phase: AtomicU8,
    cancel_work: AtomicBool,
}

impl SharedLaunch {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            phase: AtomicU8::new(PHASE_PENDING),
            cancel_work: AtomicBool::new(false),
        })
    }

    fn release(&self) -> Result<(), String> {
        match self.phase.compare_exchange(
            PHASE_PENDING,
            PHASE_RELEASED,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            Ok(_) => Ok(()),
            Err(PHASE_CANCELLED) => Err("launch already cancelled".into()),
            Err(PHASE_RELEASED) => Err("launch already released".into()),
            Err(other) => Err(format!("unexpected launch phase {other}")),
        }
    }

    /// Revoke a pending launch, or signal in-flight work to stop.
    fn cancel(&self) {
        match self.phase.compare_exchange(
            PHASE_PENDING,
            PHASE_CANCELLED,
            Ordering::SeqCst,
            Ordering::SeqCst,
        ) {
            Ok(_) => {}
            Err(PHASE_RELEASED) => {
                self.cancel_work.store(true, Ordering::SeqCst);
            }
            Err(_) => {
                self.cancel_work.store(true, Ordering::SeqCst);
            }
        }
    }

    fn wait_until_go_or_cancel(&self) -> bool {
        loop {
            match self.phase.load(Ordering::SeqCst) {
                PHASE_CANCELLED => return false,
                PHASE_RELEASED => return true,
                _ => std::thread::sleep(Duration::from_millis(5)),
            }
        }
    }
}

struct GatedRunner {
    shared: Arc<SharedLaunch>,
    start_rx: mpsc::Receiver<()>,
    done_rx: mpsc::Receiver<RunnerDone>,
    join: Option<std::thread::JoinHandle<()>>,
    started: bool,
    finished: bool,
}

impl GatedRunner {
    fn spawn_command(cmd: Command, limit: Duration) -> Self {
        let shared = SharedLaunch::new();
        let shared_thread = Arc::clone(&shared);
        let (start_tx, start_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let join = std::thread::spawn(move || {
            if !shared_thread.wait_until_go_or_cancel() {
                let _ = done_tx.send(RunnerDone::CancelledBeforeLaunch);
                return;
            }
            let _ = start_tx.send(());
            let start = Instant::now();
            let result = run_command_timeout_for_test(cmd, limit);
            let _ = done_tx.send(RunnerDone::Finished {
                result,
                elapsed: start.elapsed(),
            });
        });
        Self {
            shared,
            start_rx,
            done_rx,
            join: Some(join),
            started: false,
            finished: false,
        }
    }

    fn spawn_stall(stall: Duration) -> Self {
        let shared = SharedLaunch::new();
        let shared_thread = Arc::clone(&shared);
        let (start_tx, start_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let join = std::thread::spawn(move || {
            if !shared_thread.wait_until_go_or_cancel() {
                let _ = done_tx.send(RunnerDone::CancelledBeforeLaunch);
                return;
            }
            let _ = start_tx.send(());
            let start = Instant::now();
            while start.elapsed() < stall {
                if shared_thread.cancel_work.load(Ordering::SeqCst) {
                    let _ = done_tx.send(RunnerDone::CancelledInFlight);
                    return;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            let _ = done_tx.send(RunnerDone::Finished {
                result: Err("stalled".into()),
                elapsed: start.elapsed(),
            });
        });
        Self {
            shared,
            start_rx,
            done_rx,
            join: Some(join),
            started: false,
            finished: false,
        }
    }

    fn release_launch(&self) -> Result<(), String> {
        self.shared.release()
    }

    fn request_cancel(&self) {
        self.shared.cancel();
    }

    fn wait_start_ack(&mut self, bound: Duration) -> Result<(), String> {
        let start = Instant::now();
        loop {
            match self.start_rx.try_recv() {
                Ok(()) => {
                    self.started = true;
                    return Ok(());
                }
                Err(mpsc::TryRecvError::Empty) => {
                    if start.elapsed() >= bound {
                        return Err(format!("runner start not acknowledged within {bound:?}"));
                    }
                    // Also surface early cancellation.
                    if let Ok(Some(done)) = self.try_recv() {
                        return Err(format!("runner ended before start ack: {done:?}"));
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    return Err("start-ack channel disconnected".into());
                }
            }
        }
    }

    fn try_recv(&mut self) -> Result<Option<RunnerDone>, String> {
        match self.done_rx.try_recv() {
            Ok(done) => {
                self.finished = true;
                Ok(Some(done))
            }
            Err(mpsc::TryRecvError::Empty) => Ok(None),
            Err(mpsc::TryRecvError::Disconnected) => {
                Err("runner disconnected before completion acknowledgement".into())
            }
        }
    }

    fn wait_finished(&mut self, bound: Duration) -> Result<RunnerDone, String> {
        let start = Instant::now();
        loop {
            if let Some(done) = self.try_recv()? {
                if let Some(j) = self.join.take() {
                    let _ = j.join();
                }
                return Ok(done);
            }
            if start.elapsed() >= bound {
                return Err(format!(
                    "runner completion not confirmed within {bound:?}"
                ));
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for GatedRunner {
    fn drop(&mut self) {
        self.request_cancel();
        if !self.finished {
            let _ = self.wait_finished(REAP_BOUND);
        } else if let Some(j) = self.join.take() {
            let _ = j.join();
        }
    }
}

fn await_watchdog_after_start(
    runner: &mut GatedRunner,
    teardown: &mut dyn FnMut(&str) -> Result<TeardownReceipt, String>,
    start: Instant,
    helper_bound: Duration,
    runner_confirm_bound: Duration,
) -> Result<(Result<std::process::Output, String>, Duration), String> {
    loop {
        match runner.try_recv()? {
            Some(RunnerDone::Finished { result, elapsed }) => return Ok((result, elapsed)),
            Some(other) => {
                return Err(format!("runner ended unexpectedly during await: {other:?}"));
            }
            None => {
                if start.elapsed() >= helper_bound {
                    let receipt = teardown("watchdog_reap_before_failure")?;
                    assert!(
                        receipt.writers_gone,
                        "writers must be gone when failure returns"
                    );
                    runner.request_cancel();
                    match runner.wait_finished(runner_confirm_bound) {
                        Ok(_) => {}
                        Err(e) => {
                            return Err(format!(
                                "cleanup failure: writers reaped but runner confirmation missing: {e}"
                            ));
                        }
                    }
                    return Err(format!(
                        "helper hung beyond {:?}; writers reaped before failure report; runner confirmed",
                        helper_bound
                    ));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
        }
    }
}

fn wait_readers_idle(bound: Duration) -> Result<(), String> {
    let start = Instant::now();
    while active_pipe_readers() > 0 {
        if start.elapsed() >= bound {
            return Err(format!(
                "readers still active ({}) after {:?}",
                active_pipe_readers(),
                bound
            ));
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    Ok(())
}

#[test]
fn retained_pipe_reader_lifetime_is_bounded() {
    let _serial = PIPE_READER_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let s = stamp("descendant");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready = dir.join("ready");
    let ack = dir.join("ack");
    let exit_marker = dir.join("acked_exit");
    let cleanup_log = dir.join("cleanup");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&exit_marker);
    let _ = fs::remove_file(&cleanup_log);

    let mut holder =
        PipeWriterChild::spawn(&ready, &ack, cleanup_log.clone(), 2000, 8000).expect("holder");

    let command_limit = Duration::from_secs(3);
    let mut cmd = fixture_command("retained_helper");
    cmd.env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("EXIT_MARKER", &exit_marker)
        .env("ACK_BOUND_MS", "2000");

    let mut runner = GatedRunner::spawn_command(cmd, command_limit);
    let launch_start = Instant::now();
    runner.release_launch().expect("release");
    runner
        .wait_start_ack(Duration::from_secs(2))
        .expect("start ack");

    let helper_pid: i32 = poll_file_nonempty(&ready, Duration::from_secs(2))
        .expect("helper ready")
        .parse()
        .expect("pid");
    poll_file_nonempty(&ack, Duration::from_secs(2)).expect("holder ACK (both ends acquired)");

    // Milestone: helper PID reaped while runner still awaits capture, before
    // the runner deadline, while the holder keeps both write ends open.
    let mut saw_predeadline_reap = false;
    let observe_bound = command_limit
        .checked_sub(Duration::from_millis(400))
        .unwrap_or(Duration::from_millis(500));
    while launch_start.elapsed() < observe_bound {
        let runner_pending = matches!(runner.try_recv().expect("recv"), None);
        if !proc_exists(helper_pid) && runner_pending && holder.is_running() {
            saw_predeadline_reap = true;
            break;
        }
        if !runner_pending {
            panic!("runner finished before pre-deadline helper-reap milestone");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        saw_predeadline_reap,
        "helper {helper_pid} must be reaped while capture still awaits and before runner deadline; holder_alive={} marker={}",
        holder.is_running(),
        exit_marker.exists()
    );
    assert!(
        holder.is_running(),
        "holder must keep both write ends open through pre-deadline reap; stderr={}",
        holder.read_stderr()
    );

    let done = runner
        .wait_finished(Duration::from_secs(5))
        .expect("runner completes after capture await");
    let RunnerDone::Finished { result, elapsed } = done else {
        panic!("unexpected runner done: {done:?}");
    };
    let err = result.expect_err("capture must fail while holder keeps pipes open");
    assert!(
        err.contains("timed out") || err.contains("capture") || err.contains("incomplete"),
        "unexpected error: {err}"
    );
    assert!(elapsed <= command_limit + Duration::from_millis(500));

    // Reader cleanup after capture returns, while the holder still holds writes.
    wait_readers_idle(Duration::from_millis(800)).expect("readers drain while holder alive");
    assert!(
        holder.is_running(),
        "holder must still be alive after reader cleanup; stderr={}",
        holder.read_stderr()
    );

    let receipt = holder.teardown("normal_path_reap").expect("close via kill");
    assert!(receipt.writers_gone);
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(evidence.contains("writers_gone=true"), "{evidence}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn retained_helper_ack_timeout_exits_14() {
    let s = stamp("ack-timeout");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready = dir.join("ready");
    let ack = dir.join("ack");
    let exit_marker = dir.join("acked_exit");
    let cleanup_log = dir.join("cleanup");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&exit_marker);

    // Child is under LaunchHandle (bounded reaper) immediately on spawn.
    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 0,
            life_ms: 8000,
            mode: "retained_helper",
            ack_file: Some(ack.clone()),
            exit_marker: Some(exit_marker.clone()),
            ack_bound_ms: Some(200),
        },
        cleanup_log,
    )
    .expect("spawn under guard");
    let helper_pid = launch.writer_pid();

    launch
        .wait_ready(Duration::from_secs(2))
        .expect("observe readiness");
    assert!(!ack.exists(), "ACK must be withheld");

    let stderr = launch
        .wait_exit_status(14, Duration::from_secs(2))
        .expect("ACK timeout exits 14 under bounded guard");
    assert!(
        stderr.contains("ack not observed"),
        "stderr diagnostic missing: {stderr}"
    );
    assert!(!exit_marker.exists(), "no acked_exit when ACK withheld");
    assert!(!proc_exists(helper_pid), "helper must be reaped");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn retained_pipe_missing_readiness_is_bounded() {
    let s = stamp("missing-ready-holder");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready = dir.join("ready");
    let ack = dir.join("ack");
    let cleanup_log = dir.join("cleanup");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);

    let mut holder =
        PipeWriterChild::spawn(&ready, &ack, cleanup_log.clone(), 150, 8000).expect("holder");
    let start = Instant::now();
    while holder.is_running() && start.elapsed() < Duration::from_secs(3) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(
        !holder.is_running(),
        "holder must exit on missing readiness; stderr={}",
        holder.read_stderr()
    );
    let stderr = holder.read_stderr();
    assert!(stderr.contains("missing readiness"), "stderr={stderr}");
    let receipt = holder.teardown("missing_ready_holder").expect("reap exited");
    assert!(receipt.writers_gone);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn retained_pipe_ignored_ack_cannot_meet_predeadline_exit() {
    let _serial = PIPE_READER_TEST_LOCK
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let s = stamp("ignore-ack-neg");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready = dir.join("ready");
    let ack = dir.join("ack");
    let exit_marker = dir.join("acked_exit");
    let cleanup_log = dir.join("cleanup");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&exit_marker);

    // Same holder setup: acquires both write ends and sends ACK.
    let mut holder =
        PipeWriterChild::spawn(&ready, &ack, cleanup_log.clone(), 2000, 8000).expect("holder");

    let command_limit = Duration::from_secs(2);
    let mut cmd = fixture_command("retained_helper_ignore_ack");
    cmd.env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("EXIT_MARKER", &exit_marker)
        .env("LIFE_MS", "8000");

    let mut runner = GatedRunner::spawn_command(cmd, command_limit);
    let launch_start = Instant::now();
    runner.release_launch().expect("release");
    runner
        .wait_start_ack(Duration::from_secs(2))
        .expect("start ack");

    let helper_pid: i32 = poll_file_nonempty(&ready, Duration::from_secs(2))
        .expect("helper ready")
        .parse()
        .expect("pid");
    poll_file_nonempty(&ack, Duration::from_secs(2)).expect("holder ACK sent");

    // Positive milestone must NOT hold: helper ignores ACK and stays alive
    // through the pre-deadline window while capture awaits.
    let observe_bound = command_limit
        .checked_sub(Duration::from_millis(300))
        .unwrap_or(Duration::from_millis(400));
    let mut saw_predeadline_reap = false;
    while launch_start.elapsed() < observe_bound {
        let runner_pending = matches!(runner.try_recv().expect("recv"), None);
        if !proc_exists(helper_pid) && runner_pending && holder.is_running() {
            saw_predeadline_reap = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        !saw_predeadline_reap,
        "ignored-ACK helper must not meet positive pre-deadline exit assertion"
    );
    assert!(
        proc_exists(helper_pid) || !holder.is_running() || runner.finished,
        "helper should still be alive pre-deadline (or race already past); pid={helper_pid}"
    );
    assert!(!exit_marker.exists(), "ignore-ack must not write acked_exit");

    let _ = runner.wait_finished(Duration::from_secs(4));
    let _ = holder.teardown("ignore_ack_cleanup");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn gated_runner_cancel_before_launch() {
    let mut runner = GatedRunner::spawn_stall(Duration::from_secs(30));
    // Revoke while still pending — must not start.
    runner.request_cancel();
    let done = runner
        .wait_finished(Duration::from_secs(2))
        .expect("cancelled before launch");
    assert!(
        matches!(done, RunnerDone::CancelledBeforeLaunch),
        "expected CancelledBeforeLaunch, got {done:?}"
    );
    assert!(!runner.started);
}

#[test]
fn watchdog_teardown_before_failure_with_delayed_registration() {
    let s = stamp("watchdog-delay");
    let ready = std::env::temp_dir().join(format!("{s}.ready"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 5000,
            life_ms: 8000,
            mode: "sleeper",
            ..LaunchOpts::default()
        },
        cleanup_log.clone(),
    )
    .expect("spawn-owned launch");
    assert!(!ready.exists(), "registration still pending");
    let known = launch.writer_pid();
    assert!(launch.is_running());

    let mut runner = GatedRunner::spawn_stall(Duration::from_secs(30));
    runner.release_launch().expect("release");
    // Witnessed start before the watchdog clock matters.
    runner
        .wait_start_ack(Duration::from_secs(2))
        .expect("stall runner started");
    let start = Instant::now();
    let mut teardown = |note: &str| launch.teardown(note);
    let err = await_watchdog_after_start(
        &mut runner,
        &mut teardown,
        start,
        Duration::from_millis(150),
        Duration::from_secs(2),
    )
    .expect_err("watchdog must fire");
    assert!(
        err.contains("reaped before failure report") && err.contains("runner confirmed"),
        "failure must follow teardown with runner confirmation: {err}"
    );
    assert!(!proc_exists(known), "writer {known} gone when failure returns");
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains(&format!("pid={known}"))
            && evidence.contains("watchdog_reap_before_failure")
            && evidence.contains("writers_gone=true"),
        "{evidence}"
    );
}

#[test]
fn drop_cancels_pending_registration_from_spawn() {
    let s = stamp("drop-pending");
    let ready = std::env::temp_dir().join(format!("{s}.ready"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 5000,
            life_ms: 8000,
            mode: "sleeper",
            ..LaunchOpts::default()
        },
        cleanup_log,
    )
    .expect("spawn");
    let known = launch.writer_pid();
    assert!(proc_exists(known));
    assert!(!ready.exists());
    drop(launch);
    assert!(!proc_exists(known), "Drop must cancel spawn-owned writer");
}

#[test]
fn teardown_during_pending_launch_window() {
    let s = stamp("pending-teardown");
    let ready = std::env::temp_dir().join(format!("{s}.ready"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 5000,
            life_ms: 8000,
            mode: "sleeper",
            ..LaunchOpts::default()
        },
        cleanup_log,
    )
    .expect("spawn");
    let known = launch.writer_pid();
    assert!(!ready.exists());
    let receipt = launch
        .teardown("pending_launch_window")
        .expect("teardown without readiness");
    assert_eq!(receipt.writer_pid, Some(known));
    assert!(receipt.writers_gone);
}

#[test]
fn missing_readiness_does_not_block_teardown() {
    let s = stamp("missing-ready");
    let ready = std::env::temp_dir().join(format!("{s}.ready"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 5000,
            life_ms: 8000,
            mode: "sleeper",
            ..LaunchOpts::default()
        },
        cleanup_log,
    )
    .expect("spawn");
    let err = launch
        .wait_ready(Duration::from_millis(80))
        .expect_err("readiness must time out boundedly");
    assert!(err.contains("not observed"), "{err}");
    let receipt = launch.teardown("missing_ready_reap").expect("still teardown");
    assert!(receipt.writers_gone);
}

#[test]
fn registration_failure_through_shared_launcher() {
    let s = stamp("regfail");
    let ready = std::env::temp_dir().join(format!("{s}.ready.dir"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_dir_all(&ready);
    let _ = fs::create_dir_all(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready),
            ready_delay_ms: 0,
            life_ms: 8000,
            mode: "regfail",
            ..LaunchOpts::default()
        },
        cleanup_log,
    )
    .expect("spawn");
    let known = launch.writer_pid();
    let stderr = launch
        .wait_exit_status(11, Duration::from_secs(2))
        .expect("registration branch must exit 11 quickly");
    assert!(!proc_exists(known), "no survivor after regfail");
    assert!(
        stderr.contains("registration write failed"),
        "stderr must identify failed registration write; got: {stderr}"
    );
}

#[test]
fn negative_gate_failure_before_teardown_sees_live_writer() {
    let s = stamp("neg-order");
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&cleanup_log);
    let mut launch = LaunchHandle::launch(LaunchOpts::default(), cleanup_log).expect("spawn");
    let known = launch.writer_pid();
    let seen_live = launch.is_running();
    assert!(seen_live);
    let receipt = launch.teardown("neg_order").expect("reap");
    assert!(receipt.writers_gone);
    assert!(
        seen_live && !proc_exists(known),
        "bypass marker: failure-before-teardown would see live writer {known}"
    );
}
