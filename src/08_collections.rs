use std::collections::HashMap;

// 集合类型通常会在堆上分配内存，因为它们的大小在运行时才确定。

pub fn vector_operations() -> Vec<i32> {
    let mut numbers = Vec::new();
    numbers.push(1);
    numbers.push(2);
    numbers.push(3);

    // `remove(1)` 会删除索引 1 的元素，并把后面的元素整体前移。
    numbers.remove(1);
    numbers.push(4);
    numbers
}

pub fn string_and_str_example(name: &str) -> String {
    // `&str` 通常是对 UTF-8 字符串切片的借用，
    // `String` 则拥有自己的堆内存，因此可以增长、拼接和移动所有权。
    let mut owned = String::from("Hello, ");
    owned.push_str(name);
    owned
}

pub fn first_word_slice(text: &str) -> &str {
    // 这里返回的是借用，不会复制字符串内容。
    text.split_whitespace().next().unwrap_or("")
}

pub fn hash_map_word_count(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();

    for word in text.split_whitespace() {
        // `entry` API 把“先查有没有，再决定是否插入默认值”合并成一步，
        // 是 HashMap 里很常用的一种更新写法。
        let counter = counts.entry(word.to_string()).or_insert(0);
        *counter += 1;
    }

    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vec_supports_push_remove_and_iteration_order() {
        assert_eq!(vector_operations(), vec![1, 3, 4]);
    }

    #[test]
    fn string_can_be_built_from_str() {
        assert_eq!(string_and_str_example("Rust"), "Hello, Rust");
    }

    #[test]
    fn str_slice_can_borrow_a_part_of_text() {
        assert_eq!(first_word_slice("hello rust world"), "hello");
        assert_eq!(first_word_slice(""), "");
    }

    #[test]
    fn hash_map_can_insert_and_update_counts() {
        let counts = hash_map_word_count("rust makes rust fun");
        assert_eq!(counts.get("rust"), Some(&2));
        assert_eq!(counts.get("makes"), Some(&1));
        assert_eq!(counts.get("fun"), Some(&1));
    }
}
