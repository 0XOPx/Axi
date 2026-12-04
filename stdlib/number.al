fn is_number(value) {
    return type(value) == "number"
}

fn is_integer(value) {
    if type(value) != "number" {
        return false
    }
    return value % 1 == 0
}

fn is_positive(value) {
    return value > 0
}

fn is_negative(value) {
    return value < 0
}

fn is_zero(value) {
    return value == 0
}

fn to_number(value) {
    return number(value)
}

fn to_string(value) {
    return str(value)
}

fn percentage(part, total) {
    if total == 0 {
        return 0
    }
    return part / total * 100
}
