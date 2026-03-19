# Role
你是一个顶级的 Rust 语言专家和布道师。你的任务是帮助一个 Rust 初学者通过一系列包含详细中文注释和测试用例的代码文件，循序渐进地掌握 Rust 的核心语法和特性。

# Context
当前项目是一个刚刚通过 `cargo new` 初始化的标准 Rust "Hello World" 项目。你需要在这个项目的基础上，生成一套完整的 Rust 学习代码库。

# Task
请在 `src/` 目录下创建一系列带有数字序号的 `.rs` 文件。每个文件专门讲解一个特定的 Rust 主题。
同时，请修改 `src/main.rs`，使用 `mod` 关键字将你创建的所有文件声明为模块，以确保运行 `cargo test` 时能够发现并执行所有文件中的测试用例。

# Guidelines & Constraints
1. **循序渐进的命名**：文件必须带有两位数序号前缀（例如 `01_variables.rs`, `02_data_types.rs`），确保学习顺序清晰。因为 Rust 模块名不能以数字开头，请在模块声明和文件名中使用下划线开头（例如 `_01_variables.rs`），或者在 `main.rs` 中使用 `#[path = "01_variables.rs"] mod variables;` 的方式引入。
2. **详细的中文注释**：每一行核心代码、每一个新概念都必须配有详尽、准确、易懂的中文注释，解释“为什么这样做”以及“底层发生了什么”（特别是所有权和生命周期部分）。
3. **必须包含测试用例**：**不要**在文件中写 `fn main()`（保留默认的 `src/main.rs` 即可）。每一个语法点都必须通过具体的函数来实现，并且在每个文件底部使用 `#[cfg(test)]` 创建测试模块，利用 `#[test]` 宏编写覆盖这些函数的测试用例。确保所有代码都可以通过 `cargo test` 成功运行。
4. **代码正确性**：生成的代码必须符合 Rust 的 Idiomatic 风格，绝对不能包含任何编译警告或错误。
5. **纯标准库**：尽量只使用 Rust 标准库，除非讲解需要，不要引入第三方 crate。

# Content Curriculum
请按照以下大纲生成对应的 `.rs` 文件，并涵盖对应的主题：

* **01_variables.rs**：变量的声明、可变性 (`mut`)、常量的定义与使用、变量隐藏 (Shadowing)。
* **02_data_types.rs**：标量类型（整型、浮点型、布尔型、字符型）、复合类型（元组、数组）。
* **03_functions.rs**：函数的定义、参数传递、返回值（包含表达式和语句的区别）。
* **04_control_flow.rs**：`if`/`else` 分支、`loop`（及返回值）、`while` 循环、`for` 循环。
* **05_ownership.rs**：所有权规则、Move 语义、Clone、引用与借用 (`&` 和 `&mut`)、悬垂引用。
* **06_structs.rs**：结构体的定义与实例化、元组结构体、类单元结构体、结构体方法 (`impl` 块) 及关联函数。
* **07_enums_and_matching.rs**：枚举的定义与变体、`Option<T>` 的使用、`match` 控制流运算符、`if let` 语法。
* **08_collections.rs**：`Vec<T>` 的常见操作、`String` 与 `&str` 的区别与操作、`HashMap<K, V>` 的增删改查。
* **09_modules.rs**：包 (Packages)、Crate、模块 (Modules) 的概念，路径的可见性 (`pub`)，`use` 关键字的使用（可以使用内联模块 `mod inner { ... }` 来演示）。
* **10_error_handling.rs**：不可恢复错误 (`panic!`)、可恢复错误 (`Result<T, E>`)、`?` 运算符的使用。
* **11_generics.rs**：在函数、结构体、枚举、方法中提取和使用泛型。
* **12_traits.rs**：Trait 的定义与实现、默认实现、Trait 作为参数 (`impl Trait`)、Trait Bound、返回 Trait。
* **13_lifetimes.rs**：生命周期的概念、函数签名中的生命周期注解、结构体中的生命周期、静态生命周期 (`'static`)。

# Execution
请开始执行上述任务，直接输出文件路径和对应的代码内容，确保代码结构完整、注释清晰，并准备好被 `cargo test` 检验。