//! 这是一个只用标准库实现的、可持久化的 todo 应用核心。
//!
//! 命令解析和状态管理都留在库层里，这样二进制入口可以尽量薄，只负责收参数和打印结果。
//!
//! 第一遍：
//! 优先看 `TodoApp`、`Command`、`parse_command` 和 `execute_command`，
//! 把“命令如何驱动状态变化”这条主线先看懂。
//! 持久化先当作单独话题处理。
//!
//! 第二遍：
//! 再回来看 `serialize_app`、`deserialize_app`、`load_app_from_path`，
//! 理解命令流转和存储格式为什么要刻意解耦。
//!
//! ```rust
//! use learn_rust::todo_cli_capstone::run_script;
//!
//! let outputs = run_script(&["add learn rust", "complete 1", "list done"]).unwrap();
//! assert_eq!(outputs[0], "added todo #1");
//! assert_eq!(outputs[1], "completed todo #1");
//! assert_eq!(outputs[2], "[x] 1 learn rust");
//! ```

use crate::file_io::{read_text_file, write_text_file};
use std::collections::HashMap;
use std::fmt;
use std::path::Path;

// 这一章把前面学过的大部分能力拼起来，形成一个“可继续扩展的小项目骨架”。
// 它不是完整应用，但结构已经很接近真实工程：
// 1. 解析命令
// 2. 操作状态
// 3. 组织错误
// 4. 生成稳定输出

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TodoItem {
    pub id: u32,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Default)]
