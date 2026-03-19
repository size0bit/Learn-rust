// Trait 可以理解为“共享行为的抽象接口”。
// 它告诉编译器：只要某个类型实现了这个 Trait，就保证具备这些方法。

pub trait Summary {
    fn summarize(&self) -> String {
        // 默认实现可以减少重复代码。
        "No summary provided.".to_string()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct NewsArticle {
    pub headline: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("Headline: {}", self.headline)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct ShortPost {
    pub text: String,
}

impl Summary for ShortPost {}

pub fn notify(item: &impl Summary) -> String {
    item.summarize()
}

pub fn compare_and_display<T>(left: T, right: T) -> String
where
    T: Summary + PartialEq,
{
    if left == right {
        format!("Same content: {}", left.summarize())
    } else {
        format!(
            "Different content: {} | {}",
            left.summarize(),
            right.summarize()
        )
    }
}

pub fn returns_summarizable() -> impl Summary {
    NewsArticle {
        headline: "Rust traits are powerful".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trait_can_have_custom_implementation() {
        let article = NewsArticle {
            headline: "Learning Rust".to_string(),
        };
        assert_eq!(article.summarize(), "Headline: Learning Rust");
    }

    #[test]
    fn trait_can_use_default_implementation() {
        let post = ShortPost {
            text: "Short update".to_string(),
        };
        assert_eq!(post.summarize(), "No summary provided.");
    }

    #[test]
    fn impl_trait_can_be_used_as_parameter() {
        let article = NewsArticle {
            headline: "Ownership".to_string(),
        };
        assert_eq!(notify(&article), "Headline: Ownership");
    }

    #[test]
    fn trait_bounds_can_restrict_generic_types() {
        let left = NewsArticle {
            headline: "Rust".to_string(),
        };
        let right = NewsArticle {
            headline: "Rust".to_string(),
        };
        assert_eq!(
            compare_and_display(left, right),
            "Same content: Headline: Rust"
        );
    }

    #[test]
    fn impl_trait_can_be_return_type() {
        assert_eq!(
            returns_summarizable().summarize(),
            "Headline: Rust traits are powerful"
        );
    }
}
