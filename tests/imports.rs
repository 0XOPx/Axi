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

#[test]
fn installs_and_imports_local_package() {
    let root = std::env::temp_dir().join(format!("axi-package-test-{}", std::process::id()));
    let package = std::env::temp_dir().join(format!("axi-local-package-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    let _ = fs::remove_dir_all(&package);
    fs::create_dir_all(root.join("src")).unwrap();
    fs::create_dir_all(package.join("src")).unwrap();
    fs::write(root.join("axi.toml"), "[package]\nname = \"TestProject\"\nversion = \"1.0.0\"\nentry = \"src/main.axi\"\n").unwrap();
    fs::write(root.join("src/main.axi"), "!import <package:LocalMath>\nfn main() {\n    print(triple(7))\n}\n").unwrap();
    fs::write(package.join("axi.toml"), "[package]\nname = \"LocalMath\"\nversion = \"1.0.0\"\n").unwrap();
    fs::write(package.join("src/lib.al"), "fn triple(value) {\n    return value * 3\n}\n").unwrap();
    let install = Command::new(env!("CARGO_BIN_EXE_axi")).args(["install", package.to_str().unwrap()]).current_dir(&root).output().unwrap();
    assert!(install.status.success(), "{}", String::from_utf8_lossy(&install.stderr));
    let run = Command::new(env!("CARGO_BIN_EXE_axi")).arg("run").current_dir(&root).output().unwrap();
    assert!(run.status.success(), "{}", String::from_utf8_lossy(&run.stderr));
    assert!(String::from_utf8_lossy(&run.stdout).contains("21"));
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir_all(package);
}

#[test]
fn imports_installed_standard_library() {
    let root = std::env::temp_dir().join(format!("axi-stdlib-test-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("main.axi"), "!import <math.al>\nfn main() {\n    print(square(12))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", root.join("main.axi").to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert!(String::from_utf8_lossy(&output.stdout).contains("144"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn numeric_and_conversion_builtins_work() {
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", "examples/builtins.axi"]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["4", "9", "3", "4", "3", "4", "9", "42", "12.5", "boolean"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
}
