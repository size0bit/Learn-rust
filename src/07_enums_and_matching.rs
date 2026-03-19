// 枚举允许一个类型拥有多个可能的变体。
// 这比“状态码 + 额外字段”的松散组合更安全，因为编译器知道所有合法分支。

#[derive(Debug, PartialEq, Eq)]
pub enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

pub fn describe_message(message: Message) -> String {
    // `match` 要求把所有可能分支处理完整，
    // 这能逼着我们在编译期把状态考虑清楚。
    match message {
        Message::Quit => "Quit".to_string(),
        Message::Move { x, y } => format!("Move to ({x}, {y})"),
        Message::Write(text) => format!("Write: {text}"),
    }
}

pub fn add_one_to_option(value: Option<i32>) -> Option<i32> {
    // `Option<T>` 强迫我们显式处理“有值”和“无值”两种情况，
    // 从类型系统层面避免空指针式错误。
    match value {
        Some(number) => Some(number + 1),
        None => None,
    }
}

pub fn coin_value(name: &str) -> Option<u8> {
    match name {
        "penny" => Some(1),
        "nickel" => Some(5),
        "dime" => Some(10),
        "quarter" => Some(25),
        _ => None,
    }
}

pub fn is_some_and_even(value: Option<i32>) -> bool {
    // `if let` 适合“我只关心某一个匹配分支，其它都忽略”的场景。
    if let Some(number) = value {
        number % 2 == 0
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_variants_can_hold_different_shapes_of_data() {
        assert_eq!(describe_message(Message::Quit), "Quit");
        assert_eq!(
            describe_message(Message::Move { x: 3, y: 4 }),
            "Move to (3, 4)"
        );
        assert_eq!(
            describe_message(Message::Write("hello".to_string())),
            "Write: hello"
        );
    }

    #[test]
    fn option_requires_explicit_handling() {
        assert_eq!(add_one_to_option(Some(41)), Some(42));
        assert_eq!(add_one_to_option(None), None);
    }

    #[test]
    fn match_can_cover_multiple_branches() {
        assert_eq!(coin_value("quarter"), Some(25));
        assert_eq!(coin_value("unknown"), None);
    }

    #[test]
    fn if_let_is_convenient_for_single_pattern() {
        assert!(is_some_and_even(Some(8)));
        assert!(!is_some_and_even(Some(7)));
        assert!(!is_some_and_even(None));
    }
}
