//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.
//!
//! Fixture model (simplified):
//! - One test-only `current_exe` worker (`--exact __fixture_worker_entry`) with
//!   native sleeps and a finite lifetime. No bash helpers, FIFOs, process
//!   groups, or raw-PID signaling after exit.
//! - A test-owned `Child` is the sole canceller/reaper from spawn.
//! - Readiness and ACK use bounded polling of regular files.
//! - Registration stderr lands in a fixture-owned regular file and is kept on
//!   failure.
//! - Retained-pipe: helper publishes FD identity, waits for ACK; a second
//!   finite `Child` dups both write ends via `/proc`, ACKs, and holds them
//!   until teardown or its own expiry closes the FDs.
//! - Runners use a cancellable launch gate plus completion acknowledgement so
//!   watchdog teardown cannot report success before the helper is confirmed
//!   finished.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const FIXTURE_ENV: &str = "AGENTS_CHECK_FIXTURE";
const WORKER_FILTER: &str = "__fixture_worker_entry";
const REAP_BOUND: Duration = Duration::from_secs(2);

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
        Err(e) => {
            // Already gone is fine if try_wait confirms it.
            match c.try_wait() {
                Ok(Some(_)) => {
                    let _ = child.take();
                    return Ok(());
                }
                Ok(None) => {
                    return Err(format!("kill failed and child still running: {e}"));
                }
                Err(e2) => return Err(format!("kill failed ({e}); try_wait: {e2}")),
            }
        }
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

/// Cargo harness entry used only when `AGENTS_CHECK_FIXTURE` is set on a
/// re-exec of this test binary. Normal `cargo test` runs treat it as a no-op.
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
        "retained_helper" => worker_retained_helper(),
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

