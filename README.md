# Learn Rust

这是一个按阶段组织的 Rust 自学代码库。

目标不是只罗列语法点，而是把 Rust 学习路径整理成一套可以持续推进的课程：

1. 先掌握基础语法和类型系统。
2. 再建立所有权、借用、生命周期这些核心心智模型。
3. 然后读懂真实 Rust 代码里高频出现的抽象。
4. 最后过渡到小项目、分层设计和更接近工程化的写法。

整个仓库只依赖 Rust 标准库，所有章节都配有测试。推荐用 `cargo test` 驱动学习，而不是只看代码。

## 如何使用

1. 先看 [`src/lib.rs`](F:\IdeaProjects\Learn-rust\src\lib.rs) 和 [`src/main.rs`](F:\IdeaProjects\Learn-rust\src\main.rs)，理解课程入口。
2. 按下面的阶段顺序阅读对应文件。
3. 每学完一章先跑一次测试。
4. 再故意改坏一个测试，然后把它修回来。
5. 最后自己补一个同主题的新函数或新测试。

常用命令：

```powershell
cargo test
cargo test ownership
cargo test minigrep_project
cargo fmt
```

## 两遍阅读法

从 Phase 4 开始，章节会明显更接近“小项目”，而不只是单个语法点。
如果还是按前面那种“从头到尾一次啃完所有细节”的方式读，学习成本会明显升高。

建议从这一阶段开始固定使用“两遍阅读法”。

第一遍：

- 只抓主线，不抠所有实现细节。
- 重点看“输入是什么，输出是什么，中间数据怎么流动”。
- 先理解模块为什么这样分层，而不是先追每一个辅助函数。

第二遍：

- 再回头看错误类型、持久化格式、递归遍历、Trait 抽象边界这些细节。
- 对照测试理解边界条件和失败路径。
- 开始思考“如果我要自己扩展这个模块，应该改哪一层”。

可以把它简单理解成：

- 第一遍学“主流程”。
- 第二遍学“工程细节”。

如果你在 Phase 4 到 Phase 6 读到一半开始发散，通常不是基础不够，而是你把两遍该做的事情混在了一遍里。

## 课程结构

### Phase 1：Rust 基础语法

- `src/01_variables.rs`
- `src/02_data_types.rs`
- `src/03_functions.rs`
- `src/04_control_flow.rs`

目标：

- 能写出基本函数和测试。
- 能区分表达式和语句。
- 能读懂简单控制流。

### Phase 2：Rust 核心心智模型

- `src/05_ownership.rs`
- `src/06_structs.rs`
- `src/07_enums_and_matching.rs`
- `src/08_collections.rs`
- `src/09_modules.rs`
- `src/10_error_handling.rs`
- `src/11_generics.rs`
- `src/12_traits.rs`
- `src/13_lifetimes.rs`

目标：

- 真正理解所有权、借用和生命周期。
- 开始掌握 Rust 类型系统的抽象能力。

### Phase 3：读懂常见 Rust 代码

- `src/14_iterators.rs`
- `src/15_closures.rs`
- `src/16_smart_pointers.rs`
- `src/17_pattern_matching.rs`
- `src/18_slices_and_utf8.rs`
- `src/19_concurrency.rs`

目标：

- 能读懂常见 iterator 链和闭包。
- 理解智能指针、UTF-8 和并发基础。

### Phase 4：小项目能力

- `src/20_project_exercises.rs`
- `src/21_file_io.rs`
- `src/22_cli_app.rs`
- `src/23_traits_in_real_design.rs`
- `src/24_minigrep_project.rs`

目标：

- 开始把零散语法点组合成可运行的小功能。

建议阅读方式：

- 第一遍先看 `20`、`21`、`22`，把“文本解析 / 文件 I/O / CLI 参数”这三块主线串起来。
- 第一遍读 `24_minigrep_project.rs` 时，只看配置、搜索流程和结果输出。
- 第二遍再看扩展名过滤、目录忽略、错误收束这些工程细节。

