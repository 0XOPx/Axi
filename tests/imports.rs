use std::{fs,process::Command};

#[test]
fn imports_al_library() {
    let root = std::env::temp_dir().join(format!("axi-import-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/main.axi"), "!import <math.al>\nfn main() {\n    print(square(9))\n}\n").unwrap();
    fs::write(root.join("src/math.al"), "fn square(value) {\n    return value * value\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", root.join("src/main.axi").to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("81"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn detects_circular_imports() {
    let root = std::env::temp_dir().join(format!("axi-import-cycle-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("main.axi"), "!import <other.al>\n").unwrap();
    fs::write(root.join("other.al"), "!import <main.axi>\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["check", root.join("main.axi").to_str().unwrap()]).output().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Circular import"));
    fs::remove_dir_all(root).unwrap();
}
