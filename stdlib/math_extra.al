fn clamp(value, lower, upper) {
    if value < lower {
        return lower
    }
    if value > upper {
        return upper
    }
    return value
}

fn sign(value) {
    if value < 0 {
        return -1
    }
    if value > 0 {
        return 1
    }
    return 0
}

fn is_even(value) {
    return value % 2 == 0
}

fn is_odd(value) {
    return value % 2 != 0
}

fn factorial(value) {
    if value < 0 {
        return 0
    }
    if value <= 1 {
        return 1
    }
    return value * factorial(value - 1)
}

fn fibonacci(value) {
    if value <= 0 {
        return 0
    }
    if value == 1 {
        return 1
    }
    return fibonacci(value - 1) + fibonacci(value - 2)
}

fn average(left, right) {
    return (left + right) / 2
}

fn lerp(start, finish, amount) {
    return start + (finish - start) * amount
}