### Phase 5：更完整的项目骨架

- `src/25_json_like_parser.rs`
- `src/26_state_machine.rs`
- `src/27_async_concepts.rs`
- `src/28_todo_cli_capstone.rs`

目标：

- 能自己搭出小工具或小应用的核心结构。

建议阅读方式：

- 第一遍先看 `25` 和 `26`，它们最适合理解“结构化输入”和“合法状态流转”。
- `27_async_concepts.rs` 第一遍只看 Future / await 的主概念，不必先深究 waker 细节。
- `28_todo_cli_capstone.rs` 第一遍只看命令解析、状态变更和输出；第二遍再看序列化和兼容旧格式。

### Phase 6：接近真实工程

- `src/29_persistence_layer.rs`
- `src/30_error_types.rs`
- `src/31_workspace_and_library_design.rs`
- `src/32_final_capstone_app.rs`

目标：

- 开始建立 repository、service、错误类型、公共 API 等工程意识。

建议阅读方式：

- 第一遍先看抽象边界：Repository 是什么，Service 负责什么，公共 API 和内部实现怎么分开。
- 第二遍再看错误类型为什么要单独设计，以及这些层之间为什么不该互相泄漏细节。
- `32_final_capstone_app.rs` 第一遍只抓依赖方向，第二遍再看稳定输出和实现细节。

## Phase 检查清单

### Phase 1

- 我能解释 `let`、`mut`、常量和 shadowing 的区别。
- 我能写出带参数和返回值的函数。
- 我能区分表达式和语句。
- 我能写出 `if`、`loop`、`while`、`for`。

### Phase 2

- 我能解释所有权的三条规则。
- 我能说清 `move`、`clone`、借用分别在做什么。
- 我能解释 `String` 和 `&str` 的常见区别。
- 我能读懂 `Option<T>` 和 `Result<T, E>` 的基本分支处理。
- 我能解释泛型、Trait 和生命周期分别在解决什么问题。

### Phase 3

- 我能读懂常见 iterator 链。
- 我能解释闭包为什么会捕获环境。
- 我能判断什么时候需要 `Box<T>`、`Rc<T>`、`RefCell<T>`。
- 我知道 UTF-8 下为什么不能随便按字节切字符串。
- 我能说出线程、channel、`Arc<Mutex<T>>` 的大致使用场景。

### Phase 4

- 我能把文本解析成结构化数据。
- 我能写出一个简单 CLI 的参数解析逻辑。
- 我能把 I/O 和纯业务逻辑拆开。
- 我能用 Trait 让流程依赖抽象而不是具体实现。

### Phase 5

- 我能自己写一个小解析器或状态机。
- 我能解释 async/await 背后的 Future 概念。
- 我能写出一个多命令的小型 todo 或搜索工具骨架。

### Phase 6

- 我能为一个小项目划分 repository、service、domain 的职责。
- 我能设计自己的错误类型，而不是只返回 `String`。
- 我能区分公共 API 和内部实现细节。
- 我能把一个小功能组织成更接近真实工程的模块结构。

## 阶段完成标准

下面这些标准的目的不是“制造打卡项”，而是帮你判断自己到底该继续往前，还是应该回头补基础。

默认原则：

- 能通过测试，不等于已经学会。
- 能自己改测试、补函数、解释设计，才算真正过关。
- 如果一个阶段里你只能看懂代码，但不能独立改动，这个阶段就还没完成。

### Phase 1 完成标准

满足下面三条，才算可以进入 Phase 2：

- 你能不看答案，自己写出带参数和返回值的简单函数。
- 你能解释表达式和语句的区别，并说清为什么 Rust 函数最后一行可以直接返回值。
- 你能独立写出 `if`、`loop`、`while`、`for` 的最小示例并补测试。

建议自测：

