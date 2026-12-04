use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn boolean_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-boolean-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <boolean.al>\nfn main() {\n print(logical_not(true))\n print(logical_and(true, false))\n print(logical_or(true, false))\n print(logical_xor(true, false))\n print(logical_xor(true, true))\n print(is_true(true))\n print(is_false(false))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["false", "true", "true", "true", "false", "true", "true"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
