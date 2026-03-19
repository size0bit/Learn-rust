//! 这是一个只使用标准库实现的 `minigrep` 核心模块。
//!
//! 这个模块把搜索逻辑从命令行入口里拆出来，目的是让核心行为更容易测试，
//! 也更容易单独理解。
//!
//! 第一遍：
//! 优先看 `SearchConfig`、`run_search` 和 `search_file`。
//! 先抓住“配置如何进入搜索流程、结果如何产出”这条主线。
//! 扩展名过滤和目录忽略先当作工程细节处理。
//!
//! 第二遍：
//! 再回头看递归遍历、UTF-8 跳过策略，以及面向 CLI 的参数解析，
//! 这时会更容易理解这些细节为什么要这样设计。
//!
//! ```rust
//! use learn_rust::minigrep_project::{run_search, SearchConfig, SearchMode};
//!
//! let config = SearchConfig {
//!     query: "rust".to_string(),
//!     file_path: "ignored.txt".to_string(),
//!     ignore_case: true,
//!     recursive: false,
//!     mode: SearchMode::WholeWord,
//!     allowed_extensions: Vec::new(),
//!     ignored_directories: Vec::new(),
//! };
//!
//! let matches = run_search(&config, "Rust\nTrust me.\n");
//! assert_eq!(matches, vec!["Rust"]);
//! ```

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

// 这是一个精简版的 `minigrep` 练习。
// 真正的二进制程序通常还会包含：
// 1. 从命令行读取参数。
// 2. 从文件或目录读取内容。
// 3. 根据配置执行查询。
//
// 这里把最核心的“配置 + 搜索逻辑”抽出来，便于单测和理解。

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchMode {
    Substring,
    WholeWord,
}

#[derive(Debug, PartialEq, Eq)]
pub struct SearchConfig {
    pub query: String,
    pub file_path: String,
    pub ignore_case: bool,
    pub recursive: bool,
    pub mode: SearchMode,
    pub allowed_extensions: Vec<String>,
    pub ignored_directories: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchHit {
    pub path: PathBuf,
    pub line_number: usize,
    pub line: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MinigrepError {
    Usage(&'static str),
    DirectoryRequiresRecursive,
    PathNotFound(String),
    SearchFailed(String),
}

impl fmt::Display for MinigrepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MinigrepError::Usage(message) => write!(f, "{message}"),
            MinigrepError::DirectoryRequiresRecursive => {
                write!(f, "directory search requires --recursive")
            }
            MinigrepError::PathNotFound(path) => write!(f, "path not found: {path}"),
            MinigrepError::SearchFailed(message) => write!(f, "failed to search path: {message}"),
        }
    }
}

/// 在文本缓冲区中执行“区分大小写的子串搜索”。
///
/// ```rust
/// use learn_rust::minigrep_project::search;
///
/// let result = search("rust", "rust\nsafe rust\n");
/// assert_eq!(result, vec!["rust", "safe rust"]);
/// ```
pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| line.contains(query))
        .collect()
}

/// 在文本缓冲区中执行“不区分大小写的子串搜索”。
pub fn search_case_insensitive<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    let query = query.to_lowercase();

    contents
        .lines()
        .filter(|line| line.to_lowercase().contains(&query))
        .collect()
}

/// 按“整词匹配”搜索，而不是只要包含子串就算命中。
pub fn search_whole_word<'a>(query: &str, contents: &'a str, ignore_case: bool) -> Vec<&'a str> {
    contents
        .lines()
        .filter(|line| matches_whole_word(line, query, ignore_case))
        .collect()
}

/// 根据 [`SearchConfig`] 分发到不同的搜索模式。
pub fn run_search<'a>(config: &SearchConfig, contents: &'a str) -> Vec<&'a str> {
    match config.mode {
        SearchMode::Substring => {
            if config.ignore_case {
                search_case_insensitive(&config.query, contents)
            } else {
                search(&config.query, contents)
            }
        }
        SearchMode::WholeWord => search_whole_word(&config.query, contents, config.ignore_case),
    }
}

