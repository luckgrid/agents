//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn proc_exists(pid: i32) -> bool {
    std::path::Path::new("/proc").join(pid.to_string()).exists()
}

/// Tear down a setsid session leader and verify the single writer is gone.
fn reap_writer_group(pid: i32) {
    // setsid leader: negative PGID kills the whole fixture group.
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

struct FixtureGuard {
    pid_file: PathBuf,
    cleanup_log: PathBuf,
    pid: Option<i32>,
}

impl FixtureGuard {
    fn new(pid_file: PathBuf, cleanup_log: PathBuf) -> Self {
        Self {
            pid_file,
            cleanup_log,
            pid: None,
        }
    }

    fn poll_pid(&mut self) {
        if self.pid.is_some() {
            return;
        }
        if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                self.pid = Some(pid);
            }
        }
    }

    fn pid(&self) -> Option<i32> {
        self.pid
    }

    fn alive(&self) -> bool {
        self.pid.map(proc_exists).unwrap_or(false)
    }

    fn record_cleanup(&self, note: &str) {
        let pid = self
            .pid
            .map(|p| p.to_string())
            .unwrap_or_else(|| "unknown".into());
        let line = format!(
            "cleanup note={note} pid={pid} alive_before={}\n",
            self.alive()
        );
        let _ = fs::write(&self.cleanup_log, line);
    }

    /// Bound teardown: kill the writer group and verify every fixture pipe
    /// writer is gone before the caller reports failure.
    fn reap_now(&mut self) {
        self.poll_pid();
        self.record_cleanup("reap_begin");
        if let Some(pid) = self.pid.take() {
            reap_writer_group(pid);
            assert!(
                !proc_exists(pid),
                "fixture writer pid {pid} must be gone after group teardown"
            );
        } else if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                reap_writer_group(pid);
                assert!(
                    !proc_exists(pid),
                    "fixture writer pid {pid} must be gone after group teardown"
                );
            }
        }
        let _ = fs::remove_file(&self.pid_file);
        self.record_cleanup("reap_done");
    }
}

impl Drop for FixtureGuard {
    fn drop(&mut self) {
        // Best-effort; ignore assert paths during unwind by catching.
        let pid = self.pid.take();
        if let Some(pid) = pid {
            reap_writer_group(pid);
        } else if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                reap_writer_group(pid);
            }
        }
        let _ = fs::remove_file(&self.pid_file);
    }
}

fn start_single_writer_fixture(pid_file: &std::path::Path) -> Command {
    let mut cmd = Command::new("bash");
    // Single writer: exec sleep replaces bash so only one process holds the
    // inherited pipes (no sleep-child left behind).
    let script = format!(
        "setsid bash -c 'echo $$ > \"{pid}\"; exec sleep 3600' &
exit 0",
        pid = pid_file.display()
    );
    cmd.arg("-c").arg(script);
    cmd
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

    let cmd = start_single_writer_fixture(&pid_file);

    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    let helper_bound = Duration::from_secs(12);
    let (result, elapsed) = loop {
        fixture.poll_pid();
        match rx.try_recv() {
            Ok(pair) => break pair,
            Err(mpsc::TryRecvError::Empty) => {
                if start.elapsed() >= helper_bound {
                    fixture.reap_now();
                    let evidence = fs::read_to_string(&cleanup_log).unwrap_or_default();
                    panic!(
                        "helper hung beyond {:?}; fixture reaped before failure report; evidence={evidence}",
                        helper_bound
                    );
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(mpsc::TryRecvError::Disconnected) => {
                fixture.reap_now();
                panic!("helper thread disconnected before result");
            }
        }
    };

    let err = match result {
        Err(e) => e,
        Ok(_) => {
            fixture.reap_now();
            panic!("capture must be unusable while a detached writer holds the pipe");
        }
    };

    assert!(
        err.contains("timed out") || err.contains("capture"),
        "expected bounded timeout/capture error, got {err}"
    );
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "cleanup must stay bounded; elapsed={}",
        elapsed.as_secs_f64()
    );

    fixture.poll_pid();
    let readers_deadline = Instant::now() + Duration::from_millis(500);
    while active_pipe_readers() > 0 && Instant::now() < readers_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        active_pipe_readers(),
        0,
        "capture readers must exit before fixture writer teardown"
    );
    let writer_pid = fixture.pid().expect("detached fixture pid");
    assert!(
        fixture.alive(),
        "single fixture writer must still hold its pipe after readers exit"
    );

    fixture.reap_now();
    assert!(
        !proc_exists(writer_pid),
        "fixture teardown must reap single writer {writer_pid}"
    );
    let evidence = fs::read_to_string(&cleanup_log).expect("cleanup evidence");
    assert!(
        evidence.contains("reap_done"),
        "cleanup evidence missing: {evidence}"
    );
}

/// Exercise the watchdog failure path safely: tear down the writer group and
/// record evidence before the failure is reported.
#[test]
fn watchdog_path_reaps_writers_before_failure_report() {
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

    // Start a single detached writer without a completing helper.
    let status = Command::new("bash")
        .arg("-c")
        .arg(format!(
            "setsid bash -c 'echo $$ > \"{pid}\"; exec sleep 3600' &",
            pid = pid_file.display()
        ))
        .status()
        .expect("spawn fixture");
    assert!(status.success());

    let mut fixture = FixtureGuard::new(pid_file.clone(), cleanup_log.clone());
    for _ in 0..40 {
        fixture.poll_pid();
        if fixture.pid().is_some() {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let writer_pid = fixture.pid().expect("watchdog fixture pid");
    assert!(fixture.alive(), "fixture must be alive before watchdog");

    let caught = catch_unwind(AssertUnwindSafe(|| {
        let start = Instant::now();
        let bound = Duration::from_millis(150);
        loop {
            fixture.poll_pid();
            if start.elapsed() >= bound {
                // Readers are not running in this path; still require writers
                // gone before reporting failure.
                fixture.reap_now();
                assert!(
                    !proc_exists(writer_pid),
                    "all fixture writers must be gone before failure report"
                );
                panic!("WATCHDOG_CLEANUP_OK");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }));

    let err = caught.err().expect("watchdog path must report failure");
    let msg = err
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| err.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert!(
        msg.contains("WATCHDOG_CLEANUP_OK"),
        "expected watchdog cleanup marker, got {msg}"
    );
    assert!(!proc_exists(writer_pid), "writers gone after watchdog path");
    let evidence = fs::read_to_string(&cleanup_log).expect("cleanup evidence");
    assert!(
        evidence.contains("reap_done"),
        "watchdog cleanup evidence missing: {evidence}"
    );
}
