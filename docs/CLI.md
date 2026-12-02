# CLI

## Project commands

- `axi new <name>`: create a project.
- `axi init`: initialize the current directory.
- `axi run`: run the configured project entry point.
- `axi check`: parse the configured project entry point.
- `axi build`: generate C++ and compile with MSVC.
- `axi clean`: remove the project build directory.

## Packages

- `axi install <directory>`: install a local package into the current project.
- `axi uninstall <name>`: remove a local package.
- `axi list`: list local packages.

## File commands

- `axi run file.axi`
- `axi check file.axi`
- `axi transpile file.axi [-o file.cpp]`
- `axi build file.axi`
- `axi version`
- `axi help`
