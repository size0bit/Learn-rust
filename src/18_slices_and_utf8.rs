// 当你开始处理文本、HTTP 请求、配置文件或命令行参数时，
// `String`、`&str`、切片和 UTF-8 会立刻变成高频知识点。
//
// Rust 在这里“严格但正确”：
// 字符串底层是 UTF-8 字节序列，所以不能按任意字节位置切字符。
// 否则你可能会把一个多字节字符切成半个，得到非法文本。

pub fn split_header(line: &str) -> Option<(&str, &str)> {
    // 这里返回的是对原始字符串的借用切片，而不是新分配的 `String`。
    // 这样效率更高，也能帮助你理解 `&str` 在解析场景中的价值。
    let (key, value) = line.split_once(':')?;
    Some((key.trim(), value.trim()))
}

pub fn first_char(text: &str) -> Option<char> {
    // `chars()` 按 Unicode 标量值迭代，而不是按字节切分。
    text.chars().next()
}

pub fn char_count(text: &str) -> usize {
    text.chars().count()
}

pub fn byte_length(text: &str) -> usize {
    // `len()` 返回的是字节数，不是“人眼看到的字符数”。
    text.len()
}

pub fn safe_prefix(text: &str, char_count: usize) -> String {
    // 这里按字符迭代再收集，避免切到 UTF-8 的非法边界。
    text.chars().take(char_count).collect()
}

pub fn split_csv_line(line: &str) -> Vec<&str> {
    // 解析结果仍然借用原始字符串，不需要为每一列都重新分配内存。
    line.split(',').map(str::trim).collect()
}

pub fn contains_multibyte_char(text: &str) -> bool {
    text.chars().any(|ch| ch.len_utf8() > 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrowed_slices_are_useful_for_parsing() {
        assert_eq!(
            split_header("Content-Type: application/json"),
            Some(("Content-Type", "application/json"))
        );
    }

    #[test]
    fn chars_iterates_over_unicode_scalar_values() {
        assert_eq!(first_char("你好"), Some('你'));
        assert_eq!(first_char(""), None);
    }

    #[test]
    fn bytes_and_chars_are_not_the_same_for_utf8() {
        assert_eq!(char_count("你好"), 2);
        assert_eq!(byte_length("你好"), 6);
    }

    #[test]
    fn safe_prefix_respects_unicode_boundaries() {
        assert_eq!(safe_prefix("Rust语言", 5), "Rust语");
    }

    #[test]
    fn csv_splitter_can_return_borrowed_columns() {
        assert_eq!(
            split_csv_line("alice, 24, engineer"),
            vec!["alice", "24", "engineer"]
        );
    }

    #[test]
    fn multibyte_detection_is_useful_for_text_processing() {
        assert!(contains_multibyte_char("Rust语"));
        assert!(!contains_multibyte_char("Rust"));
    }
}
