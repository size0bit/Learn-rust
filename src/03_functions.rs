// 函数会把一段可复用的逻辑封装起来。
// Rust 会在函数签名里要求我们明确参数类型和返回类型，这让接口边界更清晰。

pub fn add(left: i32, right: i32) -> i32 {
    // 这一行没有分号，所以它是一个“表达式”。
    // 表达式会产生一个值，这里这个值会直接作为函数返回值。
    left + right
}

pub fn multiply_then_add(base: i32, factor: i32, increment: i32) -> i32 {
    // 这一行以分号结尾，因此它是“语句”。
    // 语句只负责执行动作，不会把值继续向外返回。
    let product = base * factor;

    // 函数最后一行保留为表达式时，这个表达式的结果就会被返回。
    product + increment
}

pub fn unit_return_example() {
    // 这个函数没有显式返回任何业务值，
    // 所以它实际返回的是 Rust 的单元类型 `()`。
}

pub fn absolute_difference(left: i32, right: i32) -> i32 {
    // `if` 在 Rust 里本身就是表达式，
    // 因此两个分支都可以直接产出一个值，作为整个函数的返回结果。
    if left >= right {
        left - right
    } else {
        right - left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_returns_expression_value() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn function_can_take_multiple_parameters() {
        assert_eq!(multiply_then_add(3, 4, 2), 14);
    }

    #[test]
    fn function_can_return_unit() {
        let unit = unit_return_example();
        assert_eq!(unit, ());
    }

    #[test]
    fn conditional_expression_can_be_returned() {
        assert_eq!(absolute_difference(10, 3), 7);
        assert_eq!(absolute_difference(3, 10), 7);
    }
}
