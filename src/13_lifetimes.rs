// 生命周期不是“对象能活多久的运行时计时器”，
// 而是编译器用来推断“引用彼此之间必须保持多长有效关系”的静态约束。

pub fn longest<'a>(left: &'a str, right: &'a str) -> &'a str {
    // `'a` 表示返回的引用生命周期不会比两个输入中更短的那个更长。
    // 这让编译器知道：返回值一定来自输入之一，而不是某个即将失效的局部变量。
    if left.len() >= right.len() {
        left
    } else {
        right
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Excerpt<'a> {
    // 结构体里只要保存引用，就必须告诉编译器：
    // 这个结构体实例本身不能活得比被引用的数据更久。
    pub part: &'a str,
}

impl<'a> Excerpt<'a> {
    pub fn level(&self) -> i32 {
        1
    }

    pub fn announce_and_return_part(&self, announcement: &str) -> &str {
        // 这个参数只是为了演示：方法可以同时接收多个借用，
        // 但真正返回的仍然是结构体里已有的那段引用。
        let _ = announcement;
        self.part
    }
}

pub fn static_message() -> &'static str {
    // 字符串字面量直接存放在程序的只读数据区。
    // 它从程序开始到结束始终有效，因此拥有 `'static` 生命周期。
    "I live for the entire duration of the program."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn function_signature_can_express_lifetime_relationships() {
        let left = String::from("long string");
        let right = String::from("short");
        assert_eq!(longest(&left, &right), "long string");
    }

    #[test]
    fn struct_can_hold_references_with_lifetimes() {
        let text = String::from("Rust makes safety explicit");
        let first_sentence = text.split(' ').next().unwrap();
        let excerpt = Excerpt {
            part: first_sentence,
        };
        assert_eq!(excerpt.part, "Rust");
        assert_eq!(excerpt.level(), 1);
    }

    #[test]
    fn methods_can_return_borrowed_data() {
        let text = String::from("ownership");
        let excerpt = Excerpt { part: &text };
        assert_eq!(excerpt.announce_and_return_part("note"), "ownership");
    }

    #[test]
    fn static_lifetime_reference_is_always_valid() {
        assert_eq!(
            static_message(),
            "I live for the entire duration of the program."
        );
    }
}
