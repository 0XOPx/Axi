fn main() {
    let value = 1
    while value <= 15 {
        if value % 15 == 0 {
            print("FizzBuzz")
        } else {
            if value % 3 == 0 {
                print("Fizz")
            } else {
                if value % 5 == 0 {
                    print("Buzz")
                } else {
                    print(value)
                }
            }
        }
        let value = value + 1
    }
}
