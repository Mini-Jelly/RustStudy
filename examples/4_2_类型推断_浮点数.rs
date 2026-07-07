fn main() {
    // Rust 看到 . 就知道这个是浮点数
    let my_float1 = 5.; 
    let my_float2 = 5.0;
    let my_float3 = 5.5;
    // 以上这些都是浮点数

    let my_float: f64 = 5.0; // f64 型浮点数
    let my_other_float: f32 = 8.5; // f32 型浮点数
    // 不同类型的浮点数是不能够相加的，因为类型不一致
    let third_float = my_float + my_other_float;
    // 可以通过as强制转换，或者把f32改成f64

    //如果你不写相关的float类型，默认会选择f64。
    // rust编译器很智能，如果你不写相关的类型，
    // 其中一个为f32，编译器会智能选择f32类型进行相加
}
