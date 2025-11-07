pub fn run() {
    println!("=== 所有权与移动 ===");

    let s1 = String::from("hello");
    let s2 = s1;
    // println!("{}", s1); // ❌ s1 无效，所有权已转移

    let s3 = s2.clone();
    println!("s2 = {}, s3 = {}", s2, s3);

    takes_ownership(s2);
    // println!("{}", s2); // ❌ s2 被 move 进函数

    let x = 10;
    makes_copy(x);
    println!("x 仍然有效：{}", x);
}

fn takes_ownership(s: String) {
    println!("接收所有权: {}", s);
}

fn makes_copy(n: i32) {
    println!("拷贝数字: {}", n);
}
