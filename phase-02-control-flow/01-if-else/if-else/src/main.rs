fn main() {
    // 1. Basic if / else
    let temperature = 28;
    if temperature > 30 {
        println!("It's hot");
    } else {
        println!("It's not that hot");
    }

    // 2. else if chain: the first true condition wins, the rest are skipped
    let marks = 72;
    if marks >= 90 {
        println!("Grade A");
    } else if marks >= 75 {
        println!("Grade B");
    } else if marks >= 60 {
        println!("Grade C");
    } else {
        println!("Fail");
    }

    // 3. Conditions MUST be bool. `if marks {}` is a compile error in Rust
    let is_even = marks % 2 == 0;
    if is_even {
        println!("{marks} is even");
    }

    // 4. Combining conditions with && (and), || (or), ! (not)
    let age = 20;
    let has_id = true;
    if age >= 18 && has_id {
        println!("Entry allowed");
    }
    if age < 13 || age > 60 {
        println!("Discount ticket");
    }
    if !has_id {
        println!("Show your ID");
    }

    // 5. if is an expression: it returns a value
    //    Both branches must have the same type, and there is no `;` after the values
    let number = 7;
    let kind = if number % 2 == 0 { "even" } else { "odd" };
    println!("{number} is {kind}");

    // 6. Nested if
    let balance = 500;
    let pin_ok = true;
    if pin_ok {
        if balance >= 200 {
            println!("Withdraw approved");
        } else {
            println!("Insufficient balance");
        }
    }

    // 7. if let: a short form for matching one pattern (used with Option)
    let maybe_score: Option<i32> = Some(42);
    if let Some(score) = maybe_score {
        println!("Score is {score}");
    } else {
        println!("No score");
    }
}
