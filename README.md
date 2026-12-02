# Axi

Axi is an experimental programming-language implementation written in Rust. It includes a tree-walking interpreter and a C++ source generator with an MSVC native build backend.

## Build

```powershell
cargo build
cargo test
```

## Create a project

```powershell
axi new HelloAxi
cd HelloAxi
```

This creates:

```text
HelloAxi/
├── axi.toml
└── src/
    └── main.axi
```

## Project manifest

```toml
[package]
name = "HelloAxi"
version = "1.0.0"
entry = "src/main.axi"

[build]
output = "build"
cpp_standard = "c++20"
compiler = "msvc"
```

The `entry` path is relative to the project root. The build output directory must be a relative path without parent-directory traversal. Supported C++ standards are `c++17`, `c++20`, and `c++latest`. The current native compiler backend supports MSVC.

## Project commands

Run these commands from the project directory or one of its subdirectories:

```powershell
axi init
axi check
axi run
axi build
axi clean
```

- `axi init` initializes the current directory with an `axi.toml` and starter source file.
- `axi check` parses the configured entry file.
- `axi run` executes the entry file with the Axi interpreter.
- `axi build` generates C++ and compiles it into `build/<package-name>.exe` using MSVC.
- `axi clean` removes the configured build output directory.

## File commands

The original single-file commands remain available:

```powershell
axi run examples/hello.axi
axi check examples/hello.axi
axi transpile examples/hello.axi -o build/hello.cpp
axi build examples/hello.axi
axi version
```

Native builds require Windows and Microsoft C++ Build Tools with `cl.exe` available.

## Example

```axi
let name = "Axi"
fn main() {
    print("Hello from " + name)
}
```

The current implementation supports basic variables, functions, return statements, conditionals, while loops, arrays, strings, numbers, booleans, arithmetic, comparisons, logical operators, and the `print`, `input`, and `len` built-ins.

## Current limitations

Axi is not yet a complete general-purpose language. Static type checking, assignment expressions, typed function signatures, structs, modules/imports, comprehensive standard-library coverage, source-span diagnostics, and interpreter/transpiler behavioral parity remain unfinished. The C++ backend currently handles only a subset of interpreter programs. The documentation describes the implemented subset rather than promising unsupported features.