pub struct TodoApp {
    // 这里用 `HashMap<u32, TodoItem>` 存储条目，
    // 是为了让“按 id 查找和修改”保持简单直接。
    items: HashMap<u32, TodoItem>,
    next_id: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TodoError {
    EmptyTitle,
    EmptyCommand,
    Usage(&'static str),
    InvalidId(&'static str, String),
    UnknownCommand(String),
    ItemNotFound(u32),
    SaveFailed(String),
    LoadFailed(String),
    InvalidTodoLine(String),
    UnsupportedVersion(String),
    InvalidNextId(String),
    InvalidItemField(String),
    MissingItemField(&'static str),
    InvalidDoneFlag(String),
    InvalidItemId(String),
    UnknownItemField(String),
    InvalidListFilter(String),
}

impl fmt::Display for TodoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TodoError::EmptyTitle => write!(f, "todo title must not be empty"),
            TodoError::EmptyCommand => write!(f, "command must not be empty"),
            TodoError::Usage(message) => write!(f, "{message}"),
            TodoError::InvalidId(command, _) => {
                write!(f, "{command} id must be a positive integer")
            }
            TodoError::UnknownCommand(command) => write!(f, "unknown command: {command}"),
            TodoError::ItemNotFound(id) => write!(f, "todo item not found: {id}"),
            TodoError::SaveFailed(message) => write!(f, "failed to save todo file: {message}"),
            TodoError::LoadFailed(message) => write!(f, "failed to load todo file: {message}"),
            TodoError::InvalidTodoLine(line) => write!(f, "invalid todo line: {line}"),
            TodoError::UnsupportedVersion(version) => {
                write!(f, "unsupported todo file version: {version}")
            }
            TodoError::InvalidNextId(next_id) => write!(f, "invalid next_id: {next_id}"),
            TodoError::InvalidItemField(field) => write!(f, "invalid item field: {field}"),
            TodoError::MissingItemField(field) => write!(f, "missing item {field}"),
            TodoError::InvalidDoneFlag(flag) => write!(f, "invalid done flag: {flag}"),
            TodoError::InvalidItemId(id) => write!(f, "invalid item id: {id}"),
            TodoError::UnknownItemField(field) => write!(f, "unknown item field: {field}"),
            TodoError::InvalidListFilter(filter) => {
                write!(f, "invalid list filter: {filter}")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListFilter {
    All,
    Done,
    Pending,
}

impl TodoApp {
    /// 创建一个空的 todo 应用状态。
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
            next_id: 1,
        }
    }

    /// 添加一个新的待办项，并返回系统分配的 id。
    pub fn add(&mut self, title: &str) -> Result<u32, TodoError> {
        // 标题先做 trim，是为了把“只有空格”的输入也判定为空标题。
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(TodoError::EmptyTitle);
        }

        let id = self.next_id;
        self.next_id += 1;
        self.items.insert(
            id,
            TodoItem {
                id,
                title: trimmed.to_string(),
                done: false,
            },
        );
        Ok(id)
    }

    /// 修改一个已存在待办项的标题。
    pub fn edit(&mut self, id: u32, title: &str) -> Result<(), TodoError> {
        let trimmed = title.trim();
        if trimmed.is_empty() {
            return Err(TodoError::EmptyTitle);
        }

        let item = self.items.get_mut(&id).ok_or(TodoError::ItemNotFound(id))?;
        item.title = trimmed.to_string();
        Ok(())
    }

    /// 把一个待办项标记为已完成。
    pub fn complete(&mut self, id: u32) -> Result<(), TodoError> {
        let item = self.items.get_mut(&id).ok_or(TodoError::ItemNotFound(id))?;
        item.done = true;
        Ok(())
    }

    /// 彻底删除一个待办项。
    pub fn remove(&mut self, id: u32) -> Result<TodoItem, TodoError> {
        self.items.remove(&id).ok_or(TodoError::ItemNotFound(id))
    }

    /// 删除所有已完成项，并返回删除数量。
    pub fn clear_completed(&mut self) -> usize {
        let before = self.items.len();
        self.items.retain(|_, item| !item.done);
        before - self.items.len()
    }

    /// 按稳定的 id 顺序列出所有待办项。
    pub fn list(&self) -> Vec<TodoItem> {
        self.list_filtered(ListFilter::All)
    }

    /// 按完成状态过滤待办项列表。
    pub fn list_filtered(&self, filter: ListFilter) -> Vec<TodoItem> {
        let mut items: Vec<TodoItem> = self
            .items
            .values()
            .filter(|item| match filter {
                ListFilter::All => true,
                ListFilter::Done => item.done,
                ListFilter::Pending => !item.done,
            })
            .cloned()
            .collect();
        // 即使底层用的是 HashMap，这里仍然按 id 排序，
        // 这样每次输出都稳定，测试和用户体验都会更好。
        items.sort_by_key(|item| item.id);
        items
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    Add(String),
    Edit(u32, String),
    Complete(u32),
    Remove(u32),
    ClearCompleted,
    List(ListFilter),
}

/// 把一条命令文本解析成结构化的 todo 命令。
///
/// ```rust
/// use learn_rust::todo_cli_capstone::{parse_command, Command, ListFilter};
///
/// assert_eq!(parse_command("clear-completed").unwrap(), Command::ClearCompleted);
/// assert_eq!(parse_command("list pending").unwrap(), Command::List(ListFilter::Pending));
/// ```
pub fn parse_command(input: &str) -> Result<Command, TodoError> {
    let mut parts = input.split_whitespace();
    let command = parts.next().ok_or(TodoError::EmptyCommand)?;

    match command {
        "add" => {
            // 这里不直接用 split 后的剩余片段拼回标题，
            // 而是从原始输入中截取命令后面的全部文本，
            // 这样能保留多词标题的原始空格结构。
            let title = input["add".len()..].trim();
            if title.is_empty() {
                Err(TodoError::Usage("usage: add <title>"))
            } else {
                Ok(Command::Add(title.to_string()))
            }
        }
        "edit" => {
            let raw_id = parts
                .next()
                .ok_or(TodoError::Usage("usage: edit <id> <title>"))?;
            let id = raw_id
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidId("edit", raw_id.to_string()))?;
            let title_start = input.find(raw_id).unwrap() + raw_id.len();
            let title = input[title_start..].trim();
            if title.is_empty() {
                Err(TodoError::Usage("usage: edit <id> <title>"))
            } else {
                Ok(Command::Edit(id, title.to_string()))
            }
        }
        "complete" => {
            let raw = parts
                .next()
                .ok_or(TodoError::Usage("usage: complete <id>"))?;
            let id = raw
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidId("complete", raw.to_string()))?;
            Ok(Command::Complete(id))
        }
        "remove" => {
            let raw = parts.next().ok_or(TodoError::Usage("usage: remove <id>"))?;
            let id = raw
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidId("remove", raw.to_string()))?;
            Ok(Command::Remove(id))
        }
        "clear-completed" => Ok(Command::ClearCompleted),
        "list" => match parts.next() {
            None => Ok(Command::List(ListFilter::All)),
            Some("done") => Ok(Command::List(ListFilter::Done)),
            Some("pending") => Ok(Command::List(ListFilter::Pending)),
            Some(other) => Err(TodoError::InvalidListFilter(other.to_string())),
        },
        other => Err(TodoError::UnknownCommand(other.to_string())),
    }
}

