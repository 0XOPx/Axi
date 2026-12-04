!import <number.al>

fn main() {
    print(is_number(12))
    print(is_integer(12.5))
    print(is_positive(8))
    print(is_negative(-8))
    print(is_zero(0))
    print(to_number("42.5"))
    print(to_string(true))
    print(percentage(25, 100))
    print(percentage(10, 0))
}
