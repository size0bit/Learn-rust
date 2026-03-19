//! Phase 4 阅读指引。
//!
//! 第一遍：
//! 优先看 `parse_log_line`、`validate_username`、`parse_config`。
//! 这一遍的重点是理解 `Option` 和 `Result` 怎样把松散文本收束成结构化数据。
//!
//! 第二遍：
//! 再回头看 `word_frequency_report` 和 `top_error_messages`，
//! 理解迭代器怎样把“小型数据处理任务”串成稳定流程。

use std::collections::HashMap;

// 这一章开始不再只是单独练某一个语法点，
// 而是把几个常见的小任务拼起来，让你开始感受“一个小功能”通常由哪些部分组成：
// 1. 解析文本输入。
// 2. 聚合统计结果。
// 3. 校验配置和用户名。
// 4. 组合前面学过的 Option / Result / Iterator / String 处理方式。

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub debug: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProjectExerciseError {
    UsernameTooShort,
    UsernameInvalidCharacter,
    InvalidConfigLine(String),
    InvalidPort(String),
    InvalidDebugFlag(String),
    UnknownConfigKey(String),
    MissingField(&'static str),
}

pub fn parse_log_line(line: &str) -> Option<(&str, &str)> {
    // 假设日志格式固定为 `LEVEL: message`。
    // `split_once()` 找不到冒号时返回 `None`，正好表达“这行日志格式不合法”。
    let (level, message) = line.split_once(':')?;
    Some((level.trim(), message.trim()))
}

pub fn word_frequency_report(text: &str) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    // 统一转成小写，让 `Rust` 和 `rust` 被视为同一个词。
    for word in text.split_whitespace().map(|word| word.to_lowercase()) {
        *counts.entry(word).or_insert(0) += 1;
    }

    let mut items: Vec<(String, usize)> = counts.into_iter().collect();
    // 排序是为了让输出顺序稳定，便于测试和人工比对。
    items.sort_by(|a, b| a.0.cmp(&b.0));
    items
}

pub fn validate_username(name: &str) -> Result<(), ProjectExerciseError> {
    // 长度校验通常是最先做的“快速失败”。
    if name.len() < 3 {
        return Err(ProjectExerciseError::UsernameTooShort);
    }

    // 这里只允许 ASCII 字母、数字和下划线，
    // 用来演示“把业务规则明确编码进程序”的思路。
    if !name
        .chars()
        .all(|ch| ch.is_ascii_alphanumeric() || ch == '_')
    {
        return Err(ProjectExerciseError::UsernameInvalidCharacter);
    }

    Ok(())
}

pub fn parse_config(lines: &[&str]) -> Result<Config, ProjectExerciseError> {
    let mut host = None;
    let mut port = None;
    let mut debug = None;

    for line in lines {
        // 每一行都必须长成 `key=value`，否则输入形状本身就不合法。
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| ProjectExerciseError::InvalidConfigLine((*line).to_string()))?;

        match key.trim() {
            "host" => host = Some(value.trim().to_string()),
            "port" => {
                let trimmed = value.trim();
                let parsed_port = trimmed
                    .parse::<u16>()
                    .map_err(|_| ProjectExerciseError::InvalidPort(trimmed.to_string()))?;
                port = Some(parsed_port);
            }
            "debug" => {
                let trimmed = value.trim();
                let parsed_debug = trimmed
                    .parse::<bool>()
                    .map_err(|_| ProjectExerciseError::InvalidDebugFlag(trimmed.to_string()))?;
                debug = Some(parsed_debug);
            }
            other => return Err(ProjectExerciseError::UnknownConfigKey(other.to_string())),
        }
    }

    // 前面只负责“收集字段”，这里才负责“确认字段齐全并组装结果”。
    Ok(Config {
        host: host.ok_or(ProjectExerciseError::MissingField("host"))?,
        port: port.ok_or(ProjectExerciseError::MissingField("port"))?,
        debug: debug.ok_or(ProjectExerciseError::MissingField("debug"))?,
    })
}

pub fn top_error_messages(lines: &[&str]) -> Vec<String> {
    lines
        .iter()
        .filter_map(|line| parse_log_line(line))
        // 先解析，再按级别筛选，这比先做字符串硬判断更清晰。
        .filter(|(level, _)| *level == "ERROR")
        .map(|(_, message)| message.to_string())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_can_split_a_log_line() {
        assert_eq!(
            parse_log_line("INFO: server started"),
            Some(("INFO", "server started"))
        );
    }

    #[test]
    fn aggregator_can_produce_stable_frequency_report() {
        assert_eq!(
            word_frequency_report("Rust rust safe fast"),
            vec![
                ("fast".to_string(), 1),
                ("rust".to_string(), 2),
                ("safe".to_string(), 1)
            ]
        );
    }

    #[test]
    fn validator_can_reject_bad_usernames() {
        assert_eq!(
            validate_username("ab").unwrap_err(),
            ProjectExerciseError::UsernameTooShort
        );
        assert_eq!(
            validate_username("bad-name").unwrap_err(),
            ProjectExerciseError::UsernameInvalidCharacter
        );
        assert!(validate_username("good_name123").is_ok());
    }

    #[test]
    fn config_parser_can_build_structured_result() {
        let config = parse_config(&["host=127.0.0.1", "port=8080", "debug=true"]).unwrap();
        assert_eq!(
            config,
            Config {
                host: "127.0.0.1".to_string(),
                port: 8080,
                debug: true
            }
        );
    }

    #[test]
    fn config_parser_reports_missing_or_invalid_fields() {
        assert_eq!(
            parse_config(&["host=localhost", "debug=false"]).unwrap_err(),
            ProjectExerciseError::MissingField("port")
        );
        assert_eq!(
            parse_config(&["host=localhost", "port=abc", "debug=false"]).unwrap_err(),
            ProjectExerciseError::InvalidPort("abc".to_string())
        );
    }

    #[test]
    fn iterator_pipeline_can_extract_error_messages() {
        let lines = [
            "INFO: started",
            "ERROR: disk full",
            "WARN: retrying",
            "ERROR: timeout",
        ];
        assert_eq!(
            top_error_messages(&lines),
            vec!["disk full".to_string(), "timeout".to_string()]
        );
    }

    #[test]
    fn self_study_exercise_extend_the_parser() {
        // 自学建议：
        // 给 `Config` 再加一个 `workers: usize` 字段，
        // 然后把解析和测试一起扩展掉。
        let config = parse_config(&["host=example.com", "port=80", "debug=false"]).unwrap();
        assert_eq!(config.port, 80);
    }
}
