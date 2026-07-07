fn main() {
    // println! 是一个宏，宏后面会有一个感叹号“!”，你只需要记住这是一个宏。
    println!("Hello, world!");
    // 打印数字 8 和 9
    println!("Hello, worlds number {} and {}!", 8, 9);
}

// 函数
fn number1() -> i32 {
    // “-> i32” 指定了返回值的类型
    // 返回值为 8
    8
}

// 错误的函数
fn number2() -> i32 {
    // 不可以加分号";"，加了分号不会返回任何东西，只会返回一个“()”，
    // 编译不通过是因为“()”不是 i32 类型
    8;
    // 当然你可以写成“return 8;”,不过在rust中通常删去分号代表返回值。
}

// 如果要使用参数，也需要注明参数类型
fn number3(a: i32, b: i32) -> i32 {
    let res = a + b;
    res
}
