// 包（package）是 Cargo 理解项目的单位。
// crate 是 Rust 编译器的一次编译单元。
// 模块（module）则负责在 crate 内部组织代码，并控制可见性。
//
// 初学模块系统时，最重要的是看清三件事：
// 1. 某个名字定义在哪个模块里。
// 2. 它是不是 `pub`，也就是能不能被外部访问。
// 3. `use` 只是把路径引入当前作用域，不会复制任何东西。

pub mod school {
    // 这个子模块对外公开，因此外部可以通过 `school::student::study` 访问它。
    pub mod student {
        pub fn study(topic: &str) -> String {
            format!("Studying {topic}")
        }
    }

    // 没有 `pub` 的模块默认只在当前父模块内部可见。
    mod teacher {
        pub fn teach(topic: &str) -> String {
            format!("Teaching {topic}")
        }
    }

    pub fn class_activity(topic: &str) -> String {
        // 同一棵模块树内部可以访问私有子模块。
        teacher::teach(topic)
    }
}

// `use` 把一个较长的路径引到当前作用域，目的是减少样板代码。
use self::school::student::study;

pub fn demonstrate_use_keyword(topic: &str) -> String {
    study(topic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_items_can_be_accessed_from_outside_their_module() {
        assert_eq!(school::student::study("Rust"), "Studying Rust");
    }

    #[test]
    fn parent_module_can_still_use_private_children() {
        assert_eq!(school::class_activity("ownership"), "Teaching ownership");
    }

    #[test]
    fn use_brings_a_path_into_scope() {
        assert_eq!(demonstrate_use_keyword("traits"), "Studying traits");
    }
}
