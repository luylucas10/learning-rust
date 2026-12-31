const GLOBAL: u16 = 65_535;

fn main() {
    println!("Hello, world!");
    let mut x = 5;
    println!("The x value is {x}");
    x = 6;
    println!("Now is {x}");

    const LOCAL: i32 = 10_000;

    println!("Constants: {GLOBAL}, {LOCAL}");
}