fn worker_retained_helper() -> i32 {
    let ready = PathBuf::from(std::env::var_os("READY_FILE").expect("READY_FILE"));
    let ack = PathBuf::from(std::env::var_os("ACK_FILE").expect("ACK_FILE"));
    let exit_marker = std::env::var_os("EXIT_MARKER").map(PathBuf::from);
    let ack_bound_ms: u64 = std::env::var("ACK_BOUND_MS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(2000);

    let pid = std::process::id();
    // Publish identity for /proc FD handoff (not process adoption).
    if let Err(e) = fs::write(&ready, format!("{pid}\n")) {
        eprintln!("ready publish failed: {e}");
        return 11;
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

    // Opening /proc/<pid>/fd/N duplicates an already-open FD; it does not block
    // like a FIFO open. Keep both Files alive across the hold sleep.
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
}

impl Default for LaunchOpts {
    fn default() -> Self {
        Self {
            ready_file: None,
            ready_delay_ms: 0,
            life_ms: 8000,
            mode: "sleeper",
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

/// Finite test-owned process holding duplicated pipe write ends.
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

/// Cancellable launch barrier + completion acknowledgement for helper runners.
struct GatedRunner {
    permit_tx: Option<mpsc::Sender<bool>>,
    cancel_tx: Option<mpsc::Sender<()>>,
    done_rx: mpsc::Receiver<RunnerDone>,
    join: Option<std::thread::JoinHandle<()>>,
    finished: bool,
}

impl GatedRunner {
    fn spawn_command(cmd: Command, limit: Duration) -> Self {
        let (permit_tx, permit_rx) = mpsc::channel::<bool>();
        let (done_tx, done_rx) = mpsc::channel();
        let join = std::thread::spawn(move || {
            match permit_rx.recv() {
                Ok(true) => {
                    let start = Instant::now();
                    let result = run_command_timeout_for_test(cmd, limit);
                    let _ = done_tx.send(RunnerDone::Finished {
                        result,
                        elapsed: start.elapsed(),
                    });
                }
                Ok(false) | Err(_) => {
                    let _ = done_tx.send(RunnerDone::CancelledBeforeLaunch);
                }
            }
        });
        Self {
            permit_tx: Some(permit_tx),
            cancel_tx: None,
            done_rx,
            join: Some(join),
            finished: false,
        }
    }

    /// Stall-style runner used by the shared watchdog exercise. After launch it
    /// polls a cancel signal so confirmation is bounded.
    fn spawn_stall(stall: Duration) -> Self {
        let (permit_tx, permit_rx) = mpsc::channel::<bool>();
        let (cancel_tx, cancel_rx) = mpsc::channel::<()>();
        let (done_tx, done_rx) = mpsc::channel();
        let join = std::thread::spawn(move || match permit_rx.recv() {
            Ok(true) => {
                let start = Instant::now();
                while start.elapsed() < stall {
                    if cancel_rx.try_recv().is_ok() {
                        let _ = done_tx.send(RunnerDone::CancelledInFlight);
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                let _ = done_tx.send(RunnerDone::Finished {
                    result: Err("stalled".into()),
                    elapsed: start.elapsed(),
                });
            }
            Ok(false) | Err(_) => {
                let _ = done_tx.send(RunnerDone::CancelledBeforeLaunch);
            }
        });
        Self {
            permit_tx: Some(permit_tx),
            cancel_tx: Some(cancel_tx),
            done_rx,
            join: Some(join),
            finished: false,
        }
    }

    fn release_launch(&mut self) -> Result<(), String> {
        let tx = self
            .permit_tx
            .take()
            .ok_or_else(|| "launch permit already consumed".to_string())?;
        tx.send(true)
            .map_err(|_| "runner gone before launch release".to_string())
    }

    fn cancel_launch(&mut self) {
        if let Some(tx) = self.permit_tx.take() {
            let _ = tx.send(false);
        }
    }

    fn request_cancel(&mut self) {
        self.cancel_launch();
        if let Some(tx) = self.cancel_tx.take() {
            let _ = tx.send(());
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

fn await_helper_with_watchdog(
    runner: &mut GatedRunner,
    teardown: &mut dyn FnMut(&str) -> Result<TeardownReceipt, String>,
    start: Instant,
    helper_bound: Duration,
    runner_confirm_bound: Duration,
) -> Result<(Result<std::process::Output, String>, Duration), String> {
    runner.release_launch()?;
    loop {
        match runner.try_recv()? {
            Some(RunnerDone::Finished { result, elapsed }) => return Ok((result, elapsed)),
            Some(RunnerDone::CancelledBeforeLaunch) | Some(RunnerDone::CancelledInFlight) => {
                return Err("runner cancelled unexpectedly during await".into());
            }
            None => {
                if start.elapsed() >= helper_bound {
                    // Writer teardown first, then bounded runner confirmation so a
                    // late launch cannot race past the failure report.
                    let receipt = teardown("watchdog_reap_before_failure")?;
                    assert!(
                        receipt.writers_gone,
                        "writers must be gone when failure returns"
                    );
                    runner.request_cancel();
                    match runner.wait_finished(runner_confirm_bound) {
                        Ok(RunnerDone::Finished { .. })
                        | Ok(RunnerDone::CancelledBeforeLaunch)
                        | Ok(RunnerDone::CancelledInFlight) => {}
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

#[test]
fn retained_pipe_reader_lifetime_is_bounded() {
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

    // Finite holder starts first: polls ready file, dups FDs, ACKs, holds.
    let mut holder =
        PipeWriterChild::spawn(&ready, &ack, cleanup_log.clone(), 2000, 8000).expect("holder");

    let mut cmd = fixture_command("retained_helper");
    cmd.env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("EXIT_MARKER", &exit_marker)
        .env("ACK_BOUND_MS", "2000");

    let mut runner = GatedRunner::spawn_command(cmd, Duration::from_secs(2));
    let start = Instant::now();
    let mut teardown = |note: &str| holder.teardown(note);
    let (result, elapsed) = await_helper_with_watchdog(
        &mut runner,
        &mut teardown,
        start,
        Duration::from_secs(12),
        Duration::from_secs(3),
    )
    .expect("helper should finish");

    let err = result.expect_err("capture must fail while holder keeps pipes open");
    // Require capture-path failure after helper exit-after-ACK, not a still-live
    // process timeout that never observed ACK.
    assert!(
        err.contains("timed out") || err.contains("capture") || err.contains("incomplete"),
        "unexpected error: {err}"
    );
    assert!(elapsed.as_secs_f64() < 10.0, "elapsed {:?}", elapsed);

    let marker = fs::read_to_string(&exit_marker).expect("exit marker after ACK");
    assert!(
        marker.contains("acked_exit"),
        "helper must exit only after ACK; marker={marker}"
    );
    let helper_pid: i32 = fs::read_to_string(&ready)
        .expect("ready")
        .trim()
        .parse()
        .expect("helper pid");
    assert!(
        !proc_exists(helper_pid),
        "helper {helper_pid} must be gone after ACK exit"
    );
    assert!(
        ack.is_file(),
        "ACK file must exist (holder acquired both write ends)"
    );

    let readers_deadline = Instant::now() + Duration::from_millis(500);
    while active_pipe_readers() > 0 && Instant::now() < readers_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(active_pipe_readers(), 0, "readers must complete first");
    assert!(
        holder.is_running(),
        "pipe holder must still hold both ends after readers complete; stderr={}",
        holder.read_stderr()
    );

    let receipt = holder.teardown("normal_path_reap").expect("close via kill");
    assert!(receipt.writers_gone);
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains("writers_gone=true"),
        "{evidence}"
    );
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
    let stderr_path = cleanup_log.with_extension("stderr");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&exit_marker);

    let stderr_file = File::create(&stderr_path).expect("stderr");
    let mut cmd = fixture_command("retained_helper");
    cmd.stdout(Stdio::null())
        .stderr(Stdio::from(stderr_file))
        .env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("EXIT_MARKER", &exit_marker)
        .env("ACK_BOUND_MS", "200");
    let mut child = cmd.spawn().expect("spawn helper");
    let helper_pid = child.id() as i32;

    // Observe readiness, then withhold ACK.
    let ready_body = poll_file_nonempty(&ready, Duration::from_secs(2)).expect("helper ready");
    assert_eq!(ready_body.trim(), helper_pid.to_string());
    assert!(!ack.exists(), "ACK must be withheld");

    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                assert!(
                    start.elapsed() < Duration::from_secs(2),
                    "helper ACK timeout must reap within bound"
                );
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(e) => panic!("try_wait: {e}"),
        }
    };
    assert_eq!(status.code(), Some(14), "missing ACK must exit 14");
    let stderr = fs::read_to_string(&stderr_path).unwrap_or_default();
    assert!(
        stderr.contains("ack not observed"),
        "stderr diagnostic missing: {stderr}"
    );
    assert!(
        !exit_marker.exists(),
        "ACK-exit marker must not appear when ACK was withheld"
    );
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

    // Holder with a short readiness bound and no helper → missing readiness.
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
    assert!(
        stderr.contains("missing readiness"),
        "stderr={stderr}"
    );
    let receipt = holder.teardown("missing_ready_holder").expect("reap exited");
    assert!(receipt.writers_gone);
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn retained_pipe_ignoring_ack_does_not_satisfy_capture_hold() {
    // Negative: helper withholds / never gets ACK → exits 14, pipes close, and
    // the retained-pipe capture-hold path must not be satisfied.
    let s = stamp("ignore-ack-neg");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready = dir.join("ready");
    let ack = dir.join("ack");
    let exit_marker = dir.join("acked_exit");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&exit_marker);

    let mut cmd = fixture_command("retained_helper");
    cmd.env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("EXIT_MARKER", &exit_marker)
        .env("ACK_BOUND_MS", "200");

    let mut runner = GatedRunner::spawn_command(cmd, Duration::from_secs(2));
    runner.release_launch().expect("launch");
    let done = runner
        .wait_finished(Duration::from_secs(3))
        .expect("runner finishes");
    let RunnerDone::Finished { result, .. } = done else {
        panic!("unexpected cancel");
    };
    let output = result.expect("pipes close on exit 14 so capture completes");
    assert_eq!(output.status.code(), Some(14));
    assert!(
        !exit_marker.exists(),
        "ignoring ACK must not produce acked_exit marker"
    );
    // Capture completed with a normal exit (not a holder-retained pipe hang).
    // Do not assert global active_pipe_readers(): parallel tests may hold readers.
    let _ = fs::remove_dir_all(&dir);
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
        },
        cleanup_log.clone(),
    )
    .expect("spawn-owned launch");
    assert!(!ready.exists(), "registration still pending");
    let known = launch.writer_pid();
    assert!(launch.is_running());

    // In-flight gated runner (released by watchdog helper) — not a detached
    // fire-and-forget thread.
    let mut runner = GatedRunner::spawn_stall(Duration::from_secs(30));
    let start = Instant::now();
    let mut teardown = |note: &str| launch.teardown(note);
    let err = await_helper_with_watchdog(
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
