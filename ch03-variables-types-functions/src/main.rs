const GLOBAL: u16 = 65_535;

fn main() {
    println!("Hello, world!");

    // mutability
    let mut x = 5;
    println!("The x value is {x}");
    x = 6;
    println!("Now is {x}");

    // constants
    const LOCAL: i32 = 10_000;

    println!("Constants: {GLOBAL}, {LOCAL}");

    //shadowing
    let a = 3;
    println!("Value of a {a}");
    let a = 6;
    println!("Value of the second a {a}");
    {
        let a = a * a;
        println!("Value of the third a {a}");
    }
    let a = a - 1;
    println!("value of the fourth a {a}");
}
