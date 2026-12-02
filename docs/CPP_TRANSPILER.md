# C++ Transpiler

Generate a C++ translation unit with `axi transpile file.axi -o file.cpp`. On Windows, `axi build file.axi` invokes `cl.exe` with the C++ standard configured in `axi.toml` and `/EHsc`.

The transpiler expands `.al` and `.axi` imports before generating C++. It supports the built-in output, input, length, math, and value-conversion functions. The generated C++ uses C++20 features and the current backend remains a subset of the full language.
