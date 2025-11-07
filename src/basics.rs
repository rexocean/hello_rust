pub fn run() {
    println!("=== 基础语法 ===");

    let x = 5;
    let mut y = 10;
    const PI: f64 = 3.14159;

    y += 2;
    println!("x = {}, y = {}, PI = {}", x, y, PI);

    // 控制流
    if y > 10 {
        println!("y 大于 10");
    } else {
        println!("y 不大于 10");
    }

    // 循环
    for i in 0..3 {
        println!("for 循环：{}", i);
    }

    // 函数调用
    println!("add(2,3) = {}", add(2, 3));
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}
