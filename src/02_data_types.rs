// Rust 的数据类型可以先粗分为两类：
// 1. 标量类型：一个值就是一个完整的数据单元，例如整数、浮点数、布尔值、字符。
// 2. 复合类型：把多个值组合在一起，例如元组和数组。
//
// 初学时最重要的不是背出所有类型名，而是理解：
// “编译器为什么要精确知道每个值的类型？”
// 因为类型会决定内存布局、可执行的操作，以及是否允许隐式转换。

// `i32` 是 Rust 中很常见的整数类型。
// 它表示“有符号 32 位整数”，既能表示正数，也能表示负数。
pub fn integer_arithmetic(a: i32, b: i32) -> i32 {
    a + b
}

// 浮点数默认常见的是 `f64`。
// 它比 `f32` 精度更高，因此很多示例会优先使用它。
pub fn floating_point_average(a: f64, b: f64) -> f64 {
    (a + b) / 2.0
}

// 布尔值只有 `true` 和 `false` 两个取值。
// 这种类型通常用来表达某个条件是否成立。
pub fn is_adult(age: u8) -> bool {
    age >= 18
}

// `char` 表示单个 Unicode 标量值，而不是单个字节。
// 这意味着它可以表示中文、日文、Emoji 等字符。
pub fn first_letter_of_rust_in_chinese() -> char {
    '锈'
}

// 元组可以把多个不同类型的值打包在一起。
// 它常用于“函数一次返回多个结果”的场景。
pub fn tuple_example() -> (i32, f64, bool) {
    (42, 3.5, true)
}

// 数组的长度是类型的一部分，所以 `[i32; 4]` 和 `[i32; 3]` 不是同一种类型。
// 这让编译器在编译阶段就知道数组有多长、如何在内存中布局。
pub fn array_sum(values: [i32; 4]) -> i32 {
    values.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_math_works() {
        assert_eq!(integer_arithmetic(20, 22), 42);
    }

    #[test]
    fn floating_point_math_works() {
        assert!((floating_point_average(1.0, 2.0) - 1.5).abs() < f64::EPSILON);
    }

    #[test]
    fn bool_represents_a_condition() {
        assert!(is_adult(20));
        assert!(!is_adult(12));
    }

    #[test]
    fn char_can_hold_unicode() {
        assert_eq!(first_letter_of_rust_in_chinese(), '锈');
    }

    #[test]
    fn tuple_can_hold_multiple_types() {
        let (number, decimal, flag) = tuple_example();
        assert_eq!(number, 42);
        assert!((decimal - 3.5).abs() < f64::EPSILON);
        assert!(flag);
    }

    #[test]
    fn array_has_fixed_length() {
        assert_eq!(array_sum([1, 2, 3, 4]), 10);
    }
}
