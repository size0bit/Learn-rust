// 闭包（closure）可以理解成“能捕获周围环境变量的匿名函数”。
// 它在 Rust 中经常和迭代器、缓存、回调式接口一起出现。
//
// 初学时最关键的是理解三个问题：
// 1. 闭包能不能使用外部变量？
// 2. 它是借用外部变量，还是把外部变量拿走？
// 3. 为什么有时候必须写 `move`？

pub fn apply_to_5<F>(operation: F) -> i32
where
    F: Fn(i32) -> i32,
{
    operation(5)
}

pub fn count_matching<F>(values: &[i32], predicate: F) -> usize
where
    F: Fn(i32) -> bool,
{
    values
        .iter()
        .copied()
        .filter(|value| predicate(*value))
        .count()
}

pub fn closure_borrow_example() -> String {
    let prefix = String::from("hello");

    // 这个闭包只是读取 `prefix`，因此编译器通常会选择不可变借用捕获它。
    let make_message = || format!("{prefix} rust");

    // 闭包执行后，`prefix` 依然还活在当前作用域中。
    make_message()
}

pub fn closure_mut_borrow_example() -> Vec<i32> {
    let mut values = vec![1, 2];

    {
        // 这个闭包需要修改外部变量，所以会捕获 `values` 的可变借用。
        let mut push_value = |value| values.push(value);
        push_value(3);
        push_value(4);
    }

    values
}

pub fn closure_move_example() -> String {
    let name = String::from("Rust");

    // `move` 会强制闭包取得外部值的所有权。
    // 这种写法在线程、异步任务、需要长期保存闭包的场景里很常见。
    let consume_name = move || format!("{name} ownership");
    consume_name()
}

pub fn make_adder(base: i32) -> impl Fn(i32) -> i32 {
    // 返回闭包时，闭包必须自己拥有之后还会用到的数据。
    // 这里 `base` 是 `Copy` 类型，所以按值捕获最自然。
    move |value| value + base
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closure_can_be_passed_as_argument() {
        assert_eq!(apply_to_5(|value| value * 2), 10);
    }

    #[test]
    fn closure_can_be_used_as_predicate() {
        let values = [1, 2, 3, 4, 5, 6];
        assert_eq!(count_matching(&values, |value| value % 2 == 0), 3);
    }

    #[test]
    fn closure_can_immutably_borrow_environment() {
        assert_eq!(closure_borrow_example(), "hello rust");
    }

    #[test]
    fn closure_can_mutably_borrow_environment() {
        assert_eq!(closure_mut_borrow_example(), vec![1, 2, 3, 4]);
    }

    #[test]
    fn move_closure_can_take_ownership() {
        assert_eq!(closure_move_example(), "Rust ownership");
    }

    #[test]
    fn closure_can_be_returned_from_a_function() {
        let add_ten = make_adder(10);
        assert_eq!(add_ten(5), 15);
    }

    #[test]
    fn self_study_exercise_compare_capture_modes() {
        // 自学建议：
        // 把下面的逻辑改写成需要修改外部变量的版本，
        // 再观察闭包要求的 trait 为什么会从 `Fn` 变成 `FnMut`。
        let collected = [1, 2, 3];
        let total = collected.iter().fold(0, |acc, value| acc + value);
        assert_eq!(total, 6);
    }
}
