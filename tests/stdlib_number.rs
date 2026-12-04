use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn number_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-number-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <number.al>\nfn main() {\n print(is_number(12))\n print(is_integer(12.5))\n print(is_positive(8))\n print(is_negative(-8))\n print(is_zero(0))\n print(to_number(\"42.5\"))\n print(to_string(true))\n print(percentage(25, 100))\n print(percentage(10, 0))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["true", "false", "true", "true", "true", "42.5", "true", "25", "0"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
