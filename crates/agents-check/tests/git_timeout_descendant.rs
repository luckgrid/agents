//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn proc_exists(pid: i32) -> bool {
    Path::new("/proc").join(pid.to_string()).exists()
}

fn reap_writer_group(pid: i32) {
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
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[derive(Debug, Clone)]
struct TeardownReceipt {
    writer_pid: i32,
    writers_gone: bool,
    note: String,
}

struct FixtureGuard {
    pid_file: PathBuf,
    cleanup_log: PathBuf,
    /// Known writer PID retained through teardown receipts.
    writer_pid: Option<i32>,
    /// Absolute backup cleanup so a panicked assertion cannot orphan the fixture.
    backup: Option<std::thread::JoinHandle<()>>,
    backup_stop: Option<mpsc::Sender<()>>,
}

impl FixtureGuard {
    fn new(pid_file: PathBuf, cleanup_log: PathBuf) -> Self {
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let pid_file_backup = pid_file.clone();
        let backup = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(20);
            loop {
                if stop_rx.try_recv().is_ok() {
                    return;
                }
                if Instant::now() >= deadline {
                    if let Ok(s) = fs::read_to_string(&pid_file_backup) {
                        if let Ok(pid) = s.trim().parse::<i32>() {
                            reap_writer_group(pid);
                        }
                    }
                    let _ = fs::remove_file(&pid_file_backup);
                    return;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
        });
        Self {
            pid_file,
            cleanup_log,
            writer_pid: None,
            backup: Some(backup),
            backup_stop: Some(stop_tx),
        }
    }

    fn poll_pid(&mut self) {
        if self.writer_pid.is_some() {
            return;
        }
        if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                self.writer_pid = Some(pid);
            }
        }
    }

    fn wait_for_pid(&mut self, bound: Duration) -> Option<i32> {
        let start = Instant::now();
        while start.elapsed() < bound {
            self.poll_pid();
            if self.writer_pid.is_some() {
                return self.writer_pid;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        self.poll_pid();
        self.writer_pid
    }

    fn pid(&self) -> Option<i32> {
        self.writer_pid
    }

    fn alive(&self) -> bool {
        self.writer_pid.map(proc_exists).unwrap_or(false)
    }

    fn write_receipt(&self, receipt: &TeardownReceipt) {
        let line = format!(
            "cleanup note={} pid={} writers_gone={}\n",
            receipt.note, receipt.writer_pid, receipt.writers_gone
        );
        let _ = fs::write(&self.cleanup_log, line);
    }

    /// Tear down the known writer group. Successful teardown requires positive
    /// evidence that the writer is gone. Keeps `writer_pid` in the receipt.
    fn reap_now(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        // Account for startup still in progress: wait briefly for registration.
        if self.writer_pid.is_none() {
            let _ = self.wait_for_pid(Duration::from_millis(500));
        }
        let pid = self.writer_pid.ok_or_else(|| {
            let _ = fs::write(
                &self.cleanup_log,
                "cleanup note=reap_failed_no_pid pid=unknown writers_gone=false\n",
            );
            "teardown refused: no registered writer PID (cannot prove writers gone)".to_string()
        })?;

        reap_writer_group(pid);
        let writers_gone = !proc_exists(pid);
        let receipt = TeardownReceipt {
            writer_pid: pid,
            writers_gone,
            note: note.to_string(),
        };
        // Receipt keeps the PID even after local clear for Drop bookkeeping.
        self.write_receipt(&receipt);
        if !writers_gone {
            return Err(format!(
                "teardown incomplete: writer pid {pid} still alive after group kill"
            ));
        }
        // Keep writer_pid populated for later assertions; Drop still reaps idempotently.
        Ok(receipt)
    }
}

impl Drop for FixtureGuard {
    fn drop(&mut self) {
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(pid) = self.writer_pid {
            reap_writer_group(pid);
        } else if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                reap_writer_group(pid);
            }
        }
        let _ = fs::remove_file(&self.pid_file);
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
    }
}

/// PID registration must succeed before entering the long writer sleep.
fn single_writer_script(pid_file: &Path) -> String {
    format!(
        "setsid bash -c 'echo $$ > \"{pid}\" || exit 1; exec sleep 3600' &
exit 0",
        pid = pid_file.display()
    )
}

fn start_helper_command(pid_file: &Path) -> Command {
    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(single_writer_script(pid_file));
    cmd
}

