//! Integration tests that run the `dreamscaper` binary with command-line arguments.

use std::io::Read;
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

/// The time limit of the run. 120 ticks at 60 Hz take about 2 seconds.
const RUN_LIMIT: Duration = Duration::from_secs(60);

#[test]
fn bounded_headless_run_exits_zero() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_dreamscaper"))
        .args(["--headless", "--ticks", "120"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("the dreamscaper binary must start");

    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the child status must be readable") {
            break status;
        }
        if start.elapsed() > RUN_LIMIT {
            child.kill().expect("the child must stop on kill");
            child.wait().expect("the killed child must be reaped");
            panic!("the headless run did not stop in {RUN_LIMIT:?}");
        }
        sleep(Duration::from_millis(100));
    };

    let mut stdout = String::new();
    child
        .stdout
        .take()
        .expect("stdout must be piped")
        .read_to_string(&mut stdout)
        .expect("stdout must be UTF-8");
    assert!(status.success(), "{status}\n{stdout}");
    assert!(
        stdout.contains("Headless simulation reached target of 120 ticks"),
        "{stdout}"
    );
}
