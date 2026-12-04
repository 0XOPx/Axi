use std::process::Command;

#[test]
fn fizzbuzz_example_prints_expected_sequence() {
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", "examples/fizzbuzz.axi"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let lines: Vec<_> = String::from_utf8_lossy(&output.stdout).lines().map(str::to_owned).collect();
    assert_eq!(lines, ["1", "2", "Fizz", "4", "Buzz", "Fizz", "7", "8", "Fizz", "Buzz", "11", "Fizz", "13", "14", "FizzBuzz"]);
}