/// 搜索一个文件或目录，并返回带路径和行号的结构化命中结果。
pub fn search_file(config: &SearchConfig) -> Result<Vec<SearchHit>, MinigrepError> {
    let root = Path::new(&config.file_path);
    let paths = collect_search_targets(root, config)?;
    let mut hits = Vec::new();

    for path in paths {
        // 这里把无法作为 UTF-8 文本读取的文件直接跳过，
        // 这样递归搜索目录时不会因为二进制文件而整体失败。
        let contents = match read_searchable_text(&path).map_err(io_error_to_search_error)? {
            Some(contents) => contents,
            None => continue,
        };
        for (index, line) in contents.lines().enumerate() {
            if line_matches(config, line) {
                hits.push(SearchHit {
                    path: path.clone(),
                    line_number: index + 1,
                    line: line.to_string(),
                });
            }
        }
    }

    Ok(hits)
}

fn read_searchable_text(path: &Path) -> io::Result<Option<String>> {
    let bytes = fs::read(path)?;
    Ok(String::from_utf8(bytes).ok())
}

fn collect_search_targets(
    root: &Path,
    config: &SearchConfig,
) -> Result<Vec<PathBuf>, MinigrepError> {
    if root.is_file() {
        if should_search_file(root, config) {
            return Ok(vec![root.to_path_buf()]);
        }
        return Ok(Vec::new());
    }

    if root.is_dir() {
        if !config.recursive {
            return Err(MinigrepError::DirectoryRequiresRecursive);
        }

        let mut files = Vec::new();
        collect_files_recursively(root, config, &mut files).map_err(io_error_to_search_error)?;
        // 排序是为了保证输出顺序稳定，便于测试和人工比对。
        files.sort();
        return Ok(files);
    }

    Err(MinigrepError::PathNotFound(root.display().to_string()))
}

fn collect_files_recursively(
    dir: &Path,
    config: &SearchConfig,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if should_skip_directory(&path, config) {
                continue;
            }
            collect_files_recursively(&path, config, files)?;
        } else if path.is_file() && should_search_file(&path, config) {
            files.push(path);
        }
    }

    Ok(())
}

fn should_skip_directory(path: &Path, config: &SearchConfig) -> bool {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    config
        .ignored_directories
        .iter()
        .any(|ignored| ignored == name)
}

fn should_search_file(path: &Path, config: &SearchConfig) -> bool {
    if config.allowed_extensions.is_empty() {
        return true;
    }

    let extension = path.extension().and_then(|extension| extension.to_str());
    match extension {
        Some(extension) => config
            .allowed_extensions
            .iter()
            .any(|allowed| allowed == extension),
        None => false,
    }
}

fn io_error_to_search_error(error: io::Error) -> MinigrepError {
    MinigrepError::SearchFailed(error.to_string())
}

fn line_matches(config: &SearchConfig, line: &str) -> bool {
    match config.mode {
        SearchMode::Substring => {
            if config.ignore_case {
                line.to_lowercase().contains(&config.query.to_lowercase())
            } else {
                line.contains(&config.query)
            }
        }
        SearchMode::WholeWord => matches_whole_word(line, &config.query, config.ignore_case),
    }
}

fn matches_whole_word(line: &str, query: &str, ignore_case: bool) -> bool {
    let normalized_query = if ignore_case {
        query.to_lowercase()
    } else {
        query.to_string()
    };

    // 这里按“不是字母数字且不是下划线”的位置切分，
    // 是为了模拟一个足够实用的“词边界”定义。
    line.split(|ch: char| !ch.is_alphanumeric() && ch != '_')
        .filter(|part| !part.is_empty())
        .any(|part| {
            if ignore_case {
                part.to_lowercase() == normalized_query
            } else {
                part == normalized_query
            }
        })
}

