fn main() {
    print("First number:")
    let left = number(input())
    print("Operator (+, -, *, /):")
    let operator = input()
    print("Second number:")
    let right = number(input())

    if operator == "+" {
        print(left + right)
    } else {
        if operator == "-" {
            print(left - right)
        } else {
            if operator == "*" {
                print(left * right)
            } else {
                if operator == "/" {
                    if right == 0 {
                        print("Cannot divide by zero")
                    } else {
                        print(left / right)
                    }
                } else {
                    print("Unknown operator")
                }
            }
        }
    }
}
