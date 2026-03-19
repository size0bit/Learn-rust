//! Phase 5 阅读指引。
//!
//! 第一遍：
//! 优先看 `parse_object`，理解花括号、键值对、引号字符串这些“输入形状”是怎样被一步步校验的。
//!
//! 第二遍：
//! 再看 `get_required` 和 `parse_required_u16`，
//! 理解“语法解析”和“语义校验”为什么最好拆成两个步骤。

use std::collections::HashMap;

// 当你开始写稍微复杂一点的工具后，经常会遇到“把文本解析成结构化数据”的任务。
// 这一章不实现完整 JSON，而是实现一个足够小的“键值对对象解析器”，
// 重点练三件事：
// 1. 如何逐步拆分输入。
// 2. 如何把语法错误包装成 `Result`。
// 3. 如何把文本值继续解释成更具体的数据类型。

#[derive(Debug, PartialEq, Eq)]
pub enum JsonLikeError {
    InvalidObjectShape,
    InvalidPair(String),
    ExpectedQuotedString(String),
    MissingKey(String),
    InvalidU16 { key: String, value: String },
}

pub fn parse_object(input: &str) -> Result<HashMap<String, String>, JsonLikeError> {
    let trimmed = input.trim();

    // 先校验最外层形状；如果连花括号都不对，后面的拆分就失去意义了。
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err(JsonLikeError::InvalidObjectShape);
    }

    let body = &trimmed[1..trimmed.len() - 1].trim();
    let mut result = HashMap::new();

    if body.is_empty() {
        return Ok(result);
    }

    for pair in body.split(',') {
        let (raw_key, raw_value) = pair
            .split_once(':')
            .ok_or_else(|| JsonLikeError::InvalidPair(pair.trim().to_string()))?;

        let key = strip_quotes(raw_key.trim())?;
        let value = strip_quotes(raw_value.trim())?;
        result.insert(key.to_string(), value.to_string());
    }

    Ok(result)
}

pub fn get_required<'a>(
    map: &'a HashMap<String, String>,
    key: &str,
) -> Result<&'a str, JsonLikeError> {
    map.get(key)
        .map(String::as_str)
        .ok_or_else(|| JsonLikeError::MissingKey(key.to_string()))
}

pub fn parse_required_u16(map: &HashMap<String, String>, key: &str) -> Result<u16, JsonLikeError> {
    let value = get_required(map, key)?;
    value.parse::<u16>().map_err(|_| JsonLikeError::InvalidU16 {
        key: key.to_string(),
        value: value.to_string(),
    })
}

fn strip_quotes(input: &str) -> Result<&str, JsonLikeError> {
    let trimmed = input.trim();
    // 这里只接受双引号包裹的字符串，让规则保持足够简单和清晰。
    if !trimmed.starts_with('"') || !trimmed.ends_with('"') || trimmed.len() < 2 {
        return Err(JsonLikeError::ExpectedQuotedString(trimmed.to_string()));
    }
    Ok(&trimmed[1..trimmed.len() - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parser_can_read_simple_object() {
        let parsed = parse_object(r#"{ "host": "localhost", "port": "8080" }"#).unwrap();
        assert_eq!(parsed.get("host"), Some(&"localhost".to_string()));
        assert_eq!(parsed.get("port"), Some(&"8080".to_string()));
    }

    #[test]
    fn parser_can_handle_empty_object() {
        assert_eq!(parse_object("{ }").unwrap().len(), 0);
    }

    #[test]
    fn parser_reports_invalid_shapes() {
        assert_eq!(
            parse_object(r#""host": "localhost""#).unwrap_err(),
            JsonLikeError::InvalidObjectShape
        );
        assert_eq!(
            parse_object(r#"{ "host" = "localhost" }"#).unwrap_err(),
            JsonLikeError::InvalidPair(r#""host" = "localhost""#.to_string())
        );
    }

    #[test]
    fn helpers_can_extract_required_values() {
        let parsed = parse_object(r#"{ "port": "8080" }"#).unwrap();
        assert_eq!(get_required(&parsed, "port").unwrap(), "8080");
        assert_eq!(parse_required_u16(&parsed, "port").unwrap(), 8080);
    }

    #[test]
    fn helper_reports_missing_or_invalid_numbers() {
        let parsed = parse_object(r#"{ "port": "abc" }"#).unwrap();
        assert_eq!(
            get_required(&parsed, "host").unwrap_err(),
            JsonLikeError::MissingKey("host".to_string())
        );
        assert_eq!(
            parse_required_u16(&parsed, "port").unwrap_err(),
            JsonLikeError::InvalidU16 {
                key: "port".to_string(),
                value: "abc".to_string()
            }
        );
    }
}
