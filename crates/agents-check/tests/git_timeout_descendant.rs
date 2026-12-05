//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::{active_pipe_readers, run_command_timeout_for_test};
use std::fs;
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

/// Direct child exits quickly while a descendant outside the original process
/// group keeps an inherited stdout pipe writer open. Cleanup must return
/// bounded, release capture readers, and the test must not hang if the helper
/// regresses to an unconditional join.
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

    // Independent watchdog: if the helper hangs, still tear the fixture down.
    let watch_pid_file = pid_file.clone();
    let (watch_stop_tx, watch_stop_rx) = mpsc::channel::<()>();
    let watchdog = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(15);
        loop {
            if watch_stop_rx.try_recv().is_ok() {
                return;
            }
            if Instant::now() >= deadline {
                if let Ok(s) = fs::read_to_string(&watch_pid_file) {
                    if let Ok(pid) = s.trim().parse::<i32>() {
                        reap_pid(pid);
                    }
                }
                return;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    });

    let mut cmd = Command::new("bash");
    // setsid leaves the Command process group. After this shell exits, killpg
    // cannot close the detached writer's end of the capture pipe.
    let script = format!(
        // Hold inherited stdout/stderr open without writing so closing the
        // capture read ends unblocks readers via EBADF/EOF while the escaped
        // writer process stays alive (no SIGPIPE).
        "setsid bash -c 'echo $$ > \"{pid}\"; while :; do sleep 1; done' &
exit 0",
        pid = pid_file.display()
    );
    cmd.arg("-c").arg(script);

    // Run the helper on a side thread so this test can fail closed if it hangs.
    let (tx, rx) = mpsc::channel();
    let start = Instant::now();
    std::thread::spawn(move || {
        let result = run_command_timeout_for_test(cmd, Duration::from_secs(2));
        let _ = tx.send((result, start.elapsed()));
    });

    let (result, elapsed) = rx
        .recv_timeout(Duration::from_secs(12))
        .expect("helper must return within independent watchdog bound");
    let err = result.expect_err("capture must be unusable while a detached writer holds the pipe");

    assert!(
        err.contains("timed out") || err.contains("capture"),
        "expected bounded timeout/capture error, got {err}"
    );
    assert!(
        elapsed.as_secs_f64() < 10.0,
        "cleanup must stay bounded; elapsed={}",
        elapsed.as_secs_f64()
    );

    // Capture readers must have released before fixture teardown.
    let readers_deadline = Instant::now() + Duration::from_millis(500);
    while active_pipe_readers() > 0 && Instant::now() < readers_deadline {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(
        active_pipe_readers(),
        0,
        "capture readers must exit and release FDs before fixture teardown"
    );

    // Bounded fixture teardown: the detached holder is outside the original
    // group, so reap it explicitly after the API returned.
    let mut pid_txt = None;
    for _ in 0..40 {
        if let Ok(s) = fs::read_to_string(&pid_file) {
            if !s.trim().is_empty() {
                pid_txt = Some(s);
                break;
            }
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let pid_txt = pid_txt.expect("detached descendant pid file");
    let child_pid: i32 = pid_txt.trim().parse().expect("pid int");
    let proc_path = std::path::Path::new("/proc").join(child_pid.to_string());

    // Retained-pipe scenario requires the holder to survive original-group cleanup.
    assert!(
        proc_path.exists(),
        "detached pid {child_pid} should still be alive after bounded API return"
    );
    reap_pid(child_pid);
    assert!(
        !proc_path.exists(),
        "fixture teardown must reap detached pid {child_pid}"
    );

    let _ = fs::remove_file(&pid_file);
    let _ = watch_stop_tx.send(());
    let _ = watchdog.join();
}
