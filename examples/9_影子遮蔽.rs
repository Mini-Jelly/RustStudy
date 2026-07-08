fn main() {
    let my_number = 8; // i32类型
    println!("{}", my_number);
    // i64类型，但是具有相同的名字，但是和第一个变量完全不相同
    let my_number = 9.2;
    println!("{}", my_number);

    // 第一个 my_number 会被销毁吗？
    // 不会，但是当我们调用 my_number 时，
    // 我们现在得到的是 f64 中的 my_number。
    // 由于它们在同一个作用域块（同一个 {}）中，
    // 我们就无法再看到第一个 my_number 了。
}