- 自己新写一个温度转换或奇偶判断的小练习文件。
- 至少补 2 个测试，不依赖现有函数照抄。

### Phase 2 完成标准

满足下面四条，才算可以进入 Phase 3：

- 你能口头解释 `move`、借用、可变借用、`clone` 分别发生了什么。
- 你能看着一个 `String` / `&str` / slice 的例子，判断值有没有被拿走。
- 你能自己写一个带 `struct`、`enum`、`Result` 的小例子。
- 你能看懂泛型、Trait、生命周期示例的大意，不要求第一次就写得很熟。

建议自测：

- 不看原文件，自己重写一个“获取字符串第一个单词切片”的函数。
- 自己设计一个枚举，并用 `match` 把所有分支处理完整。

### Phase 3 完成标准

满足下面四条，才算可以进入 Phase 4：

- 你能读懂常见 iterator 链，不会一见 `map/filter/collect` 就断掉。
- 你能解释闭包为什么会捕获环境，以及 `move` 闭包在做什么。
- 你知道什么时候是 `Box<T>`、`Rc<T>`、`RefCell<T>` 在补所有权系统的缺口。
- 你能说清 UTF-8 下“字节数”和“字符数”为什么不是一回事。

建议自测：

- 自己写一段 iterator 链，把输入文本处理成结构化结果。
- 自己写一个返回闭包的函数。
- 自己写一个安全截断 UTF-8 字符串的函数并补边界测试。

### Phase 4 完成标准

满足下面四条，才算可以进入 Phase 5：

- 你能把输入解析、纯逻辑处理、输出格式化拆开。
- 你能解释为什么文件 I/O 不应该和核心业务逻辑缠在一起。
- 你能看懂一个最小 CLI 的参数解析和命令分发流程。
- 你能看懂 `minigrep` 的主流程，不要求第一遍就吃透所有过滤细节。

建议自测：

- 给 `cli_app` 新增一个命令。
- 给 `file_io` 新增一个纯函数辅助逻辑。
- 给 `minigrep` 新增一个可测试的小过滤规则或输出规则。

### Phase 5 完成标准

满足下面四条，才算可以进入 Phase 6：

- 你能解释一个轻量解析器是怎么把字符串一步步变成结构化数据的。
- 你能解释状态机为什么适合描述“不同阶段只能做特定动作”。
- 你已经能看懂 `todo_cli_capstone` 的命令流转和状态变化。
- 你对 async 的要求是“理解主概念”，而不是现在就把 runtime 细节全部吃透。

建议自测：

- 给状态机增加一个新状态和合法流转。
- 给 `todo_cli_capstone` 增加一个新命令并补测试。
- 尝试解释 `Future`、`poll`、`.await` 三者的关系。

### Phase 6 完成标准

满足下面四条，才算这套课程的主体部分真正完成：

- 你能解释 repository、service、domain、public API 分别在承担什么职责。
- 你能把一个返回 `String` 的错误流程收束成自定义错误类型。
- 你能解释为什么有些模块应该公开，有些实现细节应该留在内部。
- 你能在一个小项目里主动考虑稳定输出、数据格式演进和测试边界。

建议自测：

- 给 repository 层增加一个新方法并保持测试通过。
- 给 final capstone 增加一个新 service 方法。
- 自己画出一个现有模块的依赖方向图。

## 阶段复盘模板

每完成一个 Phase，建议不要直接进入下一个阶段，先做一次简短复盘。

复盘的目的不是写长笔记，而是确认三件事：

- 我到底已经掌握了什么？
- 我卡住的点是概念问题还是实现问题？
- 下一阶段我应该刻意关注什么？

建议每次复盘控制在 5 到 10 分钟，按下面的模板直接写。

### 通用模板

1. 我这阶段已经会了什么？  
至少写 3 条，必须是“我能自己做”的事情。

2. 我这阶段最卡的点是什么？  
只写 1 到 2 个，不要泛泛写“都不太熟”。

