//!Crate-level doc: describes the whole program
/// Adds two numbers.
///
/// # Examples
/// ```
/// assert_eq!(2 + 3, 5);
/// ```
fn add(a: i32, b: i32) -> i32 {
    a + b // add two variable sum of two variable
}

fn main() {
    /* Block comment:
    can span many lines */
    println!("{}", add(2, 3))
}
