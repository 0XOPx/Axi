# Axi

Axi is an experimental programming-language implementation written in Rust. It currently contains a small tree-walking interpreter and an early C++20 source generator intended for Microsoft Visual C++ (MSVC).

## Build

```powershell
cargo build
cargo test
```

## Commands

```powershell
cargo run -- run examples/hello.axi
cargo run -- check examples/hello.axi
cargo run -- transpile examples/hello.axi -o build/hello.cpp
cargo run -- build examples/hello.axi
cargo run -- version
```

The native build command requires Windows and Microsoft C++ Build Tools with `cl.exe` available.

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
