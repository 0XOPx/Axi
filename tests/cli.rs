use std::process::Command;
#[test] fn help_runs(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).arg("help").output().unwrap();assert!(x.status.success());}
#[test] fn interpreter_runs(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).args(["run","examples/hello.axi"]).output().unwrap();assert!(x.status.success(),"{}",String::from_utf8_lossy(&x.stderr));assert!(String::from_utf8_lossy(&x.stdout).contains("Hello from Axi"));}
#[test] fn cpp_is_generated(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).args(["transpile","examples/hello.axi","-o","target/test.cpp"]).output().unwrap();assert!(x.status.success());assert!(std::fs::read_to_string("target/test.cpp").unwrap().contains("#include <iostream>"));}

#[test]
fn project_new_and_check_work(){
 let path=std::env::temp_dir().join(format!("axi-project-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
 let created=Command::new(env!("CARGO_BIN_EXE_axi")).args(["new",path.to_str().unwrap()]).output().unwrap();
 assert!(created.status.success(),"{}",String::from_utf8_lossy(&created.stderr));
 assert!(path.join("axi.toml").is_file());
 assert!(path.join("src/main.axi").is_file());
 let checked=Command::new(env!("CARGO_BIN_EXE_axi")).arg("check").current_dir(&path).output().unwrap();
 assert!(checked.status.success(),"{}",String::from_utf8_lossy(&checked.stderr));
 let cleaned=Command::new(env!("CARGO_BIN_EXE_axi")).arg("clean").current_dir(&path).output().unwrap();
 assert!(cleaned.status.success(),"{}",String::from_utf8_lossy(&cleaned.stderr));
 std::fs::remove_dir_all(path).unwrap();
}
