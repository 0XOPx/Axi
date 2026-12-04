# Axi Style Guide

## File names

Use lowercase names with underscores for source files, such as `math_extra.al` and `main.axi`.

## Functions

Use descriptive snake_case function names:

```axi
fn calculate_total(price, quantity) {
    return price * quantity
}
```

## Bindings

Use `let` for ordinary bindings and `const` when communicating that a value is intended to remain constant.

```axi
const tax_rate = 0.2
let subtotal = 50
```

## Formatting

- Indent blocks with four spaces.
- Put the opening brace on the same line as the declaration or condition.
- Keep one statement per line.
- Use blank lines to separate logical sections.
- Prefer small functions with clear names.

## Comments

Axi supports `#` and `//` line comments.

## Imports

Place import directives at the beginning of a source file and use explicit file extensions.
