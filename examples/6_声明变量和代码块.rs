fn main() {
    // 在rust中使用let来声明一个变量
    let number1: u8 = 8;
    println!("number1为: {}", number1);

    // 无法打印块级作用域内的number2
    {
        // 块级作用域
        let number2: u8 = 10;
    }
    println!("number2无法打印 {}", number2);

    //块级作用域能够返回值
    let number3: u8 = {
        let number4: u8 = 8;
        number4 + 1 //没有分号，所以会返回 8 + 1。
        // 块级作用域看起来就像一个函数。
    };
    println!("number3为: {}", number3);

    let number5 = {
        let number6:u8 = 8;
        number6 + 1; 
        // 这里加了分号，所以不会返回任何东西，number是空的。
        // number6 出了块级作用域就被释放了。
    };
    println!("number5为: {:?}", number5); // number5 为 ()
}