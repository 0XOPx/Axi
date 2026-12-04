use std::{io::Write, process::{Command, Stdio}};

#[test]
fn calculator_example_adds_two_numbers() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", "examples/calculator.axi"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"12\n+\n30\n").unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).lines().any(|line| line == "42"));
}
