# Axi Projects

## Create a project

Run:

```powershell
axi new HelloAxi
cd HelloAxi
```

A new project contains an `axi.toml` manifest and a `src/main.axi` entry file. The build directory is created when a native build runs.

## Manifest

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

The package name accepts ASCII letters, numbers, underscores, and hyphens. The entry path is relative to the project root. Build output must remain inside the build directory.

## Workflow

```powershell
axi check
axi run
axi build
axi clean
```

Use `axi check` to parse the project and expand imports. Use `axi run` for interpreter execution. Native builds currently require Windows and MSVC.

## Local packages

Install a local package with `axi install <directory>`. The package manifest name becomes its import name:

```axi
!import <package:MyPackage>
```

Installed packages are stored in the project's `packages` directory.
