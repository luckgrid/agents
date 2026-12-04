//! AG-R8: direct-child exit while a descendant holds an inherited pipe writer
//! must bound, reap via process-group kill, and treat capture as unusable.

use agents_check::util::run_command_timeout_60s;
use std::process::Command;
use std::time::Instant;

#[test]
fn descendant_held_pipe_times_out_and_reaps() {
    std::env::set_var("AGENTS_CHECK_GIT_TIMEOUT_SECS", "2");
    let mut cmd = Command::new("bash");
    // Child exits 0 immediately; background sleep keeps the pipe writer open.
    cmd.arg("-c").arg("sleep 30 & exit 0");
    let start = Instant::now();
    let err = run_command_timeout_60s(cmd).expect_err("capture must be unusable");
    let elapsed = start.elapsed().as_secs_f64();
    assert!(
        err.contains("timed out"),
        "expected timeout diagnostic, got {err}"
    );
    assert!(
        elapsed < 10.0,
        "cleanup must not wait for the full descendant sleep; elapsed={elapsed}"
    );
}
