/// Sample Rust code for testing RustGuard
/// This file contains various patterns that RustGuard should detect

pub fn example_unwrap() {
    let x: Option<i32> = Some(5);
    let value = x.unwrap();  // WARNING: Could panic
    println!("Value: {}", value);
}

pub fn example_expect() {
    let y: Result<i32, &str> = Ok(42);
    let num = y.expect("Failed to get number");  // WARNING: Could panic
    println!("Number: {}", num);
}

pub fn example_panic() {
    panic!("This will crash!");  // CRITICAL: Direct panic
}

pub fn example_assert() {
    let x = 5;
    assert!(x > 0);  // INFO: Assertion
    assert_eq!(x, 5);  // INFO: Assertion
}

pub fn example_unsafe() {
    unsafe {  // CRITICAL: Unsafe block
        let raw_ptr: *const i32 = std::ptr::null();
        // Dereferencing null pointer
    }
}

pub fn example_contradiction() {
    let x = 10;
    // This condition is always false
    if x > 10 && x < 5 {  // ERROR: Contradictory condition
        println!("This will never execute");
    }
}

pub fn example_arithmetic() {
    let a: u8 = 255;
    let b = a + 1 as u8;  // WARNING: Potential overflow
    println!("Result: {}", b);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example() {
        assert_eq!(2 + 2, 4);
    }
}
