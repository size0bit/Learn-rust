//! Phase 4 阅读指引。
//!
//! 第一遍：
//! 优先看 `Formatter` trait 和 `render_message`。
//! 重点不是记接口长什么样，而是理解业务流程为什么要依赖抽象而不是具体类型。
//!
//! 第二遍：
//! 再看 `render_all`、`PrefixFormatter` 和 fake formatter 的测试，
//! 理解运行时分发和测试替身分别解决什么问题。

// 学到这里，Trait 不应该再只是“定义一个接口”。
// 更重要的是理解它怎样帮助你把程序设计成“可扩展、可替换、可测试”的形状。
// 这一章主要练三件事：
// 1. 用统一接口屏蔽不同实现。
// 2. 让业务流程依赖抽象而不是具体类型。
// 3. 用测试替身（fake）验证流程逻辑。

pub trait Formatter {
    // 这个方法把“如何格式化文本”的决定权交给具体实现。
    fn format(&self, input: &str) -> String;
}

pub struct PlainFormatter;

impl Formatter for PlainFormatter {
    fn format(&self, input: &str) -> String {
        input.to_string()
    }
}

pub struct LoudFormatter;

impl Formatter for LoudFormatter {
    fn format(&self, input: &str) -> String {
        input.to_uppercase()
    }
}

pub fn render_message(formatter: &impl Formatter, user: &str, message: &str) -> String {
    formatter.format(&format!("{user}: {message}"))
}

pub fn render_all(formatter: &dyn Formatter, messages: &[(&str, &str)]) -> Vec<String> {
    messages
        .iter()
        .map(|(user, message)| formatter.format(&format!("{user}: {message}")))
        .collect()
}

pub struct PrefixFormatter {
    pub prefix: String,
}

impl Formatter for PrefixFormatter {
    fn format(&self, input: &str) -> String {
        format!("{}{}", self.prefix, input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeFormatter;

    impl Formatter for FakeFormatter {
        fn format(&self, input: &str) -> String {
            format!("[fake]{input}")
        }
    }

    #[test]
    fn concrete_type_can_implement_trait() {
        let formatter = PlainFormatter;
        assert_eq!(render_message(&formatter, "alice", "hello"), "alice: hello");
    }

    #[test]
    fn alternative_implementation_changes_behavior_without_changing_flow() {
        let formatter = LoudFormatter;
        assert_eq!(render_message(&formatter, "alice", "hello"), "ALICE: HELLO");
    }

    #[test]
    fn trait_object_is_useful_for_runtime_dispatch() {
        let formatter = PrefixFormatter {
            prefix: "[info] ".to_string(),
        };
        assert_eq!(
            render_all(&formatter, &[("alice", "joined"), ("bob", "left")]),
            vec![
                "[info] alice: joined".to_string(),
                "[info] bob: left".to_string()
            ]
        );
    }

    #[test]
    fn fake_implementation_makes_business_flow_easy_to_test() {
        assert_eq!(
            render_message(&FakeFormatter, "test", "message"),
            "[fake]test: message"
        );
    }
}
