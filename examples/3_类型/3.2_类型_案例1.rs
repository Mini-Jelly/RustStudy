fn main() {
    let my_number = 100; //我们没有指定整数类型，所以 Rust 默认选择 i32。除非你明确指定。

    println!("{}", my_number as char); // 错误的代码！
    // 原因：i32能表示的范围是正负21亿左右，而Unicode的码点只有100万个左右，无法直接转换。
    // 并且只有 u8 类型可以转换为 char 类型

    println!("{}", my_number as u8 as char); // 修改后这样才是正确的，并打印一个字母“d”。

    // 疑难解答：既然😺的 char 是4字节，那么对应的 u32 也是4字节，
    // 为什么编译器不允许将 i32 转换为 u32 再转换为 char?
    // u16、u32 包含无效值，虽然它们能表示所有有效字符，
    // 但也包含无效的 Unicode 码点（如代理对区域 0xD800-0xDFFF）
    // 追问：为什么char::from_u32又可以了？那肯定是因为这个源码对0xD800-0xDFFF进行了特殊处理。

    let my_number1: u8 = 100; // 其实你可以直接指定 u8 类型并打印
    println!("{}", my_number as u8 as char);
}
