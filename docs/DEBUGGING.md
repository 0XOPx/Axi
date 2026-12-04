# Debugging Axi Programs

## Check syntax and imports

Run:

```powershell
axi check
axi check src/main.axi
```

The command parses source and expands imports without executing the program.

## Run with the interpreter

Run:

```powershell
axi run
axi run examples/hello.axi
```

Runtime errors are printed with an `axi:` prefix and cause a non-zero exit status.

## Common errors

### Unknown variable

Check spelling and ensure the binding is declared in a scope visible to the expression.

### Unknown function

Check the function name and import the library that defines it.

### Invalid operands

Check that arithmetic operators receive numbers and that string concatenation uses a string on the left side.

### Division by zero

Check the divisor before performing division.

### Imported file was not found

Verify the relative path, extension, and package installation. Relative imports are resolved from the importing file.

### Circular import

Remove the import cycle so that modules do not import each other recursively.

## Native build failures

Native builds require Windows and Microsoft C++ Build Tools. Ensure `cl.exe` is available in the current environment. Use `axi transpile` to inspect generated C++ without invoking the compiler.
