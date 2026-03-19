//! Phase 6 阅读指引。
//!
//! 第一遍：
//! 优先看 `library_api::greet` 和 `library_api::greet_all`。
//! 理解“对外公开的接口”和“内部辅助实现”应该怎样分开。
//!
//! 第二遍：
//! 再看私有 `internal` 模块，思考如果这个 crate 继续长大，
//! 哪些细节应该继续隐藏。

// 当工程继续长大时，重点就不只是“把功能写出来”，
// 而是“怎样把功能拆成清晰、可复用、可测试的库接口”。
// 这一章不真的创建 Cargo workspace，
// 但用模块边界来模拟“库 API 层”和“内部实现层”的关系。

pub mod library_api {
    use super::internal;

    #[derive(Debug, PartialEq, Eq)]
    pub struct Greeting {
        pub message: String,
    }

    pub fn greet(name: &str) -> Greeting {
        Greeting {
            message: internal::format_greeting(name),
        }
    }

    pub fn greet_all(names: &[&str]) -> Vec<Greeting> {
        names.iter().map(|name| greet(name)).collect()
    }
}

mod internal {
    // 这个内部模块代表“库内部实现细节”，不应该直接暴露给调用方。
    pub fn format_greeting(name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[cfg(test)]
mod tests {
    use super::library_api::*;

    #[test]
    fn public_api_can_return_domain_structs() {
        assert_eq!(
            greet("Rust"),
            Greeting {
                message: "Hello, Rust!".to_string()
            }
        );
    }

    #[test]
    fn public_api_can_batch_process_inputs() {
        assert_eq!(
            greet_all(&["Alice", "Bob"]),
            vec![
                Greeting {
                    message: "Hello, Alice!".to_string()
                },
                Greeting {
                    message: "Hello, Bob!".to_string()
                }
            ]
        );
    }
}
