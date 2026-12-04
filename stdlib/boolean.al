fn logical_not(value) {
    return !value
}

fn logical_and(left, right) {
    return left && right
}

fn logical_or(left, right) {
    return left || right
}

fn logical_xor(left, right) {
    if left {
        return !right
    }
    return right
}

fn is_true(value) {
    return value == true
}

fn is_false(value) {
    return value == false
}
