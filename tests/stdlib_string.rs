use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn string_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-string-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <string.al>\nfn main() {\n print(string_length(\"Axi\"))\n print(string_is_empty(\"\"))\n print(string_equals(\"cat\", \"cat\"))\n print(string_not_equals(\"cat\", \"dog\"))\n print(string_or(\"\", \"default\"))\n print(string_or(\"Axi\", \"default\"))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["3", "true", "true", "true", "default", "Axi"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
