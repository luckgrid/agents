//! AG-R8: bounded cleanup when descendants hold inherited pipe writers.

use agents_check::util::run_command_timeout_for_test;
use std::fs;
use std::process::Command;
use std::time::{Duration, Instant};

/// Direct child exits quickly while a descendant outside the original process
/// group keeps an inherited stdout pipe writer open. Cleanup must return
/// bounded and must not rely on process-group kill closing the readers.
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

    let mut cmd = Command::new("bash");
    // setsid leaves the Command process group. After this shell exits, killpg
    // cannot close the detached writer's end of the capture pipe.
    let script = format!(
        "setsid bash -c 'echo $$ > \"{pid}\"; while :; do printf x; sleep 1; done' &
exit 0",
        pid = pid_file.display()
    );
    cmd.arg("-c").arg(script);

    let start = Instant::now();
    let err = run_command_timeout_for_test(cmd, Duration::from_secs(2))
        .expect_err("capture must be unusable while a detached writer holds the pipe");
    let elapsed = start.elapsed().as_secs_f64();

    assert!(
        err.contains("timed out") || err.contains("capture"),
        "expected bounded timeout/capture error, got {err}"
    );
    assert!(
        elapsed < 10.0,
        "cleanup must stay bounded without unconditional reader joins; elapsed={elapsed}"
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
    let status = Command::new("kill")
        .args(["-9", &child_pid.to_string()])
        .status()
        .expect("kill spawn");
    assert!(status.success(), "kill -9 {child_pid}");

    let mut alive = proc_path.exists();
    for _ in 0..40 {
        if !alive {
            break;
        }
        std::thread::sleep(Duration::from_millis(50));
        alive = proc_path.exists();
    }
    assert!(!alive, "fixture teardown must reap detached pid {child_pid}");

    let _ = fs::remove_file(&pid_file);
}
