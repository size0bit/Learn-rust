// 所有权是 Rust 最核心的内存安全机制。
// 它的目标是在“没有垃圾回收器”的前提下，仍然避免二次释放、悬垂指针和数据竞争。
// 规则可以概括成三条：
// 1. Rust 中每个值都有一个所有者
// 2. 同一时刻只能有一个所有者
// 3. 所有者离开作用域时，值会被自动释放

pub fn move_semantics_example() -> String {
    let original = String::from("rust");

    // `String` 管理堆内存，因此赋值时默认不会做深拷贝。
    // 这里发生的是所有权移动：`original` 的所有权转交给 `moved`。
    let moved = original;
    moved
}

pub fn clone_example() -> (String, String) {
    let original = String::from("borrow checker");

    // `clone` 会显式申请新的堆内存并复制内容。
    // 它比 move 更“贵”，但能保留两个互不影响的拥有者。
    let copied = original.clone();
    (original, copied)
}

pub fn calculate_length(text: &str) -> usize {
    // `&str` 是不可变借用。
    // 调用者只是把数据临时借给函数读取，而不是把所有权交出去。
    text.len()
}

pub fn append_world(text: &mut String) {
    // `&mut String` 是可变借用。
    // 在可变借用存在期间，Rust 不允许其他借用同时读写这份数据，
    // 这样能在编译期阻止数据竞争。
    text.push_str(" world");
}

pub fn first_word(text: &str) -> &str {
    // 这里返回的不是一个新的 `String`，而是原字符串上的一个切片。
    // 切片本质上是“对原数据某一段区域的借用”。
    for (index, byte) in text.bytes().enumerate() {
        if byte == b' ' {
            return &text[..index];
        }
    }

    text
}

pub fn dangling_reference_explanation() -> &'static str {
    // 如果函数返回了对局部变量的引用，
    // 那么函数结束后局部变量被释放，这个引用就会指向无效内存。
    // Rust 的借用检查器会在编译期禁止这种情况。
    "Rust prevents dangling references at compile time."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ownership_can_move() {
        assert_eq!(move_semantics_example(), "rust");
    }

    #[test]
    fn clone_creates_two_independent_strings() {
        let (left, right) = clone_example();
        assert_eq!(left, "borrow checker");
        assert_eq!(right, "borrow checker");
    }

    #[test]
    fn immutable_borrow_reads_without_taking_ownership() {
        let text = String::from("hello");
        assert_eq!(calculate_length(&text), 5);
        assert_eq!(text, "hello");
    }

    #[test]
    fn mutable_borrow_can_modify_data() {
        let mut text = String::from("hello");
        append_world(&mut text);
        assert_eq!(text, "hello world");
    }

    #[test]
    fn slices_can_borrow_part_of_a_string() {
        assert_eq!(first_word("hello rust"), "hello");
        assert_eq!(first_word("single"), "single");
    }

    #[test]
    fn rust_rejects_dangling_references() {
        assert_eq!(
            dangling_reference_explanation(),
            "Rust prevents dangling references at compile time."
        );
    }
}
