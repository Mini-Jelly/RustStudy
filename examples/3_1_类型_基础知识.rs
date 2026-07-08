// 有符号指可以接受负数和正数，无符号不接受负数。
// 有符号整形: i8, i16, i32, i64, i128, isize. 
// 无符号整形: u8, u16, u32, u64, u128, usize.
// 由于 8比特 = 1字节（8bit = 1byte）,所以 i8 类型是一个字节,i64 类型是8个字节, 以此类推。
// 那么 isize 和 usize 是什么呢？它们指的是你电脑的位数。（电脑的位数被称为电脑的架构。）
// 所以，32 位电脑上的 isize 和 usize 就像 i32 和 u32，
// 而 64 位电脑上的 isize 和 usize 就像 i64 和 u64。

// Rust 中的 char 叫做字符类型 ，占用4字节(32位)，注意char类型和字符串类型是完全不同的东西！
// 每个 char 都有一个对应的数字：字母 A 的数字是 65，
// 而汉字“友”的数字是 21451。这组数字称为“Unicode”。
// Unicode 对使用频率较高的字符使用较小的数字，例如 A 到 Z、数字 0 到 9 以及空格。

fn main() {
    //确认char类型占用的字节数
    println!("Size of a char: {}", std::mem::size_of::<char>()); // 4 bytes

        println!("The smallest i8 is {} and the biggest i8 is {}.", i8::MIN, i8::MAX); // hint: printing std::i8::MIN means "print MIN inside of the i8 section in the standard library"
        println!("The smallest u8 is {} and the biggest u8 is {}.", u8::MIN, u8::MAX);
        println!("The smallest i16 is {} and the biggest i16 is {}.", i16::MIN, i16::MAX);
        println!("The smallest u16 is {} and the biggest u16 is {}.", u16::MIN, u16::MAX);
        println!("The smallest i32 is {} and the biggest i32 is {}.", i32::MIN, i32::MAX);
        println!("The smallest u32 is {} and the biggest u32 is {}.", u32::MIN, u32::MAX);
        println!("The smallest i64 is {} and the biggest i64 is {}.", i64::MIN, i64::MAX);
        println!("The smallest u64 is {} and the biggest u64 is {}.", u64::MIN, u64::MAX);
        println!("The smallest i128 is {} and the biggest i128 is {}.", i128::MIN, i128::MAX);
        println!("The smallest u128 is {} and the biggest u128 is {}.", u128::MIN, u128::MAX); 

    let first_letter = 'A';
    let space = ' '; // 一个空格也被视为一个字符
    let cat_face = '😺'; // Emojis也是字符
}