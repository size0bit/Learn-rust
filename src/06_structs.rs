// 结构体用于把相关数据组织成一个具名类型。
// 它比元组更具可读性，因为字段有明确名字。

#[derive(Debug, PartialEq, Eq)]
pub struct User {
    // 每个字段都属于结构体实例的一部分。
    // 当整个结构体被移动时，这些字段也会跟着一起被移动。
    pub username: String,
    pub active: bool,
    pub sign_in_count: u64,
}

pub fn build_user(username: &str) -> User {
    User {
        username: username.to_string(),
        active: true,
        sign_in_count: 1,
    }
}

// 元组结构体有名字，但字段仍然通过位置访问。
// 这种形式适合“我想要一个新类型，但不想给每个字段命名”的场景。
#[derive(Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

// 类单元结构体没有字段。
// 它常用于表达某种类型语义，而不是存储数据。
#[derive(Debug, PartialEq, Eq)]
pub struct Marker;

#[derive(Debug, PartialEq, Eq)]
pub struct Rectangle {
    pub width: u32,
    pub height: u32,
}

impl Rectangle {
    // 方法的第一个参数写成 `&self`，表示它借用当前实例。
    // 这样调用方法时不会拿走结构体的所有权。
    pub fn area(&self) -> u32 {
        self.width * self.height
    }

    pub fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }

    // 没有 `self` 参数的函数叫“关联函数”。
    // 它常被用作构造器，因此调用方式是 `Type::function(...)`。
    pub fn square(size: u32) -> Rectangle {
        Rectangle {
            width: size,
            height: size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn struct_instances_store_named_fields() {
        let user = build_user("alice");
        assert_eq!(
            user,
            User {
                username: "alice".to_string(),
                active: true,
                sign_in_count: 1,
            }
        );
    }

    #[test]
    fn tuple_struct_creates_a_distinct_type() {
        let red = Color(255, 0, 0);
        assert_eq!(red.0, 255);
        assert_eq!(red.1, 0);
        assert_eq!(red.2, 0);
    }

    #[test]
    fn unit_like_struct_can_mark_intent() {
        let marker = Marker;
        assert_eq!(marker, Marker);
    }

    #[test]
    fn methods_can_use_self() {
        let rectangle = Rectangle {
            width: 10,
            height: 20,
        };
        assert_eq!(rectangle.area(), 200);
    }

    #[test]
    fn associated_function_can_build_a_square() {
        let square = Rectangle::square(8);
        assert_eq!(square.width, 8);
        assert_eq!(square.height, 8);
    }

    #[test]
    fn method_can_compare_two_instances() {
        let outer = Rectangle {
            width: 10,
            height: 10,
        };
        let inner = Rectangle {
            width: 8,
            height: 6,
        };
        assert!(outer.can_hold(&inner));
    }
}
