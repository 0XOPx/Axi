use std::{fs, process::Command, time::{SystemTime, UNIX_EPOCH}};

#[test]
fn geometry_library_functions_work() {
    let suffix = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    let root = std::env::temp_dir().join(format!("axi-geometry-{}-{suffix}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.axi");
    fs::write(&source, "!import <geometry.al>\nfn main() {\n print(square_area(5))\n print(rectangle_area(4, 6))\n print(triangle_area(10, 3))\n print(circle_area(2))\n print(circle_circumference(2))\n print(rectangle_perimeter(4, 6))\n}\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_axi")).args(["run", source.to_str().unwrap()]).output().unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    for expected in ["25", "24", "15", "12.566370614359172", "20"] {
        assert!(stdout.lines().any(|line| line == expected), "Missing {expected} in {stdout}");
    }
    fs::remove_dir_all(root).unwrap();
}
