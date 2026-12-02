use std::process::Command;
#[test] fn help_runs(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).arg("help").output().unwrap();assert!(x.status.success());}
#[test] fn interpreter_runs(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).args(["run","examples/hello.axi"]).output().unwrap();assert!(x.status.success(),"{}",String::from_utf8_lossy(&x.stderr));assert!(String::from_utf8_lossy(&x.stdout).contains("Hello from Axi"));}
#[test] fn cpp_is_generated(){let x=Command::new(env!("CARGO_BIN_EXE_axi")).args(["transpile","examples/hello.axi","-o","target/test.cpp"]).output().unwrap();assert!(x.status.success());assert!(std::fs::read_to_string("target/test.cpp").unwrap().contains("#include <iostream>"));}
