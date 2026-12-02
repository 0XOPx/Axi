# Imports

Axi supports imports from .al library files, .axi source files, the installed standard library, and local project packages.

## Source imports

Use an import directive at the top level:

```axi
!import <math.al>
!import <helpers.axi>
```

Relative paths are resolved from the directory containing the importing file. Imports can contain other imports. A file is loaded once per compilation unit, and circular imports are reported as errors.

## Standard library

The Axi distribution includes starter libraries such as `math.al` and `string.al`. The interpreter searches beside the Axi executable in its `stdlib` directory. Cargo development builds also search the repository's `stdlib` directory.

## Local packages

A package must have an `axi.toml` file with a `[package]` section and a valid package name. It must expose one of these library entry files:

- `src/lib.al`
- `lib.al`
- `src/lib.axi`
- `lib.axi`

Install a local package from a directory:

```powershell
axi install .\MyPackage
```

Import the package by its manifest name:

```axi
!import <package:MyPackage>
```

List and remove installed packages:

```powershell
axi list
axi uninstall MyPackage
```

Packages are copied into the current project's `packages` directory. Package installation currently supports local directories. A hosted package index, remote downloads, version resolution, and publishing are not implemented yet.
