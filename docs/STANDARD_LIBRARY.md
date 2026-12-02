# Standard Library

The distribution includes starter Axi Library files in the `stdlib` directory.

## Math

Import with `!import <math.al>`.

- `square(value)`
- `cube(value)`
- `absolute(value)`
- `square_root(value)`
- `minimum(left, right)`
- `maximum(left, right)`

## String

Import with `!import <string.al>`.

- `string_length(value)`

## Built-in functions

- `print(value)`: writes a value and newline.
- `input()`: reads one line from standard input.
- `len(value)`: returns string character count or array element count.
- `abs(number)`: absolute value.
- `sqrt(number)`: square root of a non-negative number.
- `floor(number)`, `ceil(number)`, `round(number)`: numeric rounding.
- `min(left, right)`, `max(left, right)`: return the smaller or larger number.
- `str(value)`: convert a value to a string.
- `number(value)`: convert a numeric string to a number.
- `type(value)`: return `number`, `string`, `boolean`, `array`, or `null`.

The C++ transpiler supports these built-ins.
