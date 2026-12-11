fn main() {
    //1. count and square
    let mut count = 0;
    loop {
        count += 1;
        if count == 3 {
            continue;
        }

        if count > 5 {
            break;
        }
    }
    println!("count={count}");

    let mut n = 1;

    let x = loop {
        if n * n > 50 {
            break n * n;
        }
        n += 1;
    };
    println!("x={x}");

    //2. number > 100 and divisible by n%7==0 && n%11==0
    let mut num = 101;
    let found = loop {
        if num % 7 == 0 && num % 11 == 0 {
            break num;
        }
        num += 1;
    };
    println!("{found}");

    //3.
    println!("{}", collatz_steps(27));
}
//3. if n is even halve it, else do 3n+1 and start from 27;

fn collatz_steps(mut n: u64) -> u32 {
    let mut steps = 0;

    loop {
        if n == 1 {
            break steps;
        }
        n = if n % 2 == 0 { n / 2 } else { 3 * n + 1 };
        steps += 1;
    }
}
