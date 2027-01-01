// const GLOBAL: u16 = 65_535;

fn main() {
    //     println!("Hello, world!");
    //
    //     // mutability
    //     let mut x = 5;
    //     println!("The x value is {x}");
    //     x = 6;
    //     println!("Now is {x}");
    //
    //     // constants
    //     const LOCAL: i32 = 10_000;
    //
    //     println!("Constants: {GLOBAL}, {LOCAL}");
    //
    //     //shadowing
    //     let a = 3;
    //     println!("Value of a {a}");
    //     let a = 6;
    //     println!("Value of the second a {a}");
    //     {
    //         let a = a * a;
    //         println!("Value of the third a {a}");
    //     }
    //     let a = a - 1;
    //     println!("value of the fourth a {a}");
    //
    //     let spaces = "     ";
    //     let spaces = spaces.len();
    //     println!("How many spaces are there?: {spaces}");
    //
    //     // compound types
    //     // tuple
    //     let tuple: (i8, u32, f32) = (100, 321, 2.1);
    //     let tuple0 = tuple.0;
    //     println!("{tuple0}");
    //
    //     let (a, b, c) = tuple;
    //     println!("{a} {b} {c}");
    //
    //     //array
    //     let arr: [u8; 6] = [1, 2, 3, 4, 5, 6];
    //     for arr_element in arr {
    //         print!("{arr_element}, ");
    //     }
    //
    //     //try a bug
    //     //let p = arr[7];
    //     let p = arr[5];
    //     println!("{p}");

    measure_unit(10, 'm');

    let sum_result = sum(103.1232143, -98.5453543);
    println!("{sum_result}");
}

fn measure_unit(value: u16, unit: char) {
    println!("{value} {unit}");
}

fn sum(left: f64, right: f64) -> f64 {
    left + right
}
