//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.
//!
//! Launch ownership: every fixture is supervised by a `LaunchHandle` that
//! learns the writer PID from launch stdout before any long sleep. Teardown
//! and watchdog always cancel via that identity; an optional readiness file is
//! never required for cleanup.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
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

#[derive(Clone, Debug)]
struct TeardownReceipt {
    writer_pid: i32,
    writers_gone: bool,
    note: String,
}

#[derive(Clone, Debug)]
struct LaunchOpts {
    ready_file: Option<PathBuf>,
    ready_delay_ms: u64,
    fail_registration: bool,
    sleep_secs: u64,
}

impl Default for LaunchOpts {
    fn default() -> Self {
        Self {
            ready_file: None,
            ready_delay_ms: 0,
            fail_registration: false,
            sleep_secs: 3600,
        }
    }
}

struct LaunchHandle {
    writer_pid: i32,
    ready_file: Option<PathBuf>,
    cleanup_log: PathBuf,
    child: Option<std::process::Child>,
    backup_stop: Option<mpsc::Sender<()>>,
    backup: Option<std::thread::JoinHandle<()>>,
    torn_down: bool,
    helper_path: PathBuf,
}

impl LaunchHandle {
    fn launch(opts: LaunchOpts, cleanup_log: PathBuf) -> Result<Self, String> {
        let helper_path = cleanup_log.with_extension("launch.sh");
        let fail_reg = if opts.fail_registration { "1" } else { "0" };
        let body = "#!/usr/bin/env bash\nset -euo pipefail\necho $$\nif [[ -n \"${READY_FILE:-}\" ]]; then\n  if [[ \"${READY_DELAY_MS:-0}\" -gt 0 ]]; then\n    sleep \"$(awk -v ms=\"$READY_DELAY_MS\" 'BEGIN{printf \"%.3f\", ms/1000.0}')\"\n  fi\n  if [[ \"${FAIL_REG:-0}\" == \"1\" ]]; then\n    echo $$ > \"$READY_FILE\" || exit 11\n  else\n    echo $$ > \"$READY_FILE\" || exit 12\n  fi\nfi\nexec sleep \"${SLEEP_SECS:-3600}\"\n";
        fs::write(&helper_path, body).map_err(|e| format!("write helper: {e}"))?;
        let _ = Command::new("chmod").args(["+x"]).arg(&helper_path).status();

        let mut cmd = Command::new("setsid");
        cmd.arg(&helper_path)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .env("FAIL_REG", fail_reg)
            .env("READY_DELAY_MS", opts.ready_delay_ms.to_string())
            .env("SLEEP_SECS", opts.sleep_secs.to_string());
        if let Some(path) = &opts.ready_file {
            cmd.env("READY_FILE", path);
        } else {
            cmd.env_remove("READY_FILE");
        }
        let mut child = cmd
            .spawn()
            .map_err(|e| format!("fixture spawn failed: {e}"))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "missing fixture stdout".to_string())?;
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        let identity_deadline = Instant::now() + Duration::from_secs(2);
        loop {
            line.clear();
            if Instant::now() >= identity_deadline {
                let _ = child.kill();
                let _ = child.wait();
                return Err("timed out waiting for launch identity".into());
            }
            match reader.read_line(&mut line) {
                Ok(0) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err("fixture exited before publishing launch identity".into());
                }
                Ok(_) => break,
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
                Err(e) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(format!("read launch identity: {e}"));
                }
            }
        }
        let writer_pid: i32 = line
            .trim()
            .parse()
            .map_err(|_| format!("invalid launch identity line: {line:?}"))?;
        if !proc_exists(writer_pid) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("launch identity pid {writer_pid} not alive"));
        }

        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let backup_pid = writer_pid;
        let backup = std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                if stop_rx.try_recv().is_ok() {
                    return;
                }
                if Instant::now() >= deadline {
                    reap_writer_group(backup_pid);
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        });

        Ok(Self {
            writer_pid,
            ready_file: opts.ready_file,
            cleanup_log,
            child: Some(child),
            backup_stop: Some(stop_tx),
            backup: Some(backup),
            torn_down: false,
            helper_path,
        })
    }

    fn writer_pid(&self) -> i32 {
        self.writer_pid
    }

    fn alive(&self) -> bool {
        proc_exists(self.writer_pid)
    }

    fn write_receipt(&self, receipt: &TeardownReceipt) {
        let line = format!(
            "cleanup note={} pid={} writers_gone={}\n",
            receipt.note, receipt.writer_pid, receipt.writers_gone
        );
        let _ = fs::write(&self.cleanup_log, line);
    }

    fn teardown(&mut self, note: &str) -> Result<TeardownReceipt, String> {
        let pid = self.writer_pid;
        reap_writer_group(pid);
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        let writers_gone = !proc_exists(pid);
        let receipt = TeardownReceipt {
            writer_pid: pid,
            writers_gone,
            note: note.to_string(),
        };
        self.write_receipt(&receipt);
        self.torn_down = true;
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
        if let Some(path) = &self.ready_file {
            let _ = fs::remove_file(path);
        }
        let _ = fs::remove_file(&self.helper_path);
        if !writers_gone {
            return Err(format!(
                "teardown incomplete: launch pid {pid} still alive after cancel"
            ));
        }
        Ok(receipt)
    }

    fn wait_exit_status(&mut self, expect: i32, bound: Duration) -> Result<(), String> {
        let start = Instant::now();
        let child = self
            .child
            .as_mut()
            .ok_or_else(|| "no child to wait on".to_string())?;
        loop {
            match child.try_wait() {
                Ok(Some(status)) => {
                    let code = status.code();
                    reap_writer_group(self.writer_pid);
                    self.torn_down = true;
                    if let Some(stop) = self.backup_stop.take() {
                        let _ = stop.send(());
                    }
                    if let Some(h) = self.backup.take() {
                        let _ = h.join();
                    }
                    let _ = fs::remove_file(&self.helper_path);
                    if code == Some(expect) {
                        return Ok(());
                    }
                    return Err(format!(
                        "expected child exit {expect}, got {code:?}; status={status}"
                    ));
                }
                Ok(None) => {
                    if start.elapsed() >= bound {
                        let _ = self.teardown("regfail_timeout_reap");
                        return Err(format!(
                            "child did not exit {expect} within {:?}; see cleanup evidence",
                            bound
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
        if !self.torn_down {
            reap_writer_group(self.writer_pid);
            if let Some(mut child) = self.child.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        } else {
            reap_writer_group(self.writer_pid);
        }
        if let Some(stop) = self.backup_stop.take() {
            let _ = stop.send(());
        }
        if let Some(h) = self.backup.take() {
            let _ = h.join();
        }
        let _ = fs::remove_file(&self.helper_path);
    }
}

fn await_helper_with_watchdog(
    rx: &mpsc::Receiver<(Result<std::process::Output, String>, Duration)>,
    launch: &mut LaunchHandle,
    start: Instant,
    helper_bound: Duration,
) -> Result<(Result<std::process::Output, String>, Duration), String> {
    loop {
        match rx.try_recv() {
            Ok(pair) => return Ok(pair),
            Err(mpsc::TryRecvError::Empty) => {
                if start.elapsed() >= helper_bound {
                    let known = launch.writer_pid();
                    let receipt = launch.teardown("watchdog_reap_before_failure")?;
                    assert_eq!(receipt.writer_pid, known);
                    assert!(receipt.writers_gone);
                    assert!(
                        !proc_exists(known),
                        "exact fixture writer {known} must be gone when failure returns"
                    );
                    return Err(format!(
                        "helper hung beyond {:?}; writer pid {known} reaped before failure report",
                        helper_bound
                    ));
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                let _ = launch.teardown("helper_disconnected");
                return Err("helper thread disconnected before result".into());
            }
        }
    }
}

fn adopt_writer(pid: i32, ready_file: Option<PathBuf>, cleanup_log: PathBuf) -> LaunchHandle {
    let (stop_tx, stop_rx) = mpsc::channel::<()>();
    let backup_pid = pid;
    LaunchHandle {
        writer_pid: pid,
        ready_file,
        cleanup_log,
        child: None,
        backup_stop: Some(stop_tx),
        backup: Some(std::thread::spawn(move || {
            let deadline = Instant::now() + Duration::from_secs(15);
            loop {
                if stop_rx.try_recv().is_ok() {
                    return;
                }
                if Instant::now() >= deadline {
                    reap_writer_group(backup_pid);
                    return;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
        })),
        torn_down: false,
        helper_path: PathBuf::from("/dev/null"),
    }
}

#[test]
fn retained_pipe_reader_lifetime_is_bounded() {
    let s = stamp("descendant");
    let sync_path = std::env::temp_dir().join(format!("{s}.sync"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&sync_path);
    let _ = fs::remove_file(&cleanup_log);

    let mut cmd = Command::new("bash");
    cmd.arg("-c").arg(format!(
        "setsid bash -c 'echo $$ > \"{sync}\"; exec sleep 3600' & for i in $(seq 1 200); do if [ -s \"{sync}\" ]; then exit 0; fi; sleep 0.01; done; exit 1",
        sync = sync_path.display()
    ));

    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    let adopt_deadline = Instant::now() + Duration::from_secs(2);
    let mut adopted_pid = None;
    while Instant::now() < adopt_deadline {
        if let Ok(txt) = fs::read_to_string(&sync_path) {
            if let Ok(pid) = txt.trim().parse::<i32>() {
                if proc_exists(pid) {
                    adopted_pid = Some(pid);
                    break;
                }
            }
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let adopted_pid = adopted_pid.expect("sync PID from helper fixture");
    let mut adopted = adopt_writer(adopted_pid, Some(sync_path.clone()), cleanup_log.clone());

    let (result, elapsed) =
        await_helper_with_watchdog(&rx, &mut adopted, start, Duration::from_secs(12))
            .expect("helper should finish");
    let err = result.expect_err("capture must fail while writer holds pipes");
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
        adopted.alive(),
        "escaped writer must still hold pipes after readers complete"
    );

    let receipt = adopted.teardown("normal_path_reap").expect("teardown proof");
    assert_eq!(receipt.writer_pid, adopted_pid);
    assert!(receipt.writers_gone);
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains(&format!("pid={adopted_pid}")) && evidence.contains("writers_gone=true"),
        "{evidence}"
    );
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
            fail_registration: false,
            sleep_secs: 3600,
        },
        cleanup_log.clone(),
    )
    .expect("launch");
    assert!(
        !ready.exists(),
        "precondition: registration still pending at watchdog start"
    );
    let known = launch.writer_pid();
    assert!(proc_exists(known));

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_secs(30));
        let _ = tx.send((Err("stalled".into()), Duration::from_secs(30)));
    });

    let start = Instant::now();
    let err = await_helper_with_watchdog(&rx, &mut launch, start, Duration::from_millis(150))
        .expect_err("watchdog must fire");
    assert!(
        err.contains("reaped before failure report"),
        "failure must follow teardown: {err}"
    );
    assert!(
        !proc_exists(known),
        "exact fixture writer {known} must be gone when failure returns"
    );
    let evidence = fs::read_to_string(&cleanup_log).expect("evidence");
    assert!(
        evidence.contains(&format!("pid={known}"))
            && evidence.contains("watchdog_reap_before_failure")
            && evidence.contains("writers_gone=true"),
        "{evidence}"
    );
}

#[test]
fn drop_cancels_pending_registration_from_launch_identity() {
    let s = stamp("drop-pending");
    let ready = std::env::temp_dir().join(format!("{s}.ready"));
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&ready);
    let _ = fs::remove_file(&cleanup_log);

    let launch = LaunchHandle::launch(
        LaunchOpts {
            ready_file: Some(ready.clone()),
            ready_delay_ms: 5000,
            fail_registration: false,
            sleep_secs: 30,
        },
        cleanup_log,
    )
    .expect("launch");
    let known = launch.writer_pid();
    assert!(proc_exists(known));
    assert!(!ready.exists(), "still pending registration");
    drop(launch);
    assert!(
        !proc_exists(known),
        "Drop must reap launch-owned writer during pending registration"
    );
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
            fail_registration: false,
            sleep_secs: 60,
        },
        cleanup_log,
    )
    .expect("launch");
    let known = launch.writer_pid();
    assert!(!ready.exists());
    let receipt = launch
        .teardown("pending_launch_window")
        .expect("teardown without readiness");
    assert_eq!(receipt.writer_pid, known);
    assert!(receipt.writers_gone);
    assert!(!proc_exists(known));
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
            fail_registration: true,
            sleep_secs: 3600,
        },
        cleanup_log,
    )
    .expect("launch publishes identity before registration attempt");
    let known = launch.writer_pid();
    launch
        .wait_exit_status(11, Duration::from_secs(2))
        .expect("registration failure must exit 11 quickly");
    assert!(
        !proc_exists(known),
        "failed registration must not leave a long sleep writer"
    );
}

#[test]
fn negative_gate_failure_before_teardown_sees_live_writer() {
    let s = stamp("neg-order");
    let cleanup_log = std::env::temp_dir().join(format!("{s}.cleanup"));
    let _ = fs::remove_file(&cleanup_log);
    let mut launch = LaunchHandle::launch(LaunchOpts::default(), cleanup_log).expect("launch");
    let known = launch.writer_pid();
    let seen_live_before_teardown = proc_exists(known);
    assert!(seen_live_before_teardown);
    let receipt = launch.teardown("neg_order").expect("reap");
    assert!(receipt.writers_gone);
    assert!(
        seen_live_before_teardown && !proc_exists(known),
        "bypass marker: failure-before-teardown would have seen live writer {known}"
    );
}
