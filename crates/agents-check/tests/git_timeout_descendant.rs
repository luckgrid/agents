//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::run_command_timeout_for_test;
use std::fs;
use std::process::Command;
use std::time::Instant;

#[test]
fn descendant_cleanup_is_bounded_and_reaped() {
    let stamp = format!(
        "agents-check-descendant-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    );
    let pid_file = std::env::temp_dir().join(format!("{stamp}.pid"));

    let mut cmd = Command::new("bash");
    // Start a descendant, record its PID, then keep the direct child running so
    // run_command_timeout_60s takes the timeout/kill path.
    let script = format!("sleep 30 & echo $! > '{}' ; sleep 30", pid_file.display());
    cmd.arg("-c").arg(script);

    let start = Instant::now();
    let err = run_command_timeout_for_test(cmd, std::time::Duration::from_secs(2))
        .expect_err("capture must be unusable");
    let elapsed = start.elapsed().as_secs_f64();

    assert!(
        err.contains("timed out") || err.contains("capture"),
        "expected bounded timeout/capture error, got {err}"
    );
    assert!(
        elapsed < 10.0,
        "cleanup must stay bounded; elapsed={elapsed}"
    );

    // Evidence of descendant cleanup: recorded child PID no longer exists.
    let mut pid_txt = None;
    for _ in 0..20 {
        if let Ok(s) = fs::read_to_string(&pid_file) {
            pid_txt = Some(s);
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let pid_txt = pid_txt.expect("pid file");
    let child_pid: i32 = pid_txt.trim().parse().expect("pid int");
    // Verify cleanup before teardown: the descendant should be reaped shortly
    // after bounded timeout handling completes.
    let proc_path = std::path::Path::new("/proc").join(child_pid.to_string());
    let mut alive = proc_path.exists();
    if alive {
        for _ in 0..20 {
            std::thread::sleep(std::time::Duration::from_millis(50));
            if !proc_path.exists() {
                alive = false;
                break;
            }
        }
    }
    assert!(
        !alive,
        "descendant pid {child_pid} still alive after bounded cleanup"
    );

    let _ = fs::remove_file(&pid_file);
}
