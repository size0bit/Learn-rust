//! Phase 4 阅读指引。
//!
//! 第一遍：
//! 优先看 `CliConfig`、`parse_args` 以及 `run_cli` 里的 `match` 分发。
//! 目标是先建立“最小命令行程序长什么样”的感觉。
//!
//! 第二遍：
//! 再看错误类型和测试，理解“输入校验”为什么也属于程序公开行为的一部分。

// 命令行程序是 Rust 初学者非常适合练手的一类小项目。
// 这一章故意不直接读取真实进程参数，而是把“参数解析”和“命令执行”
// 拆成可测试的函数。这样以后接到 `std::env::args()` 时，
// 只需要补最外层的胶水代码。

#[derive(Debug, PartialEq, Eq)]
pub struct CliConfig {
    pub command: String,
    pub input: String,
    pub ignore_case: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliAppError {
    Usage(&'static str),
    UnknownCommand(String),
}

pub fn parse_args(args: &[&str]) -> Result<CliConfig, CliAppError> {
    // 这里要求至少 3 个参数，因为约定格式是：
    // <program> <command> <input>
    if args.len() < 3 {
        return Err(CliAppError::Usage(
            "usage: <program> <command> <input> [--ignore-case]",
        ));
    }

    let command = args[1].to_string();
    let input = args[2].to_string();
    // 可选 flag 放在后面，统一从切片里判断，避免写很多位置分支。
    let ignore_case = args[3..].contains(&"--ignore-case");

    Ok(CliConfig {
        command,
        input,
        ignore_case,
    })
}

pub fn run_cli(config: &CliConfig, text: &str) -> Result<String, CliAppError> {
    match config.command.as_str() {
        // `echo` 直接返回输入，用来演示最简单的命令分发。
        "echo" => Ok(config.input.clone()),
        // `count-lines` 忽略 `input`，只统计给定文本的行数。
        "count-lines" => Ok(text.lines().count().to_string()),
        "contains" => {
            // 是否忽略大小写，只影响比较前的数据预处理。
            let haystack = if config.ignore_case {
                text.to_lowercase()
            } else {
                text.to_string()
            };

            let needle = if config.ignore_case {
                config.input.to_lowercase()
            } else {
                config.input.clone()
            };

            Ok(haystack.contains(&needle).to_string())
        }
        other => Err(CliAppError::UnknownCommand(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_can_extract_basic_arguments() {
        let config = parse_args(&["app", "echo", "hello"]).unwrap();
        assert_eq!(
            config,
            CliConfig {
                command: "echo".to_string(),
                input: "hello".to_string(),
                ignore_case: false
            }
        );
    }

    #[test]
    fn parser_can_detect_optional_flags() {
        let config = parse_args(&["app", "contains", "rust", "--ignore-case"]).unwrap();
        assert!(config.ignore_case);
    }

    #[test]
    fn parser_reports_usage_errors() {
        assert_eq!(
            parse_args(&["app"]).unwrap_err(),
            CliAppError::Usage("usage: <program> <command> <input> [--ignore-case]")
        );
    }

    #[test]
    fn runner_can_dispatch_commands() {
        let config = CliConfig {
            command: "count-lines".to_string(),
            input: "ignored".to_string(),
            ignore_case: false,
        };
        assert_eq!(run_cli(&config, "a\nb\nc"), Ok("3".to_string()));
    }

    #[test]
    fn runner_can_apply_case_insensitive_search() {
        let config = CliConfig {
            command: "contains".to_string(),
            input: "rust".to_string(),
            ignore_case: true,
        };
        assert_eq!(run_cli(&config, "Learning Rust"), Ok("true".to_string()));
    }

    #[test]
    fn runner_reports_unknown_commands() {
        let config = CliConfig {
            command: "unknown".to_string(),
            input: "x".to_string(),
            ignore_case: false,
        };
        assert_eq!(
            run_cli(&config, ""),
            Err(CliAppError::UnknownCommand("unknown".to_string()))
        );
    }
}
