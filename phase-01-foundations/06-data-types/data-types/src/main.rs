// Topic 6: Data types
// Pattern: let name: Type = value;
// Every value has a type, and Rust knows all types at compile time.

fn main() {
    // ---------- Integers ----------
    // i = signed (can be negative), u = unsigned (zero and up).
    // The number is the size in bits: i32 = 32 bits.
    let a: i32 = -42; // i32 is the default integer type
    let b: u8 = 255; // u8 holds 0..=255 (2^8 = 256 values)
    let c: i64 = 9_000_000_000; // too big for i32, so use i64; `_` is only for readability
    let idx: usize = 3; // usize = pointer-sized; used for lengths and indexes

    // ---------- Floats, bool, char ----------
    let f: f64 = 2.5; // f64 is the default decimal type (64-bit, more precise)
    let g: f32 = 1.5; // f32 is smaller (32-bit) and less precise
    let ok: bool = true; // bool is only true or false
    let ch: char = 'ज'; // char is ONE Unicode character, in single quotes (4 bytes)

    // ---------- Number literals in other bases ----------
    let hex = 0xff; // 0x prefix = hexadecimal -> 255 (type defaults to i32)
    let bin = 0b1010; // 0b prefix = binary -> 10 (0o would be octal)
    let byte = b'A'; // b'..' = a single byte, a u8 holding 65

    // ---------- Printing ----------
    // {name} puts the variable's value inline into the text
    println!("{a} {b} {c} {idx} {f} {g} {ok} {ch} {hex} {bin} {byte}");
    // {} is filled by the arguments after the string, in order.
    // Type::MIN and Type::MAX are constants for the smallest/largest value.
    println!("i8 range: {} to {}", i8::MIN, i8::MAX); // -128 to 127

    // ---------- Overflow ----------
    // 250 + 10 = 260, but u8 tops out at 255. Three ways to handle it:
    let x: u8 = 250;
    // checked_add returns an Option: Some(value) if it fits, None if it overflows.
    // {:?} is Debug formatting, needed to print an Option.
    println!("{:?}", x.checked_add(10)); // None
    // wrapping_add wraps around past the max: 260 - 256 = 4
    println!("{}", x.wrapping_add(10)); // 4
    // saturating_add stops at the max value
    println!("{}", x.saturating_add(10)); // 255
    // A plain `x + 10` would panic in a debug build (overflow).
}
