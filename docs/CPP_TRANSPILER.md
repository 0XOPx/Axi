# C++ Transpiler

Generate a C++ translation unit with `axi transpile file.axi -o file.cpp`. On Windows, `axi build file.axi` invokes `cl.exe` with `/std:c++20` and `/EHsc`. The current backend is an initial subset and is not feature-equivalent to the interpreter.
