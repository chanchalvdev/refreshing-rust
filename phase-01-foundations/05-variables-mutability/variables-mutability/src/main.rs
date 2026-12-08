const MAX_USERS: u32 = 100_000;
static APP_NAME: &str = "demo";

fn main() {
    let x = 5;
    // x=6 //error cannot assign twi to immutable variable

    let mut y = 5;

    y += 1;

    let z = 10;
    let z = z * 2; //shadowing
    println!("{z}");

    let z = "now text"; // shadowing can change the type
    println!("{x} {y} {z} {MAX_USERS} {APP_NAME}");

    let input = "42";
    let input: i32 = input.parse().expect("no a number");
    let input = input * 2;
    println!("{input}");
}
