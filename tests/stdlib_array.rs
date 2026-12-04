use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn array_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-array-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <array.al>\nfn main() {\n let empty = []\n let values = [4, 8, 15, 16, 23, 42]\n print(array_length(values))\n print(array_is_empty(empty))\n print(array_has_items(values))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["6", "true", "true"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
