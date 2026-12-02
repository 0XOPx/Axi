# Interpreter

Run `cargo run -- run examples/hello.axi`. Top-level statements are evaluated first, then `main()` is called when present. Runtime errors are printed with an `axi:` prefix. Source-span diagnostics and static type checking are not yet implemented.
