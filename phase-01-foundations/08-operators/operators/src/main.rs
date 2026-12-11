// Topic 8: Operators
// An operator is a function with nicer syntax: `a + b` takes two values of the
// SAME type and produces a value. Rust never mixes types implicitly (see topic 7).

fn main() {
    // ---------- Arithmetic: + - * / % ----------
    let a = 17;
    let b = 5;
    println!("{}", a + b); // 22
    println!("{}", a - b); // 12
    println!("{}", a * b); // 85
    // Both sides are integers, so `/` is INTEGER division: the remainder is
    // dropped (truncated toward zero). It is not rounded, and not 3.4.
    println!("{}", a / b); // 3
    // `%` is the remainder: 17 = 3 * 5 + 2. Useful for even/odd (n % 2 == 0),
    // wrapping around a range, and "every Nth item".
    println!("{}", a % b); // 2

    // ---------- Division by zero ----------
    // Integers panic at runtime on `/ 0`. An integer type has no value that can
    // stand for "infinity", so there is no valid answer to return.
    // (Writing `10 / 0` directly won't even compile: Rust spots it. A variable
    // hides it from the compiler, so it only fails when the program runs.)
    // let zero = 0;
    // println!("{}", 10 / zero); // panic: attempt to divide by zero

    // ---------- Integer division and remainder with negatives ----------
    println!("{}", 7 / 2); // 3: truncates toward zero
    println!("{}", -7 / 2); // -3, NOT -4: toward zero, not toward negative infinity
    // `%` takes the sign of the LEFT side: -7 = (-2 * 3) + (-1).
    // Python gives 2 here. Rust's `%` is a remainder, not a mathematical modulo.
    println!("{}", -7 % 3); // -1

    // ---------- Floats ----------
    // With floats `/` keeps the decimals, so no truncation.
    println!("{}", 7.0 / 2.0); // 3.5
    // Floats never panic on bad math. They have special values for it:
    println!("{}", 1.0 / 0.0); // inf (infinity)
    println!("{}", 0.0 / 0.0); // NaN (not a number)
}