3. 我卡住的原因更像哪一种？  
- 概念没理解。  
- 能看懂，但自己写不出来。  
- 能写出来，但边界条件老出错。  
- 测试能过，但解释不清为什么这样设计。

4. 我为了补这个卡点，下一步要做什么？  
必须写成具体动作，比如：
- 重写一个示例。
- 补两个测试。
- 只看某个模块第一遍主线。
- 只练错误处理，不加新功能。

5. 我现在能不能进入下一阶段？  
答案只选一个：
- 可以进入。
- 先补一轮再进入。

### Phase 1 复盘提示

- 我能不能不看答案写出 3 个简单函数？
- 我是不是还会把表达式和语句混淆？
- 我写循环时，是真的理解了，还是只是在照着写？

### Phase 2 复盘提示

- 我看到 `String`、`&str`、`&mut String` 时，能不能快速判断值怎么流动？
- 我是不是还在靠试编译器错误来猜借用规则？
- 我能不能自己写一个 `struct + enum + Result` 的小例子？

### Phase 3 复盘提示

- 我看到 iterator 链时，是能顺着数据流读下去，还是读两步就断？
- 我能不能解释闭包为什么捕获环境？
- 我是不是已经分清 UTF-8 里的“字符”和“字节”？

### Phase 4 复盘提示

- 我能不能把 CLI 参数解析、核心逻辑、输出格式拆开？
- 我是不是还习惯把 I/O 和业务逻辑写在一起？
- 我读 `minigrep` 时，是先抓住了主流程，还是陷进实现细节？

### Phase 5 复盘提示

- 我能不能解释状态机为什么比 if/else 堆逻辑更清晰？
- 我能不能讲清 `todo` 的“命令 -> 状态 -> 输出”主线？
- 我对 async 的理解，是停留在语法，还是已经知道 Future 和 poll 的基本关系？

### Phase 6 复盘提示

- 我能不能说清 repository、service、public API 的边界？
- 我是不是已经开始主动考虑错误类型和模块边界？
- 我扩展一个现有模块时，是否知道应该改哪一层而不是到处改？

## 练习分层

从 Phase 2 开始，建议把练习题按下面三层处理，而不是默认每题都同等重要。

`必做`：

- 用来确认你是否真正掌握这一阶段的主概念。
- 做不出来就不要急着往下推。

`选做`：

- 用来加深理解，但不应该阻塞主线推进。
- 适合在一遍读完本阶段后回头补。

`工程扩展`：

- 用来把知识点推到更接近真实项目的组织方式。
- 这类题通常会牵涉更多模块边界、错误处理或数据格式设计。

如果时间有限，默认顺序是：先做 `必做`，再决定是否做 `选做`，最后再碰 `工程扩展`。

### Phase 1 练习

`必做`

- 写一个温度转换函数，支持摄氏度和华氏度互转。
- 写一个函数判断整数是正数、负数还是零，并补测试。

`选做`

- 用 `loop` 写一个返回第一个大于给定阈值的平方数的函数。

`工程扩展`

- 把上面的数值判断和温度转换做成一个最小命令行接口。

### Phase 2 练习

`必做`

- 给 `User` 或 `Rectangle` 再加字段和方法，并补测试。
- 写一个函数，返回字符串最后一个单词的切片。
- 自己实现一个更丰富的 `enum`，并用 `match` 完整处理所有分支。

`选做`

- 写一个泛型函数，比较切片中两个元素谁更大。

`工程扩展`

- 把一个结构体、一个枚举和一个错误处理流程组合成一个小型领域模型。

### Phase 3 练习

`必做`

- 用 iterator 链实现“过滤奇数、平方、求和”。
- 写一个返回闭包的函数，比如“生成乘法器”。
- 写一个函数，安全截取 UTF-8 字符串的前 N 个字符。

`选做`

- 用 `Rc<RefCell<Vec<_>>>` 模拟多个组件共享同一份状态。