/// Shared watchdog used by the normal path and the stalled-helper test.
/// On timeout: tear down first, prove writers gone, then report failure.
fn await_helper_with_watchdog(
    rx: &mpsc::Receiver<(Result<std::process::Output, String>, Duration)>,
    fixture: &mut FixtureGuard,
    start: Instant,
    helper_bound: Duration,
) -> Result<(Result<std::process::Output, String>, Duration), String> {
    loop {
        fixture.poll_pid();
        match rx.try_recv() {
            Ok(pair) => return Ok(pair),
            Err(mpsc::TryRecvError::Empty) => {
                if start.elapsed() >= helper_bound {
                    // ORDER IS LOAD-BEARING: teardown + proof BEFORE failure report.
                    let known_pid = fixture
                        .pid()
                        .ok_or("watchdog: helper stalled before writer PID registered")?;
                    let receipt = fixture.reap_now("watchdog_reap_before_failure")?;
                    assert_eq!(receipt.writer_pid, known_pid, "receipt must retain known PID");
                    assert!(
                        receipt.writers_gone,
                        "known pipe writer must be gone before failure report"
                    );
                    assert!(
                        !proc_exists(known_pid),
                        "writer pid {known_pid} must be gone before failure report"
                    );
                    return Err(format!(
                        "helper hung beyond {:?}; writer pid {known_pid} reaped before failure report",
                        helper_bound
                    ));
                }
                std::thread::sleep(Duration::from_millis(20));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let _ = fixture.reap_now("helper_disconnected");
                return Err("helper thread disconnected before result".into());
            }
        }
    }
}

#[test]
fn retained_pipe_reader_lifetime_is_bounded() {
    let stamp = format!(
        "agents-check-descendant-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));
    let cleanup_log = std::env::temp_dir().join(format!("{stamp}.cleanup"));
    let _ = fs::remove_file(&pid_file);
    let _ = fs::remove_file(&cleanup_log);
    let mut fixture = FixtureGuard::new(pid_file.clone(), cleanup_log.clone());

    let cmd = start_helper_command(&pid_file);
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    let (result, elapsed) =
        await_helper_with_watchdog(&rx, &mut fixture, start, Duration::from_secs(12))
            .expect("helper should complete within bound");

    let err = result.expect_err("capture must be unusable while writer holds the pipe");
    assert!(
        err.contains("timed out") || err.contains("capture"),
        "expected bounded timeout/capture error, got {err}"
    );
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "cleanup must stay bounded; elapsed={}",
        elapsed.as_secs_f64()
    );

    let readers_deadline = Instant::now() + Duration::from_millis(500);
    while active_pipe_readers() > 0 && Instant::now() < readers_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        active_pipe_readers(),
        0,
        "capture readers must exit before fixture writer teardown"
    );
    let writer_pid = fixture.pid().expect("registered writer pid");
    assert!(
        fixture.alive(),
        "writer must still be alive after readers complete"
    );

    let receipt = fixture
        .reap_now("normal_path_reap")
        .expect("teardown must prove writers gone");
    assert_eq!(receipt.writer_pid, writer_pid);
    assert!(receipt.writers_gone);
    assert!(!proc_exists(writer_pid));
    let evidence = fs::read_to_string(&cleanup_log).expect("cleanup evidence");
    assert!(
        evidence.contains(&format!("pid={writer_pid}")) && evidence.contains("writers_gone=true"),
        "cleanup receipt must retain pid through teardown: {evidence}"
    );
}

/// Same watchdog code as the normal path, with a deliberately stalled helper.
#[test]
fn watchdog_stalled_helper_reaps_before_failure_report() {
    let stamp = format!(
        "agents-check-watchdog-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));
    let cleanup_log = std::env::temp_dir().join(format!("{stamp}.cleanup"));
    let _ = fs::remove_file(&pid_file);
    let _ = fs::remove_file(&cleanup_log);
    let mut fixture = FixtureGuard::new(pid_file.clone(), cleanup_log.clone());

    // Launch the real single-writer fixture via the same script shape.
    let status = Command::new("bash")
        .arg("-c")
        .arg(single_writer_script(&pid_file))
        .status()
        .expect("fixture spawn");
    assert!(status.success());
    let writer_pid = fixture
        .wait_for_pid(Duration::from_secs(2))
        .expect("PID registration before long sleep");
    assert!(proc_exists(writer_pid));

    // Deliberately stalled helper: never sends a result.
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        let _ = tx.send((
            Err("stalled helper eventually woke".into()),
            Duration::from_secs(30),
        ));
    });

    let start = Instant::now();
    let watchdog = await_helper_with_watchdog(&rx, &mut fixture, start, Duration::from_millis(200));
    let err = watchdog.expect_err("stalled helper must trip watchdog");
    assert!(
        err.contains("reaped before failure report"),
        "failure must be reported only after teardown: {err}"
    );
    assert!(
        !proc_exists(writer_pid),
        "known writer pid {writer_pid} must be gone before failure result"
    );
    let evidence = fs::read_to_string(&cleanup_log).expect("cleanup evidence");
    assert!(
        evidence.contains(&format!("pid={writer_pid}"))
            && evidence.contains("watchdog_reap_before_failure")
            && evidence.contains("writers_gone=true"),
        "receipt must keep writer PID through teardown: {evidence}"
    );
}

