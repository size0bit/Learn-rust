//! Phase 4 阅读指引。
//!
//! 第一遍：
//! 先看 `write_text_file`、`read_text_file` 和 `summarize_file`。
//! 目标是理解“纯逻辑”和“文件系统交互”应该如何拆开。
//!
//! 第二遍：
//! 再看 `append_line` 和对应测试，体会文件状态如何在多次操作间演化。

use std::fs;
use std::io;
use std::path::Path;

// 真正开始写小项目之后，文件 I/O 往往是最早遇到的能力之一。
// 这一章故意只用标准库，并且把示例设计成“少量真实读写 + 可测试的纯辅助逻辑”。
//
// 学习重点不是记住 API 名字，而是理解：
// 1. `Result` 如何包住 I/O 失败。
// 2. `Path` 为什么比裸字符串更适合表达路径。
// 3. 为什么项目里应该尽量把 I/O 和业务逻辑拆开。

pub fn write_text_file(path: &Path, contents: &str) -> io::Result<()> {
    fs::write(path, contents)
}

pub fn read_text_file(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

pub fn append_line(path: &Path, line: &str) -> io::Result<()> {
    // 先把已有内容读出来，再在内存里拼接成新内容，最后一次性写回。
    // 这种写法不一定是最高性能的，但逻辑非常清晰，适合学习阶段理解状态变化。
    let mut current = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };

    if !current.is_empty() && !current.ends_with('\n') {
        current.push('\n');
    }

    current.push_str(line);
    current.push('\n');
    fs::write(path, current)
}

pub fn summarize_file(path: &Path) -> io::Result<(usize, usize)> {
    let text = read_text_file(path)?;
    let line_count = text.lines().count();
    let char_count = text.chars().count();
    Ok((line_count, char_count))
}

pub fn filter_non_empty_lines(text: &str) -> Vec<&str> {
    // 这个辅助函数完全不接触磁盘，因此更容易单独测试。
    // 这就是“把 I/O 和纯逻辑拆开”的直接收益。
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_file(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("learn_rust_{name}_{nanos}.txt"))
    }

    #[test]
    fn can_write_and_read_a_text_file() {
        let path = unique_test_file("write_read");
        write_text_file(&path, "hello file").unwrap();
        assert_eq!(read_text_file(&path).unwrap(), "hello file");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn append_line_preserves_existing_content() {
        let path = unique_test_file("append");
        write_text_file(&path, "first").unwrap();
        append_line(&path, "second").unwrap();
        assert_eq!(read_text_file(&path).unwrap(), "first\nsecond\n");
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn summarize_file_reports_line_and_char_counts() {
        let path = unique_test_file("summary");
        write_text_file(&path, "a\nbc\n").unwrap();
        assert_eq!(summarize_file(&path).unwrap(), (2, 5));
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn pure_helper_can_be_tested_without_touching_disk() {
        assert_eq!(filter_non_empty_lines("a\n\n b \n"), vec!["a", "b"]);
    }
}
