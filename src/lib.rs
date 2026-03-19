#![allow(dead_code)]

//! 这是一个完全基于标准库组织出来的 Rust 学习型库 crate。
//!
//! 这个 crate 的大多数模块本质上都是“课程章节”，而不是对外承诺稳定的公共 API。
//! 真正保持公开的，主要是后面几个可运行的收尾案例模块，方便二进制示例和 doctest 复用。
//!
//! ```rust
//! use learn_rust::minigrep_project::{parse_search_config, SearchMode};
//!
//! let config = parse_search_config(&["app", "rust", "README.md", "--whole-word"]).unwrap();
//! assert_eq!(config.mode, SearchMode::WholeWord);
//! ```
//!
//! ```rust
//! use learn_rust::todo_cli_capstone::run_script;
//!
//! let outputs = run_script(&["add learn rust", "list"]).unwrap();
//! assert_eq!(outputs[0], "added todo #1");
//! assert_eq!(outputs[1], "[ ] 1 learn rust");
//! ```

// 这个文件的作用，是把整套课程内容组织进同一个 library crate。
// 这样测试、文档示例、可运行二进制都能复用同一套代码，而不用各自维护一份副本。

// 第一阶段：Rust 基础语法
#[path = "04_control_flow.rs"]
mod control_flow;
#[path = "02_data_types.rs"]
mod data_types;
#[path = "03_functions.rs"]
mod functions;
#[path = "01_variables.rs"]
mod variables;

// 第二阶段：Rust 核心心智模型
#[path = "08_collections.rs"]
mod collections;
#[path = "07_enums_and_matching.rs"]
mod enums_and_matching;
#[path = "10_error_handling.rs"]
mod error_handling;
#[path = "11_generics.rs"]
mod generics;
#[path = "13_lifetimes.rs"]
mod lifetimes;
#[path = "09_modules.rs"]
mod modules;
#[path = "05_ownership.rs"]
mod ownership;
#[path = "06_structs.rs"]
mod structs;
#[path = "12_traits.rs"]
mod traits;

// 第三阶段：读懂常见 Rust 代码
#[path = "15_closures.rs"]
mod closures;
#[path = "19_concurrency.rs"]
mod concurrency;
#[path = "14_iterators.rs"]
mod iterators;
#[path = "17_pattern_matching.rs"]
mod pattern_matching;
#[path = "18_slices_and_utf8.rs"]
mod slices_and_utf8;
#[path = "16_smart_pointers.rs"]
mod smart_pointers;

// 第四阶段：小项目能力
#[path = "22_cli_app.rs"]
mod cli_app;
#[path = "21_file_io.rs"]
mod file_io;
#[path = "24_minigrep_project.rs"]
pub mod minigrep_project;
#[path = "20_project_exercises.rs"]
mod project_exercises;
#[path = "23_traits_in_real_design.rs"]
mod traits_in_real_design;

// 第五阶段：更完整的项目骨架
#[path = "27_async_concepts.rs"]
mod async_concepts;
#[path = "25_json_like_parser.rs"]
mod json_like_parser;
#[path = "26_state_machine.rs"]
mod state_machine;
#[path = "28_todo_cli_capstone.rs"]
pub mod todo_cli_capstone;

// 第六阶段：接近真实工程的组织方式
#[path = "30_error_types.rs"]
mod error_types;
#[path = "32_final_capstone_app.rs"]
pub mod final_capstone_app;
#[path = "29_persistence_layer.rs"]
mod persistence_layer;
#[path = "31_workspace_and_library_design.rs"]
mod workspace_and_library_design;