pub fn parse_search_config(args: &[&str]) -> Result<SearchConfig, MinigrepError> {
    if args.len() < 3 {
        return Err(MinigrepError::Usage(
            "usage: <program> <query> <file-or-dir> [--ignore-case] [--whole-word] [--recursive] [--ext rs,md] [--ignore-dir target,.git]",
        ));
    }

    let ignore_case = args[3..].contains(&"--ignore-case");
    let recursive = args[3..].contains(&"--recursive");
    let mode = if args[3..].contains(&"--whole-word") {
        SearchMode::WholeWord
    } else {
        SearchMode::Substring
    };

    let allowed_extensions = collect_option_csv_values(args, "--ext");
    let ignored_directories = collect_option_csv_values_preserve_dots(args, "--ignore-dir");

    Ok(SearchConfig {
        query: args[1].to_string(),
        file_path: args[2].to_string(),
        ignore_case,
        recursive,
        mode,
        allowed_extensions,
        ignored_directories,
    })
}

fn collect_option_csv_values(args: &[&str], option_name: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = 3;

    while index < args.len() {
        if args[index] == option_name {
            if let Some(raw) = args.get(index + 1) {
                values.extend(
                    raw.split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        // 扩展名前面的点不是必须带的，所以这里统一去掉。
                        .map(|value| value.trim_start_matches('.').to_string()),
                );
            }
            index += 2;
        } else {
            index += 1;
        }
    }

    values
}

