fn string_length(value) {
    return len(value)
}

fn string_is_empty(value) {
    return len(value) == 0
}

fn string_equals(left, right) {
    return left == right
}

fn string_not_equals(left, right) {
    return left != right
}

fn string_or(value, fallback) {
    if len(value) == 0 {
        return fallback
    }
    return value
}