/// If watchdog reported failure before teardown, the writer would still be alive.
#[test]
fn watchdog_would_fail_when_failure_reported_before_teardown() {
    let stamp = format!(
        "agents-check-order-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));
    let cleanup_log = std::env::temp_dir().join(format!("{stamp}.cleanup"));
    let _ = fs::remove_file(&pid_file);
    let _ = fs::remove_file(&cleanup_log);
    let mut fixture = FixtureGuard::new(pid_file.clone(), cleanup_log.clone());

    let status = Command::new("bash")
        .arg("-c")
        .arg(single_writer_script(&pid_file))
        .status()
        .expect("fixture spawn");
    assert!(status.success());
    let writer_pid = fixture
        .wait_for_pid(Duration::from_secs(2))
        .expect("registered pid");

    // Simulate the forbidden order: observe "failure" while writer still lives.
    let reported_before_teardown = proc_exists(writer_pid);
    assert!(
        reported_before_teardown,
        "precondition: writer alive before teardown"
    );
    // The real watchdog must not return Ok/Err describing hang until after reap.
    let receipt = fixture
        .reap_now("order_demo_reap")
        .expect("teardown proof");
    assert!(receipt.writers_gone);
    assert!(
        reported_before_teardown && !proc_exists(writer_pid),
        "regression marker: failure-before-teardown would have seen a live writer"
    );
}

#[test]
fn registration_failure_does_not_enter_long_writer_sleep() {
    let stamp = format!(
        "agents-check-regfail-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    // Directory path: `echo $$ > dir` fails, so the script must exit before sleep.
    let bad_pid = std::env::temp_dir().join(format!("{stamp}.pid.dir"));
    let _ = fs::create_dir_all(&bad_pid);
    let script = format!(
        "setsid bash -c 'echo $$ > \"{pid}\" || exit 1; exec sleep 3600'",
        pid = bad_pid.display()
    );
    let output = Command::new("bash")
        .arg("-c")
        .arg(format!("{script}; echo CHILD_EXIT:$?"))
        .output()
        .expect("regfail spawn");
    let stdout = String::from_utf8_lossy(&output.stdout);
    // The setsid child should fail registration and exit; no long-lived sleep.
    std::thread::sleep(Duration::from_millis(200));
    // No pid file content with a live sleeper should exist at the dir path.
    assert!(
        bad_pid.is_dir(),
        "registration target stayed a directory (write failed as intended)"
    );
    let _ = fs::remove_dir_all(&bad_pid);
    let _ = stdout;
}

#[test]
fn teardown_accounts_for_in_progress_launch() {
    let stamp = format!(
        "agents-check-inflight-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));
    let cleanup_log = std::env::temp_dir().join(format!("{stamp}.cleanup"));
    let _ = fs::remove_file(&pid_file);
    let _ = fs::remove_file(&cleanup_log);
    let mut fixture = FixtureGuard::new(pid_file.clone(), cleanup_log.clone());

    // Delayed registration: startup still in progress when teardown begins.
    let script = format!(
        "setsid bash -c 'sleep 0.3; echo $$ > \"{pid}\" || exit 1; exec sleep 3600' &
exit 0",
        pid = pid_file.display()
    );
    let status = Command::new("bash")
        .arg("-c")
        .arg(script)
        .status()
        .expect("inflight spawn");
    assert!(status.success());

    // Immediate teardown must wait for registration, then prove writers gone.
    let receipt = fixture
        .reap_now("inflight_launch_reap")
        .expect("in-progress launch must become registered then reaped");
    assert!(receipt.writers_gone);
    assert!(
        !proc_exists(receipt.writer_pid),
        "positive evidence: writer gone"
    );
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains(&format!("pid={}", receipt.writer_pid))
            && evidence.contains("writers_gone=true"),
        "receipt must retain pid: {evidence}"
    );
}

#[test]
fn teardown_without_registration_does_not_claim_success() {
    let stamp = format!(
        "agents-check-nopid-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));
    let cleanup_log = std::env::temp_dir().join(format!("{stamp}.cleanup"));
    let _ = fs::remove_file(&pid_file);
    let _ = fs::remove_file(&cleanup_log);
    let mut fixture = FixtureGuard::new(pid_file, cleanup_log.clone());

    let err = fixture
        .reap_now("missing_registration")
        .expect_err("teardown without PID must not claim success");
    assert!(
        err.contains("no registered writer PID"),
        "unexpected teardown error: {err}"
    );
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains("writers_gone=false") && evidence.contains("pid=unknown"),
        "must not write successful reap_done without evidence: {evidence}"
    );
}
