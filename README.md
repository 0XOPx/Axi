<h1 align="center">Axi</h1>
<div align="center"><img src="axi.png"></div>


Axi is a programming language implemented in Rust. It includes a tree-walking interpreter, a C++ source generator, an MSVC native build backend, source imports, and project-local packages.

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

This creates an \`axi.toml\` project manifest and \`src/main.axi\`.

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

## Commands

```powershell
axi init
axi check
axi run
axi build /emoji
axi clean
axi install .\MyPackage
axi uninstall MyPackage
axi list
```

The interpreter includes `print`, `input`, `len`, `abs`, `sqrt`, `floor`, `ceil`, `round`, `min`, `max`, `str`, `number`, and `type` built-ins. The C++ transpiler supports these built-ins as well.

The package commands operate on local package directories. A package must contain an \`axi.toml\` manifest and one library entry file: \`src/lib.al\`, \`lib.al\`, \`src/lib.axi\`, or \`lib.axi\`. Installed packages are copied into the current project's \`packages\` directory.

## Imports

Import Axi Library files and Axi source files:

```axi
!import <math.al>
!import <helpers.axi>
!import <package:MyPackage>
```

Relative imports are resolved from the importing file. Installed standard-library files are also searched beside the Axi executable. Nested imports are supported, duplicate files are loaded once, and circular imports produce an error.

See [Import documentation](docs/IMPORTS.md).

## Single-file commands

```powershell
axi run examples/hello.axi
axi check examples/hello.axi
axi transpile examples/hello.axi -o build/hello.cpp
axi build examples/hello.axi
axi version
```

## Windows distribution

The release workflow publishes a portable ZIP and an NSIS installer. The installer uses the MUI2 interface, installs to Program Files, adds the installation directory to the machine PATH, creates Start Menu shortcuts, and removes only its own PATH entry during uninstall.

Native builds require Windows and Microsoft C++ Build Tools with \`cl.exe\` available.
