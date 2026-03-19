use std::num::ParseIntError;

// Rust 把错误大致分成两类：
// 1. 不可恢复错误：程序无法继续保证正确性，通常使用 `panic!`
// 2. 可恢复错误：调用者有机会决定如何处理，通常使用 `Result<T, E>`

pub fn panic_if_empty(text: &str) {
    if text.is_empty() {
        panic!("text must not be empty");
    }
}

pub fn parse_number(text: &str) -> Result<i32, ParseIntError> {
    text.parse::<i32>()
}

pub fn double_number(text: &str) -> Result<i32, ParseIntError> {
    // `?` 会做两件事：
    // 1. 如果结果是 `Ok(value)`，就解包出 `value` 继续执行
    // 2. 如果结果是 `Err(error)`，就立刻把错误向上传播给调用者
    let number = parse_number(text)?;
    Ok(number * 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_can_return_success() {
        assert_eq!(parse_number("42").unwrap(), 42);
    }

    #[test]
    fn result_can_return_error() {
        assert!(parse_number("not a number").is_err());
    }

    #[test]
    fn question_mark_propagates_errors() {
        assert_eq!(double_number("21").unwrap(), 42);
        assert!(double_number("abc").is_err());
    }

    #[test]
    #[should_panic(expected = "text must not be empty")]
    fn panic_stops_execution_for_unrecoverable_errors() {
        panic_if_empty("");
    }
}
