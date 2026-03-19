// 模式匹配是 Rust 表达力和可读性的核心来源之一。
// 当你开始阅读真实项目代码时，会频繁看到：
// `match` 解构枚举、结构体、元组，
// `if let` / `while let` 处理某一种分支，
// 以及带 guard 的更精细匹配。
//
// 真正要学会的不是“语法长什么样”，而是：
// 你能不能一眼看出“这段代码到底在从数据里拆出什么”。

#[derive(Debug, PartialEq, Eq)]
pub enum Event {
    Login { user: String },
    Click { x: i32, y: i32 },
    Logout,
}

pub fn describe_event(event: Event) -> String {
    match event {
        Event::Login { user } => format!("{user} logged in"),
        Event::Click { x, y } => format!("clicked at ({x}, {y})"),
        Event::Logout => "logged out".to_string(),
    }
}

pub fn sum_points(points: &[(i32, i32)]) -> i32 {
    let mut total = 0;

    // 元组解构在坐标、键值对、返回值处理中非常常见。
    for (x, y) in points {
        total += x + y;
    }

    total
}

#[derive(Debug, PartialEq, Eq)]
pub struct UserAction {
    pub name: String,
    pub active: bool,
}

pub fn describe_user_action(action: UserAction) -> String {
    // 结构体模式可以直接把字段拆出来，还可以顺便限定某些字段必须匹配特定值。
    match action {
        UserAction { name, active: true } => format!("{name} is active"),
        UserAction {
            name,
            active: false,
        } => format!("{name} is inactive"),
    }
}

pub fn classify_number(value: i32) -> &'static str {
    match value {
        // match guard 可以把“模式匹配”和“额外条件判断”组合起来。
        number if number < 0 => "negative",
        0 => "zero",
        number if number % 2 == 0 => "positive even",
        _ => "positive odd",
    }
}

pub fn collect_until_stop(values: &[Option<i32>]) -> Vec<i32> {
    let mut result = Vec::new();
    let mut iter = values.iter();

    // `while let` 适合“只要还能匹配到某种形状，就持续处理”的场景。
    while let Some(Some(number)) = iter.next() {
        result.push(*number);
    }

    result
}

pub fn match_with_ignored_parts(event: Event) -> &'static str {
    match event {
        // `..` 表示“剩下的字段我不关心”。
        Event::Click { x: 0, .. } => "clicked on vertical axis",
        Event::Click { y: 0, .. } => "clicked on horizontal axis",
        _ => "other event",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_patterns_can_extract_data() {
        assert_eq!(
            describe_event(Event::Login {
                user: "alice".to_string()
            }),
            "alice logged in"
        );
        assert_eq!(
            describe_event(Event::Click { x: 3, y: 4 }),
            "clicked at (3, 4)"
        );
        assert_eq!(describe_event(Event::Logout), "logged out");
    }

    #[test]
    fn tuple_patterns_are_convenient_for_coordinates() {
        assert_eq!(sum_points(&[(1, 2), (3, 4)]), 10);
    }

    #[test]
    fn struct_patterns_can_match_specific_fields() {
        assert_eq!(
            describe_user_action(UserAction {
                name: "bob".to_string(),
                active: true
            }),
            "bob is active"
        );
    }

    #[test]
    fn match_guards_can_refine_branches() {
        assert_eq!(classify_number(-1), "negative");
        assert_eq!(classify_number(0), "zero");
        assert_eq!(classify_number(8), "positive even");
        assert_eq!(classify_number(7), "positive odd");
    }

    #[test]
    fn while_let_can_process_values_until_pattern_breaks() {
        let values = [Some(1), Some(2), None, Some(3)];
        assert_eq!(collect_until_stop(&values), vec![1, 2]);
    }

    #[test]
    fn ignored_fields_keep_matches_concise() {
        assert_eq!(
            match_with_ignored_parts(Event::Click { x: 0, y: 9 }),
            "clicked on vertical axis"
        );
        assert_eq!(
            match_with_ignored_parts(Event::Click { x: 3, y: 0 }),
            "clicked on horizontal axis"
        );
    }
}
