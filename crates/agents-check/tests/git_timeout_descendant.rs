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

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

const FIXTURE_ENV: &str = "AGENTS_CHECK_FIXTURE";
const WORKER_FILTER: &str = "__fixture_worker_entry";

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
        // Drop FDs on the way out.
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
            Ok(Some(_)) => false,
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
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let status = child.wait().map_err(|e| format!("wait after kill: {e}"))?;
            // Ownership ends here: never signal `pid` again after wait.
            let _ = status;
        }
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
                    // Child already reaped by try_wait; do not signal the PID.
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
                        // Propagate teardown errors; keep stderr evidence.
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
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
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
            Ok(Some(_)) => false,
            Err(_) => false,
        }
    }

    fn read_stderr(&self) -> String {
        fs::read_to_string(&self.stderr_path).unwrap_or_default()
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        let pid = self.writer_pid;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait().map_err(|e| format!("holder wait: {e}"))?;
        }
        // After wait, FDs are closed with the process; never signal pid again.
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
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
}

fn await_helper_with_watchdog(
    rx: &mpsc::Receiver<(Result<std::process::Output, String>, Duration)>,
    teardown: &mut dyn FnMut(&str) -> Result<TeardownReceipt, String>,
    start: Instant,
    helper_bound: Duration,
) -> Result<(Result<std::process::Output, String>, Duration), String> {
    loop {
        match rx.try_recv() {
            Ok(pair) => return Ok(pair),
            Err(mpsc::TryRecvError::Empty) => {
                if start.elapsed() >= helper_bound {
                    let receipt = teardown("watchdog_reap_before_failure")?;
                    assert!(
                        receipt.writers_gone,
                        "writers must be gone when failure returns"
                    );
                    return Err(format!(
                        "helper hung beyond {:?}; writers reaped before failure report",
                        helper_bound
                    ));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                teardown("helper_disconnected")?;
                return Err("helper thread disconnected before result".into());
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
    let cleanup_log = dir.join("cleanup");
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&ack);
    let _ = fs::remove_file(&cleanup_log);

    // Finite holder starts first: polls ready file, dups FDs, ACKs, holds.
    let mut holder =
        PipeWriterChild::spawn(&ready, &ack, cleanup_log.clone(), 2000, 8000).expect("holder");

    let mut cmd = fixture_command("retained_helper");
    cmd.env("READY_FILE", &ready)
        .env("ACK_FILE", &ack)
        .env("ACK_BOUND_MS", "2000");

    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    let mut teardown = |note: &str| holder.teardown(note);
    let (result, elapsed) =
        await_helper_with_watchdog(&rx, &mut teardown, start, Duration::from_secs(12))
            .expect("helper should finish");

    let err = result.expect_err("capture must fail while holder keeps pipes open");
    assert!(
        err.contains("timed out") || err.contains("capture"),
        "unexpected error: {err}"
    );
    assert!(elapsed.as_secs_f64() < 10.0, "elapsed {:?}", elapsed);

    let readers_deadline = Instant::now() + Duration::from_millis(500);
    while active_pipe_readers() > 0 && Instant::now() < readers_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(active_pipe_readers(), 0, "readers must complete first");
    assert!(
        holder.is_running(),
        "pipe holder must still be alive after readers complete; stderr={}",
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
fn retained_pipe_missing_ack_is_bounded() {
    let s = stamp("missing-ack");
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

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        let _ = tx.send((Err("stalled".into()), Duration::from_secs(30)));
    });

    let start = Instant::now();
    let mut teardown = |note: &str| launch.teardown(note);
    let err = await_helper_with_watchdog(&rx, &mut teardown, start, Duration::from_millis(150))
        .expect_err("watchdog must fire");
    assert!(
        err.contains("reaped before failure report"),
        "failure must follow teardown: {err}"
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
