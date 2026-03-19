// 泛型让我们在“保持类型安全”的同时，避免为不同具体类型重复写同样的逻辑。

pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    // 这里要求 `T: Copy`，是因为函数想把当前最大值直接拷出来保存。
    let mut largest = items[0];

    for &item in items.iter().skip(1) {
        if item > largest {
            largest = item;
        }
    }

    largest
}

#[derive(Debug, PartialEq)]
pub struct Point<T> {
    pub x: T,
    pub y: T,
}

#[derive(Debug, PartialEq)]
pub enum Maybe<T> {
    Value(T),
    Empty,
}

impl<T> Point<T> {
    pub fn x(&self) -> &T {
        &self.x
    }
}

impl Point<f64> {
    // 这个实现块只对 `Point<f64>` 生效。
    // 这说明泛型类型也可以拥有“只针对某个具体类型的专属方法”。
    pub fn distance_from_origin(&self) -> f64 {
        (self.x.powi(2) + self.y.powi(2)).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generic_function_works_for_integers() {
        let values = [1, 5, 3];
        assert_eq!(largest(&values), 5);
    }

    #[test]
    fn generic_function_works_for_chars() {
        let values = ['a', 'z', 'm'];
        assert_eq!(largest(&values), 'z');
    }

    #[test]
    fn generic_struct_can_store_many_types() {
        let integer_point = Point { x: 3, y: 4 };
        let float_point = Point { x: 1.0, y: 2.0 };
        assert_eq!(integer_point.x(), &3);
        assert_eq!(float_point.x(), &1.0);
    }

    #[test]
    fn generic_enum_can_wrap_or_skip_a_value() {
        assert_eq!(Maybe::Value("rust"), Maybe::Value("rust"));
        assert_eq!(Maybe::<i32>::Empty, Maybe::Empty);
    }

    #[test]
    fn specialized_method_works_for_specific_type() {
        let point = Point { x: 3.0, y: 4.0 };
        assert!((point.distance_from_origin() - 5.0).abs() < f64::EPSILON);
    }
}
