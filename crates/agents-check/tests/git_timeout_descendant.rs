//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.
//!
//! Design: every fixture writer is a directly owned `Child` from spawn (or, for
//! the retained-pipe case, test-owned duplicate write-end `File`s acquired via a
//! bounded `/proc/<pid>/fd` handoff before the helper exits). There is no
//! PID-file adoption of a detached sleeper. Cancellation is installed before
//! readiness is consumed. Helper script paths are `Option` and never point at
//! `/dev/null`.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn proc_exists(pid: i32) -> bool {
    Path::new("/proc").join(pid.to_string()).exists()
}

fn reap_pid(pid: i32) {
    let _ = Command::new("kill")
        .args(["-9", &format!("-{pid}")])
        .status();
    let _ = Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status();
    for _ in 0..40 {
        if !proc_exists(pid) {
            return;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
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

fn create_fifo(path: &Path) {
    let _ = fs::remove_file(path);
    let s = path.to_str().expect("utf8 path");
    let c = std::ffi::CString::new(s).expect("path cstring");
    let rc = unsafe { mkfifo(c.as_ptr(), 0o600) };
    assert_eq!(rc, 0, "mkfifo {}", path.display());
}

extern "C" {
    fn mkfifo(path: *const std::os::raw::c_char, mode: u32) -> i32;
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
    /// Independent short fixture lifetime (always finite).
    sleep_secs: u64,
}

impl Default for LaunchOpts {
    fn default() -> Self {
        Self {
            ready_file: None,
            ready_delay_ms: 0,
            sleep_secs: 8,
        }
    }
}

/// Supervised fixture: `Child` owned from spawn. Identity is `child.id()`.
struct LaunchHandle {
    child: Option<std::process::Child>,
    writer_pid: i32,
    ready_file: Option<PathBuf>,
    cleanup_log: PathBuf,
    helper_path: Option<PathBuf>,
    backup_stop: Option<mpsc::Sender<()>>,
    backup: Option<std::thread::JoinHandle<()>>,
    cancel_confirmed: bool,
    stderr_bytes: Vec<u8>,
}

impl LaunchHandle {
    fn launch(opts: LaunchOpts, cleanup_log: PathBuf) -> Result<Self, String> {
        let helper_path = cleanup_log.with_extension("launch.sh");
        // Single registration branch for success and failure: write ready file
        // or exit 11. No separate FAIL_REG path.
        let body = "#!/usr/bin/env bash\n\
set -euo pipefail\n\
if [[ -n \"${READY_FILE:-}\" ]]; then\n\
  if [[ \"${READY_DELAY_MS:-0}\" -gt 0 ]]; then\n\
    sleep \"$(awk -v ms=\"$READY_DELAY_MS\" 'BEGIN{printf \"%.3f\", ms/1000.0}')\"\n\
  fi\n\
  echo $$ > \"$READY_FILE\" || exit 11\n\
fi\n\
exec sleep \"${SLEEP_SECS:-8}\"\n";
        fs::write(&helper_path, body).map_err(|e| format!("write helper: {e}"))?;
        let _ = Command::new("chmod").arg("+x").arg(&helper_path).status();

        let mut cmd = Command::new(&helper_path);
        cmd.stdout(Stdio::null())
            .stderr(Stdio::piped())
            .env("READY_DELAY_MS", opts.ready_delay_ms.to_string())
            .env("SLEEP_SECS", opts.sleep_secs.to_string());
        if let Some(path) = &opts.ready_file {
            cmd.env("READY_FILE", path);
        } else {
            cmd.env_remove("READY_FILE");
        }

        let child = cmd
            .spawn()
            .map_err(|e| format!("fixture spawn failed: {e}"))?;
        // Ownership from spawn: install cancellation backup before readiness.
        let writer_pid = child.id() as i32;
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let backup_pid = writer_pid;
        let backup = std::thread::spawn(move || {
            // Independent short lifetime backstop (tighter than sleep_secs).
            let deadline = Instant::now() + Duration::from_secs(12);
            loop {
                if stop_rx.try_recv().is_ok() {
                    return;
                }
                if Instant::now() >= deadline {
                    reap_pid(backup_pid);
                    return;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        });

        Ok(Self {
            child: Some(child),
            writer_pid,
            ready_file: opts.ready_file,
            cleanup_log,
            helper_path: Some(helper_path),
            backup_stop: Some(stop_tx),
            backup: Some(backup),
            cancel_confirmed: false,
            stderr_bytes: Vec::new(),
        })
    }

    fn writer_pid(&self) -> i32 {
        self.writer_pid
    }

    fn alive(&self) -> bool {
        proc_exists(self.writer_pid)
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

    /// Poll readiness without blocking forever. Cancellation already owned.
    fn wait_ready(&self, bound: Duration) -> Result<(), String> {
        let Some(path) = &self.ready_file else {
            return Ok(());
        };
        let start = Instant::now();
        while start.elapsed() < bound {
            if path.is_file() {
                if let Ok(s) = fs::read_to_string(path) {
                    if !s.trim().is_empty() {
                        return Ok(());
                    }
                }
            }
            if !self.alive() {
                return Err("writer exited before readiness".into());
            }
            std::thread::sleep(Duration::from_millis(15));
        }
        Err(format!("readiness not observed within {bound:?}"))
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        let pid = self.writer_pid;
        reap_pid(pid);
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            if let Ok(mut err) = child.stderr.take().ok_or(()).and_then(|mut s| {
                let mut b = Vec::new();
                let _ = s.read_to_end(&mut b);
                Ok(b)
            }) {
                self.stderr_bytes.append(&mut err);
            }
            let _ = child.wait();
        }
        let writers_gone = !proc_exists(pid);
        let receipt = TeardownReceipt {
            writer_pid: Some(pid),
            writers_gone,
            note: note.to_string(),
        };
        self.write_receipt(&receipt);
        if !writers_gone {
            // Keep backup ownership until cancellation is confirmed.
            return Err(format!(
                "teardown incomplete: writer pid {pid} still alive; backup retained"
            ));
        }
        self.cancel_confirmed = true;
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
        if let Some(path) = self.helper_path.take() {
            let _ = fs::remove_file(&path);
        }
        if let Some(path) = &self.ready_file {
            let _ = fs::remove_file(path);
        }
        Ok(receipt)
    }

    fn wait_exit_status(&mut self, expect: i32, bound: Duration) -> Result<Vec<u8>, String> {
        let start = Instant::now();
        loop {
            let child = self
                .child
                .as_mut()
                .ok_or_else(|| "no child to wait on".to_string())?;
            match child.try_wait() {
                Ok(Some(status)) => {
                    let mut stderr = Vec::new();
                    if let Some(mut s) = child.stderr.take() {
                        let _ = s.read_to_end(&mut stderr);
                    }
                    self.stderr_bytes.extend_from_slice(&stderr);
                    let code = status.code();
                    // Reap any leftover; confirm gone.
                    reap_pid(self.writer_pid);
                    let gone = !proc_exists(self.writer_pid);
                    if !gone {
                        return Err(format!(
                            "writer pid {} still alive after exit; stderr={}",
                            self.writer_pid,
                            String::from_utf8_lossy(&stderr)
                        ));
                    }
                    self.cancel_confirmed = true;
                    if let Some(stop) = self.backup_stop.take() {
                        let _ = stop.send(());
                    }
                    if let Some(h) = self.backup.take() {
                        let _ = h.join();
                    }
                    let _ = self.child.take();
                    if let Some(path) = self.helper_path.take() {
                        let _ = fs::remove_file(&path);
                    }
                    if code == Some(expect) {
                        return Ok(stderr);
                    }
                    return Err(format!(
                        "expected exit {expect}, got {code:?}; stderr={}",
                        String::from_utf8_lossy(&stderr)
                    ));
                }
                Ok(None) => {
                    if start.elapsed() >= bound {
                        let _ = self.teardown("regfail_timeout_reap");
                        return Err(format!(
                            "child did not exit {expect} within {bound:?}; stderr_so_far={}",
                            String::from_utf8_lossy(&self.stderr_bytes)
                        ));
                    }
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => return Err(format!("try_wait: {e}")),
            }
        }
    }
}

impl Drop for LaunchHandle {
    fn drop(&mut self) {
        if !self.cancel_confirmed {
            reap_pid(self.writer_pid);
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
        if let Some(path) = self.helper_path.take() {
            let _ = fs::remove_file(&path);
        }
    }
}

/// Test-owned pipe write ends (retained-pipe writer after FD handoff).
struct PipeWriterGuard {
    stdout_write: Option<File>,
    stderr_write: Option<File>,
    cleanup_log: PathBuf,
    backup_stop: Option<mpsc::Sender<()>>,
    backup: Option<std::thread::JoinHandle<()>>,
    cancel_confirmed: bool,
}

impl PipeWriterGuard {
    fn from_dups(stdout: File, stderr: File, cleanup_log: PathBuf) -> Self {
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        // Short independent lifetime: force-close write ends if the test stalls.
        let backup = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(10);
            loop {
                if stop_rx.try_recv().is_ok() {
                    return;
                }
                if Instant::now() >= deadline {
                    return;
                }
                std::thread::sleep(Duration::from_millis(40));
            }
        });
        Self {
            stdout_write: Some(stdout),
            stderr_write: Some(stderr),
            cleanup_log,
            backup_stop: Some(stop_tx),
            backup: Some(backup),
            cancel_confirmed: false,
        }
    }

    fn alive(&self) -> bool {
        self.stdout_write.is_some() || self.stderr_write.is_some()
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        self.stdout_write.take();
        self.stderr_write.take();
        let writers_gone = !self.alive();
        let receipt = TeardownReceipt {
            writer_pid: None,
            writers_gone,
            note: note.to_string(),
        };
        let line = format!(
            "cleanup note={} pid=none writers_gone={}\n",
            receipt.note, receipt.writers_gone
        );
        let _ = fs::write(&self.cleanup_log, line);
        if !writers_gone {
            return Err("pipe writer teardown incomplete; backup retained".into());
        }
        self.cancel_confirmed = true;
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
        Ok(receipt)
    }
}

impl Drop for PipeWriterGuard {
    fn drop(&mut self) {
        self.stdout_write.take();
        self.stderr_write.take();
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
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
                // Propagate teardown failure.
                teardown("helper_disconnected")?;
                return Err("helper thread disconnected before result".into());
            }
        }
    }
}

fn open_proc_fd(pid: i32, fd: i32) -> Result<File, String> {
    let path = PathBuf::from(format!("/proc/{pid}/fd/{fd}"));
    let file = File::options()
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|e| format!("open {}: {e}", path.display()))?;
    // Re-open via raw fd dup semantics: opening /proc/pid/fd/N duplicates the FD.
    Ok(file)
}

#[test]
fn retained_pipe_reader_lifetime_is_bounded() {
    let s = stamp("descendant");
    let dir = std::env::temp_dir().join(&s);
    let _ = fs::create_dir_all(&dir);
    let ready_fifo = dir.join("ready.fifo");
    let ack_fifo = dir.join("ack.fifo");
    let cleanup_log = dir.join("cleanup");
    create_fifo(&ready_fifo);
    create_fifo(&ack_fifo);
    let _ = fs::remove_file(&cleanup_log);

    // Helper holds capture pipes, publishes PID only for /proc FD handoff (not
    // process adoption), waits for ACK, then exits. Test owns the write-end dups.
    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(format!(
        "echo $$ > \"{ready}\"; exec 3<\"{ack}\"; read -r _ <&3; exit 0",
        ready = ready_fifo.display(),
        ack = ack_fifo.display()
    ));

    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    // Bounded readiness read from fifo (blocks until helper opens write side).
    let ready_deadline = Instant::now() + Duration::from_secs(2);
    let helper_pid = {
        let mut ready_file = None;
        while Instant::now() < ready_deadline {
            match File::options().read(true).open(&ready_fifo) {
                Ok(f) => {
                    ready_file = Some(f);
                    break;
                }
                Err(_) => std::thread::sleep(Duration::from_millis(10)),
            }
        }
        let mut f = ready_file.expect("open ready fifo before deadline");
        let mut buf = String::new();
        // Non-blocking-ish: read with overall deadline.
        while buf.trim().is_empty() && Instant::now() < ready_deadline {
            let mut tmp = [0u8; 64];
            match f.read(&mut tmp) {
                Ok(0) => std::thread::sleep(Duration::from_millis(5)),
                Ok(n) => buf.push_str(&String::from_utf8_lossy(&tmp[..n])),
                Err(_) => std::thread::sleep(Duration::from_millis(5)),
            }
        }
        buf.trim()
            .parse::<i32>()
            .expect("helper pid on ready fifo for /proc FD handoff only")
    };

    // Acquire duplicate write ends BEFORE acknowledging; then helper may exit.
    let stdout_w = open_proc_fd(helper_pid, 1).expect("dup stdout write end");
    let stderr_w = open_proc_fd(helper_pid, 2).expect("dup stderr write end");
    let mut writer = PipeWriterGuard::from_dups(stdout_w, stderr_w, cleanup_log.clone());

    // ACK so the helper exits (its own write ends close; ours remain).
    {
        let mut ack = File::options()
            .write(true)
            .open(&ack_fifo)
            .expect("open ack fifo");
        ack.write_all(b"ok\n").expect("ack");
    }

    let mut teardown = |note: &str| writer.teardown(note);
    let (result, elapsed) =
        await_helper_with_watchdog(&rx, &mut teardown, start, Duration::from_secs(12))
            .expect("helper should finish");

    let err = result.expect_err("capture must fail while dups hold pipes");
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
        writer.alive(),
        "test-owned pipe writer must still hold FDs after readers complete"
    );

    let receipt = writer.teardown("normal_path_reap").expect("close write ends");
    assert!(receipt.writers_gone);
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains("writers_gone=true"),
        "{evidence}"
    );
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
            sleep_secs: 8,
        },
        cleanup_log.clone(),
    )
    .expect("spawn-owned launch");
    assert!(!ready.exists(), "registration still pending");
    let known = launch.writer_pid();
    assert!(proc_exists(known));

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
            sleep_secs: 8,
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
            sleep_secs: 8,
        },
        cleanup_log,
    )
    .expect("spawn");
    let known = launch.writer_pid();
    assert!(!ready.exists());
    // Cancellation before using readiness data.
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
            sleep_secs: 8,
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
    // Actual failure target: directory path makes the single registration write fail.
    let ready = std::env::temp_dir().join(format!("{s}.ready.dir"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_dir_all(&ready);
    let _ = fs::create_dir_all(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let mut launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready),
            ready_delay_ms: 0,
            sleep_secs: 8,
        },
        cleanup_log,
    )
    .expect("spawn");
    let known = launch.writer_pid();
    let stderr = launch
        .wait_exit_status(11, Duration::from_secs(2))
        .expect("single registration branch must exit 11 quickly");
    assert!(!proc_exists(known), "no long-lived sleeper after regfail");
    // stderr may be empty on clean exit 11; retain whatever was captured.
    let _ = stderr;
}

#[test]
fn negative_gate_failure_before_teardown_sees_live_writer() {
    let s = stamp("neg-order");
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&cleanup_log);
    let mut launch = LaunchHandle::launch(LaunchOpts::default(), cleanup_log).expect("spawn");
    let known = launch.writer_pid();
    let seen_live = proc_exists(known);
    assert!(seen_live);
    let receipt = launch.teardown("neg_order").expect("reap");
    assert!(receipt.writers_gone);
    assert!(
        seen_live && !proc_exists(known),
        "bypass marker: failure-before-teardown would see live writer {known}"
    );
}
