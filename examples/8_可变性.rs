fn main() {
    let number1: u8 = 8;
    number1 = 10; // let 声明变量后不能修改
    // 如果需要修改，需要使用以下方式
    let mut number2: u8 = 8;
    number2 = 10; // 使用 mut 关键字后就能够修改
    print!("{}", number2);

    // let 声明变量后，类型也不能够更改
    let mut number2: u8 = 8;
    number2 = "hello"; // 不能修改为非指定的类型
}