`工程扩展`

- 写一个小型并发数据处理函数，要求线程间通过 channel 或共享状态协作。

### Phase 4 练习

`必做`

- 扩展 `cli_app`，新增一个 `count-words` 命令。
- 给 `file_io` 增加“按行读取并过滤”的函数。
- 给 `project_exercises` 里的配置解析再加一个字段。

`选做`

- 给 `minigrep` 增加一个新的搜索模式，或补一个新的过滤规则。

`工程扩展`

- 把 `cli_app`、`file_io`、`project_exercises` 三章拼成一个小型文本处理工具。

### Phase 5 练习

`必做`

- 扩展轻量解析器，支持布尔值或数字值。
- 给状态机增加更多状态，比如 `Archived`。
- 给 `todo_cli_capstone` 增加一个新命令并补测试。

`选做`

- 在 async 章节再写一个会 `Pending` 多次的自定义 `Future`。

`工程扩展`

- 为 `todo_cli_capstone` 设计一个新持久化字段，并保证旧文件兼容。

### Phase 6 练习

`必做`

- 给 repository 层增加一个 `update` 或 `exists` 方法。
- 把一个仍然返回 `String` 的流程收束成自定义错误类型。
- 给 `final_capstone_app` 增加一个新的 service 方法。

`选做`

- 把一个公共 API 再拆出一层内部辅助模块。

`工程扩展`

- 尝试把 `final_capstone_app` 拆成 `domain`、`repo`、`service` 三层子模块。
- 为一个现有模块设计更稳定的数据格式演进策略。

## 推荐学习节奏

- 第 1 周：Phase 1
- 第 2 周：Phase 2 前半
- 第 3 周：Phase 2 后半
- 第 4 周：Phase 3
- 第 5 周：Phase 4
- 第 6 周：Phase 5
- 第 7 周：Phase 6

如果你已经会别的系统语言，可以压缩 Phase 1，把精力更多放在 Phase 2 到 Phase 4。

## 里程碑

当你完成下面这些点时，说明你已经从“学语法”进入“能做项目”：

- 能独立写一个带参数的 CLI 小工具。
- 能正确处理 `Result<T, E>`，而不是一路 `unwrap`。
- 能把字符串解析成结构化数据。
- 能用 Trait 抽象掉一层实现细节。
- 能写出一个简单的内存 Repository。
- 能看懂一个小型 service 层的代码流。

## 可直接运行的示例

### `minigrep`

```powershell
cargo run --bin minigrep -- rust Cargo.toml
cargo run --bin minigrep -- rust README.md --ignore-case
cargo run --bin minigrep -- rust . --recursive
cargo run --bin minigrep -- rust README.md --ignore-case --whole-word
cargo run --bin minigrep -- rust . --recursive --ext rs,md --ignore-dir target,.git
cargo run --bin minigrep -- --help
```

### `todo`

这个示例会把状态持久化到文件中。默认文件名是当前目录下的 `todo-data.txt`，也支持通过 `--file` 指定自己的数据文件。

当前持久化格式是一个带 `version=1` 头的纯文本键值格式，便于后续继续演进。

```powershell
cargo run --bin todo -- "add learn rust" "add write tests" "complete 1" "list"
cargo run --bin todo -- --file my-todos.txt "add learn rust" "list"
cargo run --bin todo -- --file my-todos.txt "edit 1 learn more rust" "list pending"
cargo run --bin todo -- "clear-completed" "list"
cargo run --bin todo -- --help
```

## 下一步可以怎么扩展

- 给 `todo` 增加标签、截止日期等字段。
- 给 `minigrep` 增加更多过滤规则。
- 把 `32_final_capstone_app.rs` 继续拆成更清晰的目录结构。
- 补更多集成测试和文档测试。
- 在理解完标准库版之后，再引入 `clap`、`tokio`、`serde` 做一次工程化升级。
