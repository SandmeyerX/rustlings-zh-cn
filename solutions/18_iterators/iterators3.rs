#[derive(Debug, PartialEq, Eq)]
enum DivisionError {
    // 例如：42 / 0
    DivideByZero,
    // `i64` 的唯一特殊情况：`i64::MIN / -1`，因为计算结果等于 `i64::MAX + 1`
    IntegerOverflow,
    // 例如：5 / 2 = 2.5
    NotDivisible,
}

fn divide(a: i64, b: i64) -> Result<i64, DivisionError> {
    if b == 0 {
        return Err(DivisionError::DivideByZero);
    }

    if a == i64::MIN && b == -1 {
        return Err(DivisionError::IntegerOverflow);
    }

    if a % b != 0 {
        return Err(DivisionError::NotDivisible);
    }

    Ok(a / b)
}

fn result_with_list(numbers: Vec<i64>, divisor: i64) -> Result<Vec<i64>, DivisionError> {
    //                                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    let division_results = numbers.into_iter().map(|n| divide(n, divisor));
    // 收集（collect）到预期的返回类型。返回除法结果中的第一个错误（如果存在的话）。
    division_results.collect()
}

fn list_of_results(numbers: Vec<i64>, divisor: i64) -> Vec<Result<i64, DivisionError>> {
    //                                              ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    let division_results = numbers.into_iter().map(|n| divide(n, divisor));
    // 收集到预期的返回类型。
    division_results.collect()
}

fn main() {
    // 你可以选择性地在此处进行试验。
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_success() {
        assert_eq!(divide(81, 9), Ok(9));
        assert_eq!(divide(81, -1), Ok(-81));
        assert_eq!(divide(i64::MIN, i64::MIN), Ok(1));
    }

    #[test]
    fn test_divide_by_0() {
        assert_eq!(divide(81, 0), Err(DivisionError::DivideByZero));
    }

    #[test]
    fn test_integer_overflow() {
        assert_eq!(divide(i64::MIN, -1), Err(DivisionError::IntegerOverflow));
    }

    #[test]
    fn test_not_divisible() {
        assert_eq!(divide(81, 6), Err(DivisionError::NotDivisible));
    }

    #[test]
    fn test_divide_0_by_something() {
        assert_eq!(divide(0, 81), Ok(0));
    }

    #[test]
    fn test_result_with_list() {
        assert_eq!(
            result_with_list(vec![27, 297, 38502, 81], 27),
            Ok(vec![1, 11, 1426, 3])
        );
        assert_eq!(
            result_with_list(vec![27, 297, 38502, 28], 27),
            Err(DivisionError::NotDivisible)
        );
        assert_eq!(
            result_with_list(vec![27, 297, 38502, 28], 0),
            Err(DivisionError::DivideByZero)
        );
        assert_eq!(
            result_with_list(vec![27, 297, i64::MIN, 28], -1),
            Err(DivisionError::IntegerOverflow)
        );
    }

    #[test]
    fn test_list_of_results() {
        assert_eq!(
            list_of_results(vec![27, 297, 38502, 81], 27),
            vec![Ok(1), Ok(11), Ok(1426), Ok(3)]
        );
        assert_eq!(
            list_of_results(vec![27, 297, 38502, 28], 27),
            vec![Ok(1), Ok(11), Ok(1426), Err(DivisionError::NotDivisible)]
        );
        assert_eq!(
            list_of_results(vec![27, 297, 38502, 81], 0),
            vec![
                Err(DivisionError::DivideByZero),
                Err(DivisionError::DivideByZero),
                Err(DivisionError::DivideByZero),
                Err(DivisionError::DivideByZero)
            ]
        );
        assert_eq!(
            list_of_results(vec![27, 297, i64::MIN, 81], -1),
            vec![
                Ok(-27),
                Ok(-297),
                Err(DivisionError::IntegerOverflow),
                Ok(-81)
            ]
        );
    }
}
