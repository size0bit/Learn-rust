// 迭代器是 Rust 日常开发里非常核心的一层抽象。
// 很多标准库 API 都围绕 `Iterator` trait 设计。
//
// 初学时不要急着背所有适配器名字，更重要的是抓住三个问题：
// 1. 迭代器什么时候真正执行？
// 2. `iter`、`iter_mut`、`into_iter` 会如何影响所有权？
// 3. 一连串 `map`、`filter`、`collect` 到底是在怎样处理数据？

pub fn sum_with_iter(values: &[i32]) -> i32 {
    // `iter()` 只会借用切片中的元素，因此原始数据不会被拿走所有权。
    // 它产出的元素类型是 `&i32`，也就是“对整数的不可变引用”。
    // `copied()` 把 `&i32` 转成 `i32`，因为 `i32` 实现了 `Copy`。
    values.iter().copied().sum()
}

pub fn double_even_numbers(values: Vec<i32>) -> Vec<i32> {
    // `into_iter()` 会消耗原始 `Vec<i32>`，把其中的每个元素按值拿出来。
    // 这很适合“我不再需要原集合，只想把它变换成新集合”的场景。
    values
        .into_iter()
        .filter(|number| number % 2 == 0)
        .map(|number| number * 2)
        .collect()
}

pub fn uppercase_all(words: &[&str]) -> Vec<String> {
    // `map()` 只是描述“将来如何变换每个元素”，它本身是惰性的。
    // 真正开始逐个处理元素，是在 `collect()` 这样的消费型操作出现时。
    words.iter().map(|word| word.to_uppercase()).collect()
}

pub fn increment_all(values: &mut [i32]) {
    // `iter_mut()` 产出的是 `&mut i32`，也就是“可变借用”。
    // 因此我们可以通过解引用 `*value` 直接修改原切片里的值。
    for value in values.iter_mut() {
        *value += 1;
    }
}

pub fn first_long_word<'a>(words: &'a [&'a str], min_length: usize) -> Option<&'a str> {
    // `find()` 返回第一个满足条件的元素。
    // 这里迭代器里的元素类型是 `&&str`，因为切片里本来存的就是 `&str`。
    // 所以再用一次 `copied()` 把它降成 `&str`。
    words.iter().find(|word| word.len() >= min_length).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iter_can_read_without_taking_ownership() {
        let values = vec![1, 2, 3, 4];
        assert_eq!(sum_with_iter(&values), 10);
        // 原始向量仍然可用，说明 `iter()` 只是借用。
        assert_eq!(values.len(), 4);
    }

    #[test]
    fn into_iter_can_transform_owned_values() {
        let result = double_even_numbers(vec![1, 2, 3, 4, 5, 6]);
        assert_eq!(result, vec![4, 8, 12]);
    }

    #[test]
    fn iterator_chain_is_collected_at_the_end() {
        let result = uppercase_all(&["rust", "iterator"]);
        assert_eq!(result, vec!["RUST".to_string(), "ITERATOR".to_string()]);
    }

    #[test]
    fn iter_mut_can_modify_original_data() {
        let mut values = [1, 2, 3];
        increment_all(&mut values);
        assert_eq!(values, [2, 3, 4]);
    }

    #[test]
    fn find_can_return_optional_reference() {
        let words = ["go", "rust", "ownership"];
        assert_eq!(first_long_word(&words, 5), Some("ownership"));
        assert_eq!(first_long_word(&words, 20), None);
    }

    #[test]
    fn self_study_exercise_trace_data_flow() {
        // 自学建议：
        // 1. 先手算每一步过滤和映射之后会剩下哪些值。
        // 2. 再交换 `filter` 和 `map` 的顺序，观察结果如何变化。
        let values = vec![2, 3, 4];
        let result: Vec<i32> = values
            .iter()
            .filter(|number| **number > 2)
            .map(|number| number * 10)
            .collect();
        assert_eq!(result, vec![30, 40]);
    }
}
