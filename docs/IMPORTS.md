# Imports

Axi supports source imports from .al library files and .axi source files.

Use an import directive at the top level:

```axi
!import <math.al>
!import <helpers.axi>
```

Relative paths are resolved from the directory containing the importing file. Imports can contain other imports. A file is loaded once per compilation unit, and circular imports are reported as errors.

Project-local packages are resolved from the project's packages directory. A package named json can expose one of these entry files:

- packages/json/src/lib.al
- packages/json/lib.al
- packages/json/src/lib.axi
- packages/json/lib.axi

Import it with:

```axi
!import <package:json>
```

Package installation and publishing commands are planned for a later package-manager milestone.