// 控制流决定“哪段代码会执行”和“会执行多少次”。

pub fn describe_number(number: i32) -> &'static str {
    // `if / else if / else` 会按照条件依次判断，命中哪个分支就执行哪个分支。
    if number > 0 {
        "positive"
    } else if number < 0 {
        "negative"
    } else {
        "zero"
    }
}

pub fn loop_with_return(target: i32) -> i32 {
    let mut current = 0;

    loop {
        current += 1;

        // `break value;` 可以直接把一个值从 `loop` 表达式里带出来。
        // 这也是 Rust 里 `loop` 和很多语言传统死循环的一个重要区别。
        if current == target {
            break current * 2;
        }
    }
}

pub fn countdown_from(start: u32) -> Vec<u32> {
    let mut current = start;
    let mut result = Vec::new();

    // `while` 适合“只要条件为真就不断重复”的场景。
    while current > 0 {
        result.push(current);
        current -= 1;
    }

    result
}

pub fn sum_with_for(values: [i32; 4]) -> i32 {
    let mut total = 0;

    // `for` 会把迭代细节封装掉，通常比手写索引更安全，也更符合 Rust 风格。
    for value in values {
        total += value;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn if_else_selects_branches() {
        assert_eq!(describe_number(7), "positive");
        assert_eq!(describe_number(-2), "negative");
        assert_eq!(describe_number(0), "zero");
    }

    #[test]
    fn loop_can_return_a_value() {
        assert_eq!(loop_with_return(4), 8);
    }

    #[test]
    fn while_repeats_until_condition_is_false() {
        assert_eq!(countdown_from(3), vec![3, 2, 1]);
    }

    #[test]
    fn for_iterates_cleanly() {
        assert_eq!(sum_with_for([1, 2, 3, 4]), 10);
    }
}
