use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn advanced_math_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-math-extra-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <math_extra.al>\nfn main() {\n print(clamp(15, 0, 10))\n print(sign(-42))\n print(is_even(12))\n print(is_odd(9))\n print(factorial(5))\n print(fibonacci(8))\n print(average(10, 20))\n print(lerp(0, 100, 0.25))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["10", "-1", "true", "true", "120", "21", "15", "25"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
