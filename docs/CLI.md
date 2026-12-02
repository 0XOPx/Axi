# CLI

## Project commands

- `axi new <name>`: create a project.
- `axi init`: initialize the current directory.
- `axi run`: run the configured project entry point.
- `axi check`: parse the configured project entry point.
- `axi build [/emoji]`: generate C++ and compile with MSVC. `/emoji` passes MSVC's `/utf-8` option for UTF-8 source and execution character sets.
- `axi clean`: remove the project build directory.

## Packages

- `axi install <directory>`: install a local package into the current project.
- `axi uninstall <name>`: remove a local package.
- `axi list`: list local packages.

## File commands

- `axi run file.axi`
- `axi check file.axi`
- `axi transpile file.axi [-o file.cpp]`
- `axi build file.axi [/emoji]`
- `axi version`
- `axi help`
