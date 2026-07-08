fn main() {
    // println! 是一个宏，宏后面会有一个感叹号“!”，你只需要记住这是一个宏。
    println!("Hello, world!");
    // 打印数字 8 和 9
    println!("Hello, worlds number {} and {}!", 8, 9);

    let doesnt_print = ();
    println!("This will not print: {}", doesnt_print); // 不能打印空白
    println!("print: {:?}", doesnt_print); // 但是可以使用“{:?}”，这个算是一个debug打印
    println!("This will not print: {:#?}", doesnt_print); // 也可以使用“{:#?}”

    print!("打印后不换行");
}
