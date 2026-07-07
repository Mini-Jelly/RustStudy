fn main() {
    // 我们可以使用 .len() 函数来亲自验证这一点：
    let slice = "Hello!";
    println!("Slice is {} bytes.", slice.len());
    let slice2 = "中国!";
    println!("Slice2 is {} bytes.", slice2.len());
    //输出结果：
    // Slice is 6 bytes.
    // Slice2 is 7 bytes.
    // 说明一个中文字符占用3个字节
}