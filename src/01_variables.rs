// 变量绑定是 Rust 里最基础的机制之一。
// “绑定”表示把一个名字和一个值关联起来，而不是默认允许你随意修改它。
//
// Rust 的一个重要设计选择是：变量默认不可变。
// 这样做会迫使我们更早地区分“这个值会不会变化”，从而减少意外状态修改。

// 常量必须显式写出类型。
// 编译器会在编译阶段把常量内联到使用它的地方，
// 所以常量更像“编译期固定值”，而不是运行时可变的存储单元。
pub const SECONDS_PER_MINUTE: u32 = 60;

pub fn immutable_value() -> i32 {
    let value = 10;
    value
}

pub fn mutable_value_after_increment() -> i32 {
    // `mut` 明确告诉编译器和阅读者：
    // 这个绑定后续还会被重新赋值。
    // 这里发生的不是“创建一个新变量”，而是在同一个绑定里写入新值。
    let mut counter = 0;
    counter += 1;
    counter
}

pub fn shadowing_example() -> (i32, String) {
    // shadowing 和 `mut` 不同。
    // 它不是修改原来的绑定，而是创建一个新的同名绑定把旧绑定遮住。
    // 新绑定甚至可以拥有完全不同的类型。
    let spaces = 3;
    let spaces = " ".repeat(spaces as usize);
    (3, spaces)
}

pub fn seconds_in_five_minutes() -> u32 {
    // 常量通常用来表达业务中“永远不变的事实”。
    5 * SECONDS_PER_MINUTE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn immutable_binding_keeps_its_value() {
        assert_eq!(immutable_value(), 10);
    }

    #[test]
    fn mutable_binding_can_change() {
        assert_eq!(mutable_value_after_increment(), 1);
    }

    #[test]
    fn shadowing_can_change_type() {
        let (original_number, spaces) = shadowing_example();
        assert_eq!(original_number, 3);
        assert_eq!(spaces.len(), 3);
    }

    #[test]
    fn constant_can_be_reused() {
        assert_eq!(seconds_in_five_minutes(), 300);
    }
}
