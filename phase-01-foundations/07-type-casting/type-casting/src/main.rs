// Topic 7: Type casting
// Rust NEVER converts between number types implicitly.
// You must say so: `as`, From/Into, TryFrom/try_into, or parse.

fn main() {
    // ---------- 1. `as` : the quick, unchecked cast ----------
    let i: i32 = 42;
    let f = i as f64; // int -> float: 42.0
    println!("{i} as f64 = {f}");

    // float -> int TRUNCATES (drops the decimal part, no rounding)
    let pi: f64 = 3.99;
    println!("{pi} as i32 = {}", pi as i32); // 3
    // Out-of-range floats SATURATE; NaN becomes 0
    println!("1e20 as i32 = {}", 1e20_f64 as i32); // 2147483647
    println!("-5.0 as u8 = {}", -5.0_f64 as u8); // 0
    println!("NaN as i32 = {}", f64::NAN as i32); // 0

    // ---------- 2. `as` between integers can silently WRAP ----------
    let big: i32 = 300;
    println!("300 as u8 = {}", big as u8); // 300 - 256 = 44 (keeps low 8 bits)
    let neg: i32 = -1;
    println!("-1 as u32 = {}", neg as u32); // 4294967295 (same bits, read unsigned)
    let wide: i64 = 5_000_000_000;
    println!("5e9 as i32 = {}", wide as i32); // truncated, wrong value, no error!

    // char and u8 casts
    println!("'A' as u32 = {}", 'A' as u32); // 65
    println!("97u8 as char = {}", 97u8 as char); // 'a'
    println!("true as i32 = {}", true as i32); // 1

    // ---------- 3. From / Into : lossless, can never fail ----------
    // Only exists when the conversion is always safe (widening).
    let small: u8 = 200;
    let wider: u32 = u32::from(small); // u8 -> u32 always fits
    let also: i64 = small.into(); // .into() needs the target type known
    println!("From/Into: {wider} {also}");
    // let bad: u8 = u32::from(5); // ERROR: no From<u32> for u8 (could lose data)

    // ---------- 4. TryFrom / try_into : checked, returns Result ----------
    // Use when the conversion MIGHT fail (narrowing, signed <-> unsigned).
    let r1: Result<u8, _> = u8::try_from(200_i32); // fits
    let r2: Result<u8, _> = u8::try_from(300_i32); // too big
    println!("{:?} {:?}", r1, r2); // Ok(200) Err(TryFromIntError(PosOverflow))

    let n: i32 = -5;
    let u: Result<u32, _> = n.try_into(); // negative -> unsigned fails
    println!("{}", u.is_err()); // true
    // unwrap_or gives a fallback instead of panicking
    println!("{}", u8::try_from(300_i32).unwrap_or(u8::MAX)); // 255

    // ---------- 5. String <-> number ----------
    // number -> String
    let s1 = 42.to_string();
    let s2 = format!("{}", 3.14);
    println!("{s1} {s2}");

    // String -> number: parse::<T>() returns a Result, since text can be junk
    let p1: Result<i32, _> = "123".parse();
    let p2 = "abc".parse::<i32>(); // turbofish ::<T> names the type
    let p3 = "2.5".parse::<f64>();
    println!("{:?} {:?} {:?}", p1, p2, p3);
    // " 7" with spaces fails, so trim() first
    println!("{:?}", " 7 ".trim().parse::<u8>()); // Ok(7)

    // ---------- 6. Mixed math needs explicit casts ----------
    let apples: i32 = 7;
    let people: i32 = 2;
    // let avg = apples / people as f64; // ERROR: i32 / f64 mismatch
    let avg = apples as f64 / people as f64; // 3.5 (int division would give 3)
    println!("avg = {avg}");

    // Rule of thumb:
    //   widening, always safe      -> From / Into
    //   might fail                 -> TryFrom / try_into
    //   text                       -> parse / to_string
    //   `as` only when you KNOW truncation/wrapping is what you want
}