fn collect_option_csv_values_preserve_dots(args: &[&str], option_name: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut index = 3;

    while index < args.len() {
        if args[index] == option_name {
            if let Some(raw) = args.get(index + 1) {
                values.extend(
                    raw.split(',')
                        .map(str::trim)
                        .filter(|value| !value.is_empty())
                        .map(|value| value.to_string()),
                );
            }
            index += 2;
        } else {
            index += 1;
        }
    }

    values
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn sample_text() -> &'static str {
        "Rust:\nsafe, fast, productive.\nPick three.\nTrust me."
    }

    fn unique_test_dir(name: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after unix epoch")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("learn_rust_{name}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn search_finds_case_sensitive_matches() {
        assert_eq!(
            search("fast", sample_text()),
            vec!["safe, fast, productive."]
        );
    }

    #[test]
    fn case_insensitive_search_finds_more_matches() {
        assert_eq!(
            search_case_insensitive("rust", sample_text()),
            vec!["Rust:", "Trust me."]
        );
        assert_eq!(
            search_case_insensitive("TRUST", sample_text()),
            vec!["Trust me."]
        );
    }

    #[test]
    fn whole_word_search_avoids_partial_word_matches() {
        assert_eq!(
            search_whole_word("rust", sample_text(), true),
            vec!["Rust:"]
        );
        assert_eq!(
            search_whole_word("Trust", sample_text(), false),
            vec!["Trust me."]
        );
    }

    #[test]
    fn run_search_dispatches_based_on_config() {
        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: "ignored.txt".to_string(),
            ignore_case: true,
            recursive: false,
            mode: SearchMode::WholeWord,
            allowed_extensions: Vec::new(),
            ignored_directories: Vec::new(),
        };
        assert_eq!(run_search(&config, sample_text()), vec!["Rust:"]);
    }

    #[test]
    fn parser_can_build_search_config() {
        let config = parse_search_config(&[
            "app",
            "rust",
            "poem.txt",
            "--ignore-case",
            "--whole-word",
            "--recursive",
            "--ext",
            "rs,md",
            "--ignore-dir",
            "target,.git",
        ])
        .unwrap();
        assert_eq!(
            config,
            SearchConfig {
                query: "rust".to_string(),
                file_path: "poem.txt".to_string(),
                ignore_case: true,
                recursive: true,
                mode: SearchMode::WholeWord,
                allowed_extensions: vec!["rs".to_string(), "md".to_string()],
                ignored_directories: vec!["target".to_string(), ".git".to_string()],
            }
        );
    }

    #[test]
    fn parser_reports_usage_errors() {
        assert_eq!(
            parse_search_config(&["app"]).unwrap_err(),
            MinigrepError::Usage(
                "usage: <program> <query> <file-or-dir> [--ignore-case] [--whole-word] [--recursive] [--ext rs,md] [--ignore-dir target,.git]"
            )
        );
    }

    #[test]
    fn search_file_can_scan_a_single_file() {
        let dir = unique_test_dir("single_search");
        let path = dir.join("sample.txt");
        fs::write(&path, "Rust\nTrust\n").unwrap();

        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: path.display().to_string(),
            ignore_case: true,
            recursive: false,
            mode: SearchMode::WholeWord,
            allowed_extensions: Vec::new(),
            ignored_directories: Vec::new(),
        };

        let hits = search_file(&config).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].line_number, 1);
        assert_eq!(hits[0].line, "Rust");

        fs::remove_file(path).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn search_file_can_scan_directories_recursively() {
        let dir = unique_test_dir("recursive_search");
        let nested = dir.join("nested");
        fs::create_dir_all(&nested).unwrap();
        let file_a = dir.join("a.txt");
        let file_b = nested.join("b.txt");
        fs::write(&file_a, "alpha\nbeta\n").unwrap();
        fs::write(&file_b, "rust\nomega\n").unwrap();

        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: dir.display().to_string(),
            ignore_case: false,
            recursive: true,
            mode: SearchMode::Substring,
            allowed_extensions: Vec::new(),
            ignored_directories: Vec::new(),
        };

        let hits = search_file(&config).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, file_b);
        assert_eq!(hits[0].line, "rust");

        fs::remove_file(file_a).unwrap();
        fs::remove_file(dir.join("nested").join("b.txt")).unwrap();
        fs::remove_dir(nested).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn recursive_search_skips_non_utf8_files() {
        let dir = unique_test_dir("skip_binary");
        let text_file = dir.join("a.txt");
        let binary_file = dir.join("b.bin");
        fs::write(&text_file, "rust\n").unwrap();
        fs::write(&binary_file, [0xFF, 0xFE, 0xFD]).unwrap();

        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: dir.display().to_string(),
            ignore_case: false,
            recursive: true,
            mode: SearchMode::Substring,
            allowed_extensions: Vec::new(),
            ignored_directories: Vec::new(),
        };

        let hits = search_file(&config).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, text_file);

        fs::remove_file(binary_file).unwrap();
        fs::remove_file(dir.join("a.txt")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn extension_filter_limits_search_targets() {
        let dir = unique_test_dir("ext_filter");
        let rust_file = dir.join("lib.rs");
        let text_file = dir.join("notes.txt");
        fs::write(&rust_file, "rust\n").unwrap();
        fs::write(&text_file, "rust\n").unwrap();

        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: dir.display().to_string(),
            ignore_case: false,
            recursive: true,
            mode: SearchMode::Substring,
            allowed_extensions: vec!["rs".to_string()],
            ignored_directories: Vec::new(),
        };

        let hits = search_file(&config).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, rust_file);

        fs::remove_file(text_file).unwrap();
        fs::remove_file(dir.join("lib.rs")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn ignored_directories_are_skipped_during_recursive_search() {
        let dir = unique_test_dir("ignore_dir");
        let target_dir = dir.join("target");
        let src_dir = dir.join("src");
        fs::create_dir_all(&target_dir).unwrap();
        fs::create_dir_all(&src_dir).unwrap();
        let ignored_file = target_dir.join("ignored.rs");
        let kept_file = src_dir.join("kept.rs");
        fs::write(&ignored_file, "rust\n").unwrap();
        fs::write(&kept_file, "rust\n").unwrap();

        let config = SearchConfig {
            query: "rust".to_string(),
            file_path: dir.display().to_string(),
            ignore_case: false,
            recursive: true,
            mode: SearchMode::Substring,
            allowed_extensions: vec!["rs".to_string()],
            ignored_directories: vec!["target".to_string()],
        };

        let hits = search_file(&config).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].path, kept_file);

        fs::remove_file(ignored_file).unwrap();
        fs::remove_file(dir.join("src").join("kept.rs")).unwrap();
        fs::remove_dir(src_dir).unwrap();
        fs::remove_dir(target_dir).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
