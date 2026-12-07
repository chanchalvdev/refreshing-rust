fn main() {
    let name = "Chanchal";
    let age = 7;
    let pi = 3.14159;

    print!("no newline, ");
    println!("then a newline");

    println!("{} is {} years old", name, age);
    println!("{0} and {0} againt, then {1}", "a", "b");
    println!("pi={:.2}", pi);
    println!("[{:>8}]", "right");
    println!("[{:<8}]", "left");
    println!("[{:^8}]", "mid");
    println!("{:05}", 42);
    println!("{:b}{:o}{:x}{:X}", 10, 10, 255, 255);

    let v = vec![1, 2, 3];
    println!("{:?}", v);
    println!("{:#?}", (1, "two"));
    eprintln!("this goes to stderr");
    let s = format!("{}--{}", "id", 7);
    println!("{s}");
}
