use std::cell::RefCell;
use std::rc::Rc;

// 智能指针可以理解成“带额外行为的指针类型”。
// 它们不只是保存一个地址，还会参与所有权、借用、析构等规则。
//
// 初学时先抓住三个典型场景：
// 1. `Box<T>`：把数据放到堆上，但仍然保持单一所有权。
// 2. `Rc<T>`：允许多个位置共享同一份只读数据。
// 3. `RefCell<T>`：把借用规则检查从编译期推迟到运行期。

pub fn box_example() -> i32 {
    let value = Box::new(42);
    // `Box<T>` 实现了 `Deref`，因此 `*value` 可以拿到盒子内部的值。
    *value
}

pub fn recursive_sum(list: &List) -> i32 {
    match list {
        List::Cons(value, next) => value + recursive_sum(next),
        List::Nil => 0,
    }
}

// 递归类型如果直接把自己嵌进自己，编译器就无法知道它到底有多大。
// `Box<List>` 的大小是固定的，因此它能打断这种“无限展开”的问题。
pub enum List {
    Cons(i32, Box<List>),
    Nil,
}

#[derive(Debug)]
pub struct SharedText {
    pub value: Rc<String>,
}

pub fn rc_example() -> (usize, usize, String) {
    let shared = Rc::new(String::from("shared knowledge"));
    let first = Rc::clone(&shared);
    let second = Rc::clone(&shared);

    // `Rc::strong_count()` 可以看到当前有多少个强引用指向同一份数据。
    let count_while_shared = Rc::strong_count(&shared);
    let message = format!("{first} + {second}");

    // 此时 `shared`、`first`、`second` 都还活着，所以计数仍然是 3。
    (count_while_shared, Rc::strong_count(&shared), message)
}

pub fn refcell_example() -> i32 {
    let value = RefCell::new(10);

    {
        // `borrow_mut()` 会在运行时检查当前是否存在冲突借用。
        // 如果规则被破坏，它会 panic，而不是像普通引用那样在编译期报错。
        let mut borrowed = value.borrow_mut();
        *borrowed += 5;
    }

    *value.borrow()
}

pub fn shared_mutation_example() -> Vec<i32> {
    // `Rc<RefCell<T>>` 是一个常见组合：
    // `Rc` 负责“共享所有权”，`RefCell` 负责“运行时可变借用”。
    let shared_numbers = Rc::new(RefCell::new(vec![1, 2]));
    let a = Rc::clone(&shared_numbers);
    let b = Rc::clone(&shared_numbers);

    a.borrow_mut().push(3);
    b.borrow_mut().push(4);

    shared_numbers.borrow().clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn box_places_data_on_the_heap() {
        assert_eq!(box_example(), 42);
    }

    #[test]
    fn box_can_make_recursive_types_possible() {
        let list = List::Cons(
            1,
            Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
        );
        assert_eq!(recursive_sum(&list), 6);
    }

    #[test]
    fn rc_enables_shared_ownership() {
        let (count_before_drop, count_at_return, message) = rc_example();
        assert_eq!(count_before_drop, 3);
        assert_eq!(count_at_return, 3);
        assert_eq!(message, "shared knowledge + shared knowledge");
    }

    #[test]
    fn refcell_enables_interior_mutability() {
        assert_eq!(refcell_example(), 15);
    }

    #[test]
    fn rc_and_refcell_can_be_combined() {
        assert_eq!(shared_mutation_example(), vec![1, 2, 3, 4]);
    }

    #[test]
    fn self_study_exercise_reason_about_runtime_borrow_checks() {
        // 自学建议：
        // 试着在同一作用域里同时创建两个 `borrow_mut()`，
        // 再观察为什么它会在运行时 panic。
        let value = RefCell::new(String::from("rust"));
        value.borrow_mut().push_str("acean");
        assert_eq!(value.borrow().as_str(), "rustacean");
    }
}