/// 在现有应用状态上执行一条命令。
pub fn execute_command(app: &mut TodoApp, command: Command) -> Result<String, TodoError> {
    match command {
        Command::Add(title) => {
            let id = app.add(&title)?;
            Ok(format!("added todo #{id}"))
        }
        Command::Edit(id, title) => {
            app.edit(id, &title)?;
            Ok(format!("edited todo #{id}"))
        }
        Command::Complete(id) => {
            app.complete(id)?;
            Ok(format!("completed todo #{id}"))
        }
        Command::Remove(id) => {
            let removed = app.remove(id)?;
            Ok(format!("removed todo #{}: {}", removed.id, removed.title))
        }
        Command::ClearCompleted => {
            let removed_count = app.clear_completed();
            Ok(format!("cleared {removed_count} completed todo(s)"))
        }
        Command::List(filter) => Ok(format_todo_list(&app.list_filtered(filter))),
    }
}

/// 在一个全新的应用状态上执行一组命令。
pub fn run_script(commands: &[&str]) -> Result<Vec<String>, TodoError> {
    let mut app = TodoApp::new();
    run_script_with_app(&mut app, commands)
}

/// 在已有应用状态上继续执行一组命令。
pub fn run_script_with_app(app: &mut TodoApp, commands: &[&str]) -> Result<Vec<String>, TodoError> {
    let mut outputs = Vec::new();

    for command_text in commands {
        let command = parse_command(command_text)?;
        outputs.push(execute_command(app, command)?);
    }

    Ok(outputs)
}

/// 把当前 todo 应用状态保存到磁盘。
pub fn save_app_to_path(app: &TodoApp, path: &Path) -> Result<(), TodoError> {
    let serialized = serialize_app(app);
    write_text_file(path, &serialized).map_err(|error| TodoError::SaveFailed(error.to_string()))
}

/// 从磁盘加载 todo 应用状态；如果文件不存在，则返回一个空应用。
pub fn load_app_from_path(path: &Path) -> Result<TodoApp, TodoError> {
    if !path.exists() {
        return Ok(TodoApp::new());
    }

    let contents =
        read_text_file(path).map_err(|error| TodoError::LoadFailed(error.to_string()))?;
    deserialize_app(&contents)
}

/// 把应用状态序列化成这个教学项目使用的带版本号文本格式。
pub fn serialize_app(app: &TodoApp) -> String {
    let mut lines = Vec::new();
    lines.push("version=1".to_string());
    lines.push(format!("next_id={}", app.next_id));

    for item in app.list() {
        let done_flag = if item.done { "true" } else { "false" };
        // 这里要转义 tab 和反斜杠，
        // 否则标题里一旦出现这些字符，反序列化时就无法稳定还原。
        let escaped_title = item.title.replace('\\', "\\\\").replace('\t', "\\t");
        lines.push(format!(
            "item\tid={}\tdone={}\ttitle={}",
            item.id, done_flag, escaped_title
        ));
    }

    lines.join("\n")
}

/// 从带版本号的文本格式里解析出应用状态。
pub fn deserialize_app(contents: &str) -> Result<TodoApp, TodoError> {
    let mut app = TodoApp::new();

    if contents.trim().is_empty() {
        return Ok(app);
    }

    for line in contents.lines() {
        if line.trim().is_empty() {
            continue;
        }

        // 版本头的存在，是为了以后格式演进时还能区分不同版本。
        if let Some(version) = line.strip_prefix("version=") {
            if version != "1" {
                return Err(TodoError::UnsupportedVersion(version.to_string()));
            }
            continue;
        }

        if let Some(next_id) = line.strip_prefix("next_id=") {
            app.next_id = next_id
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidNextId(next_id.to_string()))?;
            continue;
        }

        // 这里保留了旧格式兼容分支，避免历史文件直接读不出来。
        if let Some(next_id) = line.strip_prefix("next_id\t") {
            app.next_id = next_id
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidNextId(next_id.to_string()))?;
            continue;
        }

        if line.starts_with("item\tid=") {
            let item = parse_structured_item_line(line)?;
            app.items.insert(item.id, item);
            continue;
        }

        if line.starts_with("item\t") {
            let item = parse_legacy_item_line(line)?;
            app.items.insert(item.id, item);
            continue;
        }

        return Err(TodoError::InvalidTodoLine(line.to_string()));
    }

    Ok(app)
}

