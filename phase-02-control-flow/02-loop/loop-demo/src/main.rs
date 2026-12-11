fn main() {
    //1. count and square
    // `mut` is needed because count changes on every iteration
    let mut count = 0;
    loop {
        count += 1; // increment first, so `continue` below can't cause an infinite loop
        if count == 3 {
            continue; // skip the rest of this iteration and go back to the top
        }

        if count > 5 {
            break; // exit the loop once count passes 5
        }
    }
    println!("count={count}"); // prints 6, the value that triggered the break

    let mut n = 1;

    // `loop` is an expression: the value after `break` is stored in x
    let x = loop {
        if n * n > 50 {
            break n * n; // first square greater than 50 (8 * 8 = 64)
        }
        n += 1;
    };
    println!("x={x}");

    //2. number > 100 and divisible by n%7==0 && n%11==0
    let mut num = 101; // start just above 100
    let found = loop {
        // divisible by both 7 and 11, i.e. a multiple of 77
        if num % 7 == 0 && num % 11 == 0 {
            break num; // return the first match (154)
        }
        num += 1;
    };
    println!("{found}");

    //3.
    println!("{}", collatz_steps(27)); // steps for 27 to reach 1
}
//3. if n is even halve it, else do 3n+1 and start from 27;

// Collatz sequence: counts how many steps it takes for n to reach 1
fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;

    loop {
        // stop when n reaches 1 and return the step count
        if n == 1 {
            break steps;
        }
        // even: halve it, odd: 3n + 1 (if is an expression, so it can assign directly)
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
}
