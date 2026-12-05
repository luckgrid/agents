//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc;
use std::time::{Duration, Instant};

fn reap_pid(pid: i32) {
    let _ = Command::new("kill")
        .args(["-9", &pid.to_string()])
        .status();
    let proc_path = std::path::Path::new("/proc").join(pid.to_string());
    for _ in 0..40 {
        if !proc_path.exists() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// Always reaps the detached fixture writer, including on panic / hang paths.
struct FixtureGuard {
    pid_file: PathBuf,
    pid: Option<i32>,
}

impl FixtureGuard {
    fn new(pid_file: PathBuf) -> Self {
        Self {
            pid_file,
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
        self.pid
            .map(|p| std::path::Path::new("/proc").join(p.to_string()).exists())
            .unwrap_or(false)
    }

    fn reap_now(&mut self) {
        if let Some(pid) = self.pid.take() {
            reap_pid(pid);
        } else if let Ok(s) = fs::read_to_string(&self.pid_file) {
            if let Ok(pid) = s.trim().parse::<i32>() {
                reap_pid(pid);
            }
        }
        let _ = fs::remove_file(&self.pid_file);
    }
}

impl Drop for FixtureGuard {
    fn drop(&mut self) {
        self.reap_now();
    }
}

/// Direct child exits quickly while a descendant outside the original process
/// group keeps an inherited stdout pipe writer open. Cleanup must return
/// bounded, release capture readers while the writer still lives, and the test
/// must tear the fixture down before reporting a hang/failure.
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
    let _ = fs::remove_file(&pid_file);
    let mut fixture = FixtureGuard::new(pid_file.clone());

    let mut cmd = Command::new("bash");
    // setsid leaves the Command process group. Hold inherited pipes open
    // without writing so the escaped writer survives reader cancel/drop.
    let script = format!(
        "setsid bash -c 'echo $$ > \"{pid}\"; while :; do sleep 1; done' &
exit 0",
        pid = pid_file.display()
    );
    cmd.arg("-c").arg(script);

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
                    // Bounded fixture teardown BEFORE reporting the hang.
                    fixture.reap_now();
                    panic!(
                        "helper hung beyond {:?}; fixture reaped before failure report",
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

    // Distinguish reader exit from fixture writer teardown: readers must be
    // gone while the detached writer is still alive.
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
        "detached fixture writer must still hold its pipe after readers exit"
    );

    // Explicit bounded teardown (Drop also covers panic paths).
    fixture.reap_now();
    assert!(
        !std::path::Path::new("/proc").join(writer_pid.to_string()).exists(),
        "fixture teardown must reap detached writer {writer_pid}"
    );
}