fn parse_structured_item_line(line: &str) -> Result<TodoItem, TodoError> {
    let mut id = None;
    let mut done = None;
    let mut title = None;

    // 结构化格式每一项都长成 `key=value`，
    // 这里统一拆开后，再按 key 决定各字段落到哪里。
    for field in line.split('\t').skip(1) {
        let (key, value) = field
            .split_once('=')
            .ok_or_else(|| TodoError::InvalidItemField(field.to_string()))?;

        match key {
            "id" => {
                id = Some(
                    value
                        .parse::<u32>()
                        .map_err(|_| TodoError::InvalidItemId(value.to_string()))?,
                );
            }
            "done" => {
                done = Some(match value {
                    "true" => true,
                    "false" => false,
                    _ => return Err(TodoError::InvalidDoneFlag(value.to_string())),
                });
            }
            "title" => {
                // 这里做反转义，把保存时处理过的特殊字符还原回来。
                title = Some(value.replace("\\t", "\t").replace("\\\\", "\\"));
            }
            other => return Err(TodoError::UnknownItemField(other.to_string())),
        }
    }

    Ok(TodoItem {
        id: id.ok_or(TodoError::MissingItemField("id"))?,
        title: title.ok_or(TodoError::MissingItemField("title"))?,
        done: done.ok_or(TodoError::MissingItemField("done flag"))?,
    })
}

fn parse_legacy_item_line(line: &str) -> Result<TodoItem, TodoError> {
    let parts: Vec<&str> = line.split('\t').collect();
    match parts.as_slice() {
        ["item", id, done, title] => {
            let id = id
                .parse::<u32>()
                .map_err(|_| TodoError::InvalidItemId((*id).to_string()))?;
            let done = match *done {
                "0" => false,
                "1" => true,
                _ => return Err(TodoError::InvalidDoneFlag((*done).to_string())),
            };
            let title = title.replace("\\t", "\t").replace("\\\\", "\\");
            Ok(TodoItem { id, title, done })
        }
        _ => Err(TodoError::InvalidTodoLine(line.to_string())),
    }
}

