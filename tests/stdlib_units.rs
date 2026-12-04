use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn unit_conversion_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-units-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <units.al>\nfn main() {\n print(celsius_to_fahrenheit(0))\n print(fahrenheit_to_celsius(32))\n print(kilometers_to_miles(10))\n print(miles_to_kilometers(10))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["32", "0", "6.21371", "16.093"] {
        assert!(stdout.lines().any(|line| line.starts_with(expected)), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
