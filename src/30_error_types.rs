//! Phase 6 阅读指引。
//!
//! 第一遍：
//! 优先看 `AppError` 和 `parse_age`。
//! 理解为什么领域错误会比裸 `String` 更有表达力。
//!
//! 第二遍：
//! 再看 `Display`、`From<ParseIntError>` 和 `parse_two_numbers`，
//! 理解“错误传播”和“错误展示”最好分开设计。

use std::fmt;
use std::num::ParseIntError;

// 工程代码通常不应该到处飘 `String` 错误。
// 随着模块变多，最好为一个领域定义自己的错误类型。
// 这样可以：
// 1. 更准确地区分错误来源。
// 2. 在上层决定如何展示或恢复。
// 3. 让 `?` 更自然地传播错误。

#[derive(Debug, PartialEq, Eq)]
pub enum AppError {
    EmptyInput,
    InvalidNumber(String),
    OutOfRange { min: i32, max: i32, actual: i32 },
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::EmptyInput => write!(f, "input must not be empty"),
            AppError::InvalidNumber(text) => write!(f, "invalid number: {text}"),
            AppError::OutOfRange { min, max, actual } => {
                write!(f, "number {actual} is out of range [{min}, {max}]")
            }
        }
    }
}

impl From<ParseIntError> for AppError {
    fn from(_: ParseIntError) -> Self {
        AppError::InvalidNumber("failed to parse integer".to_string())
    }
}

pub fn parse_age(input: &str) -> Result<i32, AppError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(AppError::EmptyInput);
    }

    let age = trimmed
        .parse::<i32>()
        .map_err(|_| AppError::InvalidNumber(trimmed.to_string()))?;

    if !(0..=150).contains(&age) {
        return Err(AppError::OutOfRange {
            min: 0,
            max: 150,
            actual: age,
        });
    }

    Ok(age)
}

pub fn parse_two_numbers(left: &str, right: &str) -> Result<(i32, i32), AppError> {
    // 这里演示 `?` 如何和自定义错误类型配合。
    let left = parse_age(left)?;
    let right = parse_age(right)?;
    Ok((left, right))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_error_can_represent_empty_input() {
        assert_eq!(parse_age(" ").unwrap_err(), AppError::EmptyInput);
    }

    #[test]
    fn custom_error_can_represent_invalid_number() {
        assert_eq!(
            parse_age("abc").unwrap_err(),
            AppError::InvalidNumber("abc".to_string())
        );
    }

    #[test]
    fn custom_error_can_represent_domain_validation_failure() {
        assert_eq!(
            parse_age("200").unwrap_err(),
            AppError::OutOfRange {
                min: 0,
                max: 150,
                actual: 200
            }
        );
    }

    #[test]
    fn display_makes_error_messages_human_readable() {
        assert_eq!(AppError::EmptyInput.to_string(), "input must not be empty");
    }

    #[test]
    fn question_mark_can_propagate_custom_errors() {
        assert_eq!(parse_two_numbers("18", "20").unwrap(), (18, 20));
        assert_eq!(
            parse_two_numbers("18", "bad").unwrap_err(),
            AppError::InvalidNumber("bad".to_string())
        );
    }
}