/// 把列表视图格式化成稳定的多行文本输出。
pub fn format_todo_list(items: &[TodoItem]) -> String {
    if items.is_empty() {
        return "no todo items".to_string();
    }

    items
        .iter()
        .map(|item| {
            let status = if item.done { "[x]" } else { "[ ]" };
            format!("{status} {} {}", item.id, item.title)
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_file(name: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("learn_rust_todo_{name}_{nanos}.txt"))
    }

    #[test]
    fn todo_app_can_add_and_list_items() {
        let mut app = TodoApp::new();
        app.add("learn rust").unwrap();
        app.add("write tests").unwrap();

        assert_eq!(
            app.list(),
            vec![
                TodoItem {
                    id: 1,
                    title: "learn rust".to_string(),
                    done: false
                },
                TodoItem {
                    id: 2,
                    title: "write tests".to_string(),
                    done: false
                }
            ]
        );
    }

    #[test]
    fn todo_app_can_edit_complete_and_remove_items() {
        let mut app = TodoApp::new();
        let id = app.add("ship feature").unwrap();
        app.edit(id, "ship stable feature").unwrap();
        app.complete(id).unwrap();
        assert_eq!(app.list()[0].title, "ship stable feature");
        assert!(app.list()[0].done);

        let removed = app.remove(id).unwrap();
        assert_eq!(removed.title, "ship stable feature");
        assert!(app.list().is_empty());
    }

    #[test]
    fn todo_app_can_clear_completed_items() {
        let mut app = TodoApp::new();
        app.add("one").unwrap();
        app.add("two").unwrap();
        app.complete(1).unwrap();
        assert_eq!(app.clear_completed(), 1);
        assert_eq!(
            app.list(),
            vec![TodoItem {
                id: 2,
                title: "two".to_string(),
                done: false
            }]
        );
    }

    #[test]
    fn todo_app_can_filter_list_views() {
        let mut app = TodoApp::new();
        app.add("one").unwrap();
        app.add("two").unwrap();
        app.complete(2).unwrap();
        assert_eq!(app.list_filtered(ListFilter::Pending).len(), 1);
        assert_eq!(app.list_filtered(ListFilter::Done).len(), 1);
    }

    #[test]
    fn parser_can_build_commands() {
        assert_eq!(
            parse_command("add learn rust").unwrap(),
            Command::Add("learn rust".to_string())
        );
        assert_eq!(
            parse_command("edit 3 learn more rust").unwrap(),
            Command::Edit(3, "learn more rust".to_string())
        );
        assert_eq!(parse_command("complete 3").unwrap(), Command::Complete(3));
        assert_eq!(parse_command("remove 2").unwrap(), Command::Remove(2));
        assert_eq!(
            parse_command("clear-completed").unwrap(),
            Command::ClearCompleted
        );
        assert_eq!(
            parse_command("list").unwrap(),
            Command::List(ListFilter::All)
        );
        assert_eq!(
            parse_command("list done").unwrap(),
            Command::List(ListFilter::Done)
        );
        assert_eq!(
            parse_command("list pending").unwrap(),
            Command::List(ListFilter::Pending)
        );
    }

    #[test]
    fn parser_reports_invalid_input() {
        assert_eq!(parse_command("").unwrap_err(), TodoError::EmptyCommand);
        assert_eq!(
            parse_command("add").unwrap_err(),
            TodoError::Usage("usage: add <title>")
        );
        assert_eq!(
            parse_command("edit 1").unwrap_err(),
            TodoError::Usage("usage: edit <id> <title>")
        );
        assert_eq!(
            parse_command("complete x").unwrap_err(),
            TodoError::InvalidId("complete", "x".to_string())
        );
        assert_eq!(
            parse_command("list weird").unwrap_err(),
            TodoError::InvalidListFilter("weird".to_string())
        );
    }

    #[test]
    fn executor_can_drive_the_small_application() {
        let mut app = TodoApp::new();
        assert_eq!(
            execute_command(&mut app, Command::Add("learn rust".to_string())).unwrap(),
            "added todo #1"
        );
        assert_eq!(
            execute_command(&mut app, Command::Edit(1, "learn more rust".to_string())).unwrap(),
            "edited todo #1"
        );
        assert_eq!(
            execute_command(&mut app, Command::Complete(1)).unwrap(),
            "completed todo #1"
        );
        assert_eq!(
            execute_command(&mut app, Command::List(ListFilter::Done)).unwrap(),
            "[x] 1 learn more rust"
        );
    }

    #[test]
    fn formatter_produces_stable_output() {
        let items = vec![
            TodoItem {
                id: 1,
                title: "learn rust".to_string(),
                done: false,
            },
            TodoItem {
                id: 2,
                title: "write capstone".to_string(),
                done: true,
            },
        ];

        assert_eq!(
            format_todo_list(&items),
            "[ ] 1 learn rust\n[x] 2 write capstone"
        );
    }

    #[test]
    fn script_runner_can_execute_multiple_commands_in_order() {
        assert_eq!(
            run_script(&[
                "add learn rust",
                "add write tests",
                "edit 2 write more tests",
                "complete 1",
                "list pending",
                "clear-completed",
                "list"
            ])
            .unwrap(),
            vec![
                "added todo #1".to_string(),
                "added todo #2".to_string(),
                "edited todo #2".to_string(),
                "completed todo #1".to_string(),
                "[ ] 2 write more tests".to_string(),
                "cleared 1 completed todo(s)".to_string(),
                "[ ] 2 write more tests".to_string()
            ]
        );
    }

    #[test]
    fn app_can_be_serialized_and_restored() {
        let mut app = TodoApp::new();
        app.add("learn rust").unwrap();
        app.complete(1).unwrap();

        let serialized = serialize_app(&app);
        assert!(serialized.contains("version=1"));
        assert!(serialized.contains("next_id=2"));
        assert!(serialized.contains("item\tid=1\tdone=true\ttitle=learn rust"));
        let restored = deserialize_app(&serialized).unwrap();
        assert_eq!(restored.list(), app.list());
    }

    #[test]
    fn app_can_be_saved_and_loaded_from_disk() {
        let path = unique_test_file("persist");
        let mut app = TodoApp::new();
        app.add("learn rust").unwrap();
        save_app_to_path(&app, &path).unwrap();

        let loaded = load_app_from_path(&path).unwrap();
        assert_eq!(loaded.list(), app.list());

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn script_runner_can_continue_from_existing_state() {
        let mut app = TodoApp::new();
        app.add("existing").unwrap();
        let outputs = run_script_with_app(&mut app, &["add new", "list"]).unwrap();
        assert_eq!(outputs[1], "[ ] 1 existing\n[ ] 2 new");
    }

    #[test]
    fn parser_keeps_compatibility_with_legacy_file_format() {
        let legacy = "next_id\t3\nitem\t1\t1\tlearn rust\nitem\t2\t0\twrite tests";
        let restored = deserialize_app(legacy).unwrap();
        assert_eq!(restored.list().len(), 2);
        assert!(restored.list()[0].done);
        assert_eq!(restored.list()[1].title, "write tests");
    }
}
